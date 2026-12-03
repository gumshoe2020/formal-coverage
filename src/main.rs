use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version, about = "Conservative Rust formal coverage")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Args)]
struct Input {
    workspace_dir: PathBuf,
    #[arg(long, default_value = "separate")]
    ghost_lines: formal_coverage::GhostLines,
    #[arg(long)]
    proof_ratio_range: Option<formal_coverage::ProofRatioRange>,
    #[arg(long)]
    no_proof_ratio_gate: bool,
    #[arg(long)]
    target: Option<String>,
    #[arg(long)]
    config: Option<PathBuf>,
    /// Runtime dependency sizing: whole-crate, compiled-files or linked-lines.
    #[arg(long, default_value = "compiled-files", value_parser = size_mode)]
    size_mode: formal_coverage::SizeMode,
    /// Binary whose DWARF line table linked-lines mode reads.
    #[arg(long, required_if_eq("size_mode", "linked-lines"))]
    binary: Option<PathBuf>,
    /// Target directory for compiled-files `cargo check` (default <workspace>/target/formal-coverage).
    #[arg(long)]
    check_target_dir: Option<PathBuf>,
    #[arg(long)]
    verus_log: Vec<PathBuf>,
    #[arg(long)]
    kani_log: Vec<PathBuf>,
    #[arg(long)]
    fstar_log: Vec<PathBuf>,
    /// Reuse manifest; requires one current F* log and its fresh context sidecar.
    #[arg(long, requires = "fstar_log")]
    fstar_reuse: Option<PathBuf>,
    #[arg(long)]
    json: Option<PathBuf>,
    #[arg(long)]
    markdown: Option<PathBuf>,
    /// Replace `[ship] features` for this run (comma-separated).
    #[arg(long, value_delimiter = ',')]
    ship_features: Option<Vec<String>>,
    /// rust-src `library` directory for standard library sizing (default: $FORMAL_COVERAGE_RUST_SRC,
    /// else the toolchain sysroot's rust-src component).
    #[arg(long)]
    rust_src: Option<PathBuf>,
    /// Line-total receipts of dependencies, counted in the Shipped tree section.
    #[arg(long, num_args = 1..)]
    dependency_totals: Vec<PathBuf>,
    /// Write a line-total receipt for the single `[ship]` package.
    #[arg(long, requires = "totals_source")]
    totals_json: Option<PathBuf>,
    /// The measured package's exact source: git+URL#FULL-REV or checksum:SHA256.
    #[arg(long, requires = "totals_json")]
    totals_source: Option<String>,
}
#[derive(Subcommand)]
enum Commands {
    /// Validate one historical module receipt against a fresh dependency context.
    CheckFstarReceipt {
        #[arg(long)]
        context: PathBuf,
        #[arg(long)]
        receipt: PathBuf,
    },
    Report {
        #[command(flatten)]
        input: Input,
    },
    Gate {
        #[command(flatten)]
        input: Input,
        #[arg(long, required_unless_present = "min_first_party_security_proven")]
        min_security_proven: Option<f64>,
        #[arg(long, required_unless_present = "min_security_proven")]
        min_first_party_security_proven: Option<f64>,
        #[arg(long)]
        baseline: Option<PathBuf>,
        #[arg(long, requires = "baseline")]
        no_new_escape_hatches: bool,
        #[arg(long, requires = "baseline")]
        allow_schema_change: bool,
        /// Fail when first-party security proven with inputs and under default rules only
        /// differ by more than this many percentage points (off unless given).
        #[arg(long)]
        max_override_shift: Option<f64>,
    },
    /// Rewrite a schema-2 config (bare globs) as schema 3 with `reason = "TODO"`.
    MigrateConfig {
        config: PathBuf,
        /// Write here instead of stdout.
        #[arg(long)]
        output: Option<PathBuf>,
    },
}
fn size_mode(s: &str) -> Result<formal_coverage::SizeMode, String> {
    s.parse().map_err(|e: anyhow::Error| e.to_string())
}
fn run(input: &Input) -> anyhow::Result<formal_coverage::Report> {
    let mut report = formal_coverage::analyze_with(
        &input.workspace_dir,
        &formal_coverage::Options {
            ghost_lines: input.ghost_lines,
            proof_ratio_range: input.proof_ratio_range.clone(),
            no_proof_ratio_gate: input.no_proof_ratio_gate,
            config: input.config.clone(),
            target: input.target.clone(),
            size_mode: input.size_mode,
            binary: input.binary.clone(),
            check_target_dir: input.check_target_dir.clone(),
            ship_features: input.ship_features.clone(),
            count_standard_library: true,
            rust_src: input.rust_src.clone().or_else(|| {
                std::env::var_os(formal_coverage::standard_library::RUST_SRC_ENV).map(PathBuf::from)
            }),
            default_rust_src: std::env::var_os(
                formal_coverage::standard_library::DEFAULT_RUST_SRC_ENV,
            )
            .map(PathBuf::from),
            standard_library_target_dir: std::env::var_os(
                formal_coverage::standard_library::TARGET_DIR_ENV,
            )
            .map(PathBuf::from),
        },
    )?;
    formal_coverage::apply_evidence_many(
        &mut report,
        &input.workspace_dir,
        &input.verus_log,
        &input.kani_log,
    )?;
    let provenance = if let Some(manifest) = &input.fstar_reuse {
        anyhow::ensure!(
            input.fstar_log.len() == 1,
            "reuse requires exactly one F* log"
        );
        formal_coverage::apply_fstar_reuse(
            &mut report,
            &input.workspace_dir,
            &input.fstar_log[0],
            manifest,
        )?
    } else {
        formal_coverage::apply_fstar_evidence(&mut report, &input.workspace_dir, &input.fstar_log)?;
        String::new()
    };
    if !input.dependency_totals.is_empty() {
        formal_coverage::shipped_tree::apply(
            &mut report,
            &input.workspace_dir,
            &input.dependency_totals,
        )?;
    } else if report.standard_library.as_ref().is_some_and(|s| s.counted) {
        formal_coverage::shipped_tree::refresh(&mut report);
    }
    let json = serde_json::to_value(&report)?;
    let mut document = json.as_object().unwrap().clone();
    document.insert(
        "proof_ratio".into(),
        serde_json::to_value(formal_coverage::proof_ratio(&report))?,
    );
    document.insert(
        "summary".into(),
        serde_json::to_value(formal_coverage::summarize(&report))?,
    );
    document.insert(
        "summary_default_rules".into(),
        serde_json::to_value(formal_coverage::summarize_default_rules(&report))?,
    );
    let report_json = serde_json::to_string_pretty(&document)?;
    if let Some(path) = &input.json {
        std::fs::write(path, &report_json)?;
    }
    if let Some(path) = &input.totals_json {
        write_totals(&report, input, report_json.as_bytes(), path)?;
    }
    let md = formal_coverage::markdown(&report) + &provenance;
    if let Some(path) = &input.markdown {
        std::fs::write(path, &md)?;
    }
    println!("{md}");
    Ok(report)
}
fn write_totals(
    report: &formal_coverage::Report,
    input: &Input,
    report_json: &[u8],
    path: &std::path::Path,
) -> anyhow::Result<()> {
    use formal_coverage::totals;
    let source = totals::parse_source(input.totals_source.as_deref().unwrap_or_default())?;
    let receipt = totals::receipt(report, &input.workspace_dir, &source, report_json)?;
    std::fs::write(path, totals::to_bytes(&receipt)?)?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Commands::CheckFstarReceipt { context, receipt } => {
            formal_coverage::reuse::check_receipt(&context, &receipt)?;
        }
        Commands::Report { input } => {
            run(&input)?;
        }
        Commands::MigrateConfig { config, output } => {
            let migrated = formal_coverage::migrate_config(&std::fs::read_to_string(&config)?)?;
            match output {
                Some(path) => std::fs::write(path, migrated)?,
                None => print!("{migrated}"),
            }
        }
        Commands::Gate {
            input,
            min_security_proven,
            min_first_party_security_proven,
            baseline,
            no_new_escape_hatches,
            allow_schema_change,
            max_override_shift,
        } => {
            let report = run(&input)?;
            let previous = baseline
                .map(|p| -> anyhow::Result<formal_coverage::Report> {
                    Ok(serde_json::from_slice(&std::fs::read(p)?)?)
                })
                .transpose()?;
            if allow_schema_change && previous.as_ref().is_some_and(|b| b.schema != report.schema) {
                eprintln!("Schema change acknowledged: skipping baseline percentage comparison; threshold, completeness and escape checks still apply.");
            }
            let mut failures = formal_coverage::gate_with_schema_change(
                &report,
                min_security_proven.unwrap_or(0.),
                previous.as_ref(),
                no_new_escape_hatches,
                allow_schema_change,
            )?;
            if let Some(min) = min_first_party_security_proven {
                failures.extend(formal_coverage::gate_first_party_security(&report, min)?);
            }
            if let Some(max) = max_override_shift {
                failures.extend(formal_coverage::gate_override_shift(&report, max)?);
            }
            for failure in &failures {
                eprintln!("GATE FAILED: {failure}");
            }
            if !failures.is_empty() {
                std::process::exit(1);
            }
            println!("Gate passed.");
        }
    }
    Ok(())
}
