//! v1.14.0: the Rust standard library counted in the Shipped tree (dependency side only).
use formal_coverage::{analyze_with, standard_library::StandardLibrary, Options, Report};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const SHARED_STD_DIR: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/standard-library");
const CONFIG: &str = "# schema 3\nentry_points = [\"app::main\"]\n";
const OPT_OUT: &str =
    "\n[standard_library]\ncount = false\nreason = \"measured separately for this test\"\n";

fn write(path: PathBuf, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A dependency-free binary whose release profile uses `panic`.
fn fixture(name: &str, panic: &str) -> PathBuf {
    let root = PathBuf::from(format!("logs/std-{name}-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    write(
        root.join("Cargo.toml"),
        &format!("[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[profile.release]\npanic = \"{panic}\"\n"),
    );
    write(
        root.join("src/main.rs"),
        "fn main() {\n    let v: Vec<u8> = std::env::args().map(|a| a.len() as u8).collect();\n    println!(\"{}\", helper(&v));\n}\n\nfn helper(v: &[u8]) -> usize {\n    v.iter().map(|b| *b as usize).sum()\n}\n",
    );
    write(root.join("formal-coverage.toml"), CONFIG);
    let status = Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&root)
        .status()
        .unwrap();
    assert!(status.success());
    root
}

fn options() -> Options {
    Options {
        count_standard_library: true,
        standard_library_target_dir: Some(SHARED_STD_DIR.into()),
        // As the CLI: the Nix check supplies rust-src this way.
        rust_src: std::env::var_os("FORMAL_COVERAGE_RUST_SRC").map(PathBuf::from),
        ..Options::default()
    }
}

fn std_of(report: &Report) -> &StandardLibrary {
    report.standard_library.as_ref().unwrap()
}

fn names(std: &StandardLibrary) -> Vec<&str> {
    std.crates.iter().map(|c| c.name.as_str()).collect()
}

#[test]
fn build_std_sizes_the_linked_standard_library_for_the_shipped_panic_strategy() {
    let root = fixture("abort", "abort");
    let report = analyze_with(&root, &options()).unwrap();
    let std = std_of(&report);
    assert!(std.counted && std.size_known, "{std:?}");
    assert_eq!(std.size_mode, "compiled-files");
    assert_eq!(std.status, "unverified");
    assert_eq!(std.panic_strategy, "abort");
    assert!(std.fallback_reason.is_none(), "{:?}", std.fallback_reason);
    let crates = names(std);
    for expected in ["core", "alloc", "std", "compiler_builtins", "panic_abort"] {
        assert!(crates.contains(&expected), "{expected} missing: {crates:?}");
    }
    for absent in ["panic_unwind", "proc_macro", "fc-std-probe", "app"] {
        assert!(!crates.contains(&absent), "{absent} counted: {crates:?}");
    }
    assert!(std
        .crates
        .iter()
        .all(|c| c.origin == "rust-std" && c.size_known && c.files > 0));
    assert_eq!(std.total, std.crates.iter().map(|c| c.sloc).sum::<usize>());
    let core = std.crates.iter().find(|c| c.name == "core").unwrap();
    assert!(core.sloc > 10_000, "{core:?}");
    assert_eq!(std.toolchain.commit_hash.len(), 40, "{:?}", std.toolchain);
    assert!(std.toolchain.rustc.starts_with("rustc "));
    assert_eq!(std.toolchain.files_sha256.as_ref().unwrap().len(), 64);
    assert_eq!(
        std.toolchain.rust_src_path_sha256.as_ref().unwrap().len(),
        64
    );
    // A second run reuses the probe build and the SLoC cache: identical figures.
    let again = analyze_with(&root, &options()).unwrap();
    assert_eq!(std_of(&again), std);
    assert!(report
        .warnings
        .iter()
        .all(|w| !w.contains("standard library")));

    let unwind = fixture("unwind", "unwind");
    let report = analyze_with(&unwind, &options()).unwrap();
    let crates = names(std_of(&report));
    assert!(crates.contains(&"panic_unwind") && !crates.contains(&"panic_abort"));
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(unwind).unwrap();
}

#[test]
fn a_failed_build_std_check_falls_back_to_whole_crate_sizes_with_a_warning() {
    let root = fixture("fallback", "abort");
    // The probe crate's directory is a file: build-std cannot run, rust-src is still there.
    let dir = root.join("std-dir");
    write(dir.join("probe-abort"), "not a directory");
    let fallback = analyze_with(
        &root,
        &Options {
            standard_library_target_dir: Some(dir),
            ..options()
        },
    )
    .unwrap();
    let std = std_of(&fallback);
    assert_eq!(std.size_mode, "whole-crate (fallback)");
    assert!(std.size_known, "{std:?}");
    let reason = std.fallback_reason.as_deref().unwrap();
    assert!(reason.starts_with("writing the probe crate"), "{reason}");
    assert!(fallback.warnings.iter().any(
        |w| w.starts_with("standard library: whole-crate (fallback) (writing the probe crate")
    ));
    for expected in ["core", "alloc", "std", "panic_abort"] {
        assert!(
            names(std).contains(&expected),
            "{expected}: {:?}",
            names(std)
        );
    }
    let compiled = analyze_with(&root, &options()).unwrap();
    assert!(
        std.total > std_of(&compiled).total,
        "whole-crate {} must not be below compiled-files {}",
        std.total,
        std_of(&compiled).total
    );
    let md = formal_coverage::markdown(&fallback);
    assert!(md.contains(
        "Standard library: counted in the Shipped tree; size mode `whole-crate (fallback)`"
    ));
    assert!(md.contains("**writing the probe crate"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn without_rust_src_the_size_is_unknown_and_security_gates_fail() {
    let root = fixture("unknown", "abort");
    let mut report = analyze_with(
        &root,
        &Options {
            rust_src: Some(root.join("no-such-rust-src")),
            ..options()
        },
    )
    .unwrap();
    let std = std_of(&report);
    assert_eq!(std.size_mode, "unknown");
    assert!(!std.size_known && std.crates.is_empty());
    assert!(std
        .fallback_reason
        .as_deref()
        .unwrap()
        .contains("no rust-src at"));
    let failures = formal_coverage::gate(&report, 0., None, false).unwrap();
    assert!(
        failures
            .iter()
            .any(|f| f == "security coverage incomplete: unknown standard library size"),
        "{failures:?}"
    );
    formal_coverage::shipped_tree::refresh(&mut report);
    assert_eq!(
        report
            .shipped_tree
            .as_ref()
            .unwrap()
            .unknown_dependency_sizes,
        1
    );
    assert!(formal_coverage::markdown(&report).contains("UNKNOWN size"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn opting_out_needs_a_reason_and_a_todo_reason_fails_the_gate() {
    let root = fixture("optout", "abort");
    let config = root.join("formal-coverage.toml");
    fs::write(
        &config,
        format!("{CONFIG}\n[standard_library]\ncount = false\nreason = \" \"\n"),
    )
    .unwrap();
    let error = analyze_with(&root, &options()).unwrap_err();
    assert!(
        format!("{error:#}").contains("[standard_library] count = false needs a non-empty reason")
    );

    fs::write(&config, format!("{CONFIG}{OPT_OUT}")).unwrap();
    let report = analyze_with(&root, &options()).unwrap();
    let std = std_of(&report);
    assert!(!std.counted && std.crates.is_empty());
    assert_eq!(
        std.reason.as_deref(),
        Some("measured separately for this test")
    );
    assert!(formal_coverage::markdown(&report)
        .contains("Standard library: not counted (reason: measured separately for this test)."));
    assert!(formal_coverage::gate(&report, 0., None, false)
        .unwrap()
        .is_empty());

    fs::write(
        &config,
        format!("{CONFIG}\n[standard_library]\ncount = false\nreason = \"TODO\"\n"),
    )
    .unwrap();
    let report = analyze_with(&root, &options()).unwrap();
    let failures = formal_coverage::gate(&report, 0., None, false).unwrap();
    assert!(failures
        .iter()
        .any(|f| f.contains("[standard_library] has a TODO reason")));
    fs::remove_dir_all(root).unwrap();
}

fn cli(root: &Path, name: &str) -> (serde_json::Value, String) {
    let json = root.join(format!("{name}.json"));
    let md = root.join(format!("{name}.md"));
    let output = Command::new(env!("CARGO_BIN_EXE_formal-coverage"))
        .env("FORMAL_COVERAGE_STD_TARGET_DIR", SHARED_STD_DIR)
        .arg("report")
        .arg(root)
        .arg("--json")
        .arg(&json)
        .arg("--markdown")
        .arg(&md)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    (
        serde_json::from_slice(&fs::read(json).unwrap()).unwrap(),
        fs::read_to_string(md).unwrap(),
    )
}

/// Markdown without the standard library line, its section and the Shipped tree section.
fn without_std(md: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    for line in md.split_inclusive('\n') {
        if line.starts_with("## ") {
            skipping = line == "## Standard library\n" || line == "## Shipped tree\n";
        }
        if !skipping && !line.starts_with("Standard library: ") {
            out.push_str(line);
        }
    }
    out
}

#[test]
fn std_counting_leaves_first_party_ratchet_and_badge_figures_byte_identical() {
    let root = fixture("identity", "abort");
    let (on, on_md) = cli(&root, "on");
    fs::write(
        root.join("formal-coverage.toml"),
        format!("{CONFIG}{OPT_OUT}"),
    )
    .unwrap();
    let (off, off_md) = cli(&root, "off");

    // Shipped tree includes std: first-party + third-party + standard library.
    let tree = &on["shipped_tree"];
    let std_total = on["standard_library"]["total"].as_u64().unwrap();
    assert!(std_total > 0);
    assert_eq!(tree["standard_library"]["unverified"], std_total);
    for bucket in ["proven", "tested", "trusted", "unverified"] {
        let part = |p: &str| tree[p][bucket].as_u64().unwrap();
        assert_eq!(
            part("total"),
            part("first_party") + part("third_party") + part("standard_library"),
            "{bucket}"
        );
    }
    assert!(on_md.contains("| standard library | 0 | 0 | 0 |"));
    // Off: no receipts and no std, so no Shipped tree at all (as before 1.14.0).
    assert!(off.get("shipped_tree").is_none());
    assert_eq!(off["standard_library"]["counted"], false);

    // Everything else, including summary (badges), summary_default_rules, proof_ratio, units
    // and dependencies (ratchet inputs), serializes byte for byte the same.
    for key in [
        "summary",
        "summary_default_rules",
        "proof_ratio",
        "units",
        "dependencies",
        "security_relevant",
        "everything_else",
        "inputs",
    ] {
        assert_eq!(
            serde_json::to_string(&on[key]).unwrap(),
            serde_json::to_string(&off[key]).unwrap(),
            "{key}"
        );
    }
    let strip = |mut v: serde_json::Value| {
        let object = v.as_object_mut().unwrap();
        object.remove("standard_library");
        object.remove("shipped_tree");
        serde_json::to_string_pretty(&v).unwrap()
    };
    assert_eq!(strip(on), strip(off));
    assert_eq!(without_std(&on_md), without_std(&off_md));
    assert_ne!(on_md, off_md);
    fs::remove_dir_all(root).unwrap();
}
