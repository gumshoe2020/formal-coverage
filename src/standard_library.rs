//! The Rust standard library linked into every binary: core, alloc, std and the crates std
//! itself depends on. Dependency-side only: it never changes first-party or `summary` figures,
//! only the Shipped tree. No proof credit: every line is `unverified`.
//!
//! Sizing follows the report's size mode. compiled-files reads the dep-info of a
//! `cargo check -Zbuild-std` of an empty probe crate (measurement only, outside the measured
//! project's build). Missing evidence never shrinks the count: without build-std the crates
//! are sized whole-crate from rust-src, and without rust-src the size is unknown, which blocks
//! security gates like an unknown dependency size.
use crate::size::{read_dep_info, DwarfLines, SizeMode};
use crate::{sha256, Options, Report};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// `origin` of every standard library entry.
pub const ORIGIN: &str = "rust-std";
/// CLI: the rust-src `library` directory when `--rust-src` is not given.
pub const RUST_SRC_ENV: &str = "FORMAL_COVERAGE_RUST_SRC";
/// CLI: a packaged rust-src (the Nix wrapper's), used when the sysroot has none and only for
/// the rustc commit it was built for.
pub const DEFAULT_RUST_SRC_ENV: &str = "FORMAL_COVERAGE_DEFAULT_RUST_SRC";
/// CLI: where the build-std probe writes (a measurement cache shared between runs).
pub const TARGET_DIR_ENV: &str = "FORMAL_COVERAGE_STD_TARGET_DIR";
const PROBE: &str = "fc-std-probe";
const NO_RUST_SRC: &str = "no rust-src";

/// `[standard_library]` (schema 3). Counting is on unless turned off with a reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StandardLibraryConfig {
    pub count: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandardLibrary {
    pub counted: bool,
    /// The config's reason when counting is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// `compiled-files`, `linked-lines`, `whole-crate`, `whole-crate (fallback)` or `unknown`.
    pub size_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
    pub size_known: bool,
    pub security: bool,
    pub status: String,
    /// Sum of the known crate sizes (SLoC, or linked lines in linked-lines mode).
    pub total: usize,
    pub panic_strategy: String,
    pub toolchain: Toolchain,
    pub crates: Vec<StdCrate>,
    /// linked-lines only: DWARF lines from non-Rust sources (C, assembly). Informational.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub non_rust_linked_lines: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Toolchain {
    /// `rustc -vV` release line and commit hash, from the project's directory.
    pub rustc: String,
    pub commit_hash: String,
    /// sha256 of the rust-src `library` directory path cargo read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rust_src_path_sha256: Option<String>,
    /// sha256 over the measured files: relative path and content hash, sorted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdCrate {
    pub name: String,
    pub version: String,
    pub origin: String,
    pub sloc: usize,
    pub size_known: bool,
    pub files: usize,
}

/// Measure the standard library for this report, or record why it is not counted.
pub(crate) fn apply(
    root: &Path,
    options: &Options,
    config: Option<&StandardLibraryConfig>,
    table: Option<&DwarfLines>,
    report: &mut Report,
) {
    let security = report.units.iter().any(|u| u.security);
    let mut std = match config {
        Some(c) if !c.count => StandardLibrary {
            reason: Some(c.reason.clone()),
            size_mode: "not counted".into(),
            size_known: true,
            ..StandardLibrary::default()
        },
        _ => measure(root, options, &report.target, table, &report.dependencies),
    };
    std.security = security;
    std.status = "unverified".into();
    if let Some(reason) = &std.fallback_reason {
        report
            .warnings
            .push(format!("standard library: {} ({reason}).", std.size_mode));
    }
    report.standard_library = Some(std);
}

fn measure(
    root: &Path,
    options: &Options,
    target: &str,
    table: Option<&DwarfLines>,
    dependencies: &[crate::Dependency],
) -> StandardLibrary {
    let panic = panic_strategy(root);
    let mut std = StandardLibrary {
        counted: true,
        panic_strategy: panic.clone(),
        toolchain: toolchain(root),
        ..StandardLibrary::default()
    };
    let library = rust_src(root, options, &std.toolchain.commit_hash);
    if let Some(Ok(library)) = &library {
        std.toolchain.rust_src_path_sha256 = Some(sha256(library.to_string_lossy().as_bytes()));
    }
    // Err("") selects whole-crate sizing without a fallback label.
    let measured = match (options.size_mode, table, &library) {
        (SizeMode::LinkedLines, Some(table), _) => linked_lines(
            table,
            &std.toolchain.commit_hash,
            library_dir(&library),
            dependencies,
        ),
        (SizeMode::LinkedLines, None, _) => Err("binary debug info unreadable".into()),
        (SizeMode::CompiledFiles, _, Some(Ok(library))) => {
            let mut sizer = Sizer::new(library, probe_dir(root, options).ok());
            build_std(root, options, target, &panic, &mut sizer)
        }
        (SizeMode::CompiledFiles, _, _) => Err(NO_RUST_SRC.into()),
        (SizeMode::WholeCrate, _, _) => Err(String::new()),
    };
    match measured {
        Ok(found) => {
            std.size_mode = options.size_mode.as_str().into();
            std.non_rust_linked_lines = found.non_rust_lines;
            std.toolchain.files_sha256 = found.files_sha256;
            std.crates = found.crates;
        }
        Err(reason) => match library {
            Some(Ok(library)) => {
                let mut sizer = Sizer::new(&library, probe_dir(root, options).ok());
                let whole = whole_crate(&library, &panic, &mut sizer);
                std.size_mode = if reason.is_empty() {
                    SizeMode::WholeCrate.as_str().into()
                } else {
                    std.fallback_reason = Some(reason);
                    crate::size::FALLBACK.into()
                };
                std.toolchain.files_sha256 = whole.files_sha256;
                std.crates = whole.crates;
            }
            other => {
                let missing = match other {
                    Some(Err(error)) => error,
                    _ => "rust-src not found".into(),
                };
                std.size_mode = "unknown".into();
                std.fallback_reason = Some(if reason.is_empty() || reason == NO_RUST_SRC {
                    format!("size unknown: {missing}; security gates fail closed")
                } else {
                    format!("size unknown: {reason}; whole-crate fallback impossible: {missing}; security gates fail closed")
                });
            }
        },
    }
    std.size_known = !std.crates.is_empty() && std.crates.iter().all(|c| c.size_known);
    std.total = std.crates.iter().map(|c| c.sloc).sum();
    std
}

fn library_dir(library: &Option<Result<PathBuf, String>>) -> Option<&Path> {
    match library {
        Some(Ok(path)) => Some(path),
        _ => None,
    }
}

/// The shipped binary's panic runtime: `[profile.release] panic` of the root manifest.
fn panic_strategy(root: &Path) -> String {
    fs::read_to_string(root.join("Cargo.toml"))
        .ok()
        .and_then(|text| toml::from_str::<toml::Value>(&text).ok())
        .and_then(|m| {
            m.get("profile")?
                .get("release")?
                .get("panic")?
                .as_str()
                .map(String::from)
        })
        .filter(|p| p == "abort")
        .unwrap_or_else(|| "unwind".into())
}

fn rustc(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("rustc")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn toolchain(root: &Path) -> Toolchain {
    let info = rustc(root, &["-vV"]).unwrap_or_default();
    Toolchain {
        rustc: info.lines().next().unwrap_or("unknown").to_string(),
        commit_hash: info
            .lines()
            .find_map(|l| l.strip_prefix("commit-hash: "))
            .unwrap_or("unknown")
            .to_string(),
        ..Toolchain::default()
    }
}

/// The rust-src `library` directory: the configured one, else the sysroot's rust-src
/// component, else the packaged default (the Nix build's, used only for its own rustc).
/// `None` when rustc cannot name a sysroot; `Some(Err)` names what was wrong.
fn rust_src(root: &Path, options: &Options, commit: &str) -> Option<Result<PathBuf, String>> {
    let present = |library: &Path| library.join("std/Cargo.toml").is_file();
    if let Some(library) = &options.rust_src {
        return Some(if present(library) {
            same_commit(library.clone(), commit)
        } else {
            Err(format!(
                "no rust-src at {} (from --rust-src)",
                library.display()
            ))
        });
    }
    let sysroot = rustc(root, &["--print", "sysroot"])?;
    let library = Path::new(&sysroot).join("lib/rustlib/src/rust/library");
    if present(&library) {
        return Some(same_commit(library, commit));
    }
    if let Some(default) = options.default_rust_src.as_ref().filter(|d| present(d)) {
        if let Ok(found) = same_commit(default.clone(), commit) {
            return Some(Ok(found));
        }
    }
    Some(Err(format!(
        "no rust-src at {} (the sysroot's rust-src component; install it with `rustup component add rust-src` or pass --rust-src)",
        library.display()
    )))
}

/// A rust-src that names its commit (`git-commit-hash` beside `library/`, as in the rustc
/// source tarball) must be the measured rustc's: never size another toolchain's std.
fn same_commit(library: PathBuf, commit: &str) -> Result<PathBuf, String> {
    // Cargo looks for std's workspace above the real directory, not above a symlink to it.
    let library = library.canonicalize().unwrap_or(library);
    let Ok(recorded) = fs::read_to_string(library.join("../git-commit-hash")) else {
        return Ok(library);
    };
    let recorded = recorded.trim();
    if recorded == commit {
        Ok(library)
    } else {
        Err(format!(
            "rust-src at {} is for rustc commit {recorded}, the toolchain is {commit}",
            library.display()
        ))
    }
}

/// Where the standard library's vendored crates.io dependencies are.
fn vendor_dir(library: &Path) -> Option<PathBuf> {
    [library.join("vendor"), library.join("../vendor")]
        .into_iter()
        .find(|v| v.is_dir())
}

struct Measured {
    crates: Vec<StdCrate>,
    files_sha256: Option<String>,
    non_rust_lines: Option<usize>,
}

/// Is this crate linked into a binary with `panic`? proc_macro never is, and only one panic
/// runtime is.
fn linked(name: &str, panic: &str) -> bool {
    let unused = if panic == "abort" {
        "panic_unwind"
    } else {
        "panic_abort"
    };
    name != PROBE && name != "proc_macro" && name != unused
}

fn build_std(
    root: &Path,
    options: &Options,
    target: &str,
    panic: &str,
    sizer: &mut Sizer,
) -> Result<Measured, String> {
    let library = sizer.library.clone();
    let library = library.as_path();
    let vendor = vendor_dir(library)
        .ok_or_else(|| format!("rust-src has no vendor directory at {}", library.display()))?;
    let dir = probe_dir(root, options)?;
    let probe = write_probe(&dir, panic).map_err(|e| format!("writing the probe crate: {e}"))?;
    let output = Command::new("cargo")
        .args(["check", "--offline", "--message-format=json"])
        .arg(format!("-Zbuild-std=std,panic_{panic}"))
        .arg("--config")
        .arg("source.crates-io.replace-with=\"fc-rust-std\"")
        .arg("--config")
        .arg(format!(
            "source.fc-rust-std.directory={}",
            toml::Value::String(vendor.to_string_lossy().into())
        ))
        .args(["--target", target, "--manifest-path"])
        .arg(probe.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(dir.join("target"))
        .env("RUSTC_BOOTSTRAP", "1")
        .env("__CARGO_TESTS_ONLY_SRC_ROOT", library)
        .current_dir(root)
        .output()
        .map_err(|e| format!("running cargo check -Zbuild-std: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let errors: Vec<_> = stderr
            .lines()
            .filter(|l| l.starts_with("error"))
            .take(3)
            .collect();
        return Err(format!(
            "cargo check -Zbuild-std exited with {}: {}",
            output.status,
            if errors.is_empty() {
                stderr.lines().last().unwrap_or("no output").to_string()
            } else {
                errors.join("; ")
            }
        ));
    }
    let mut crates = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if message["reason"] != "compiler-artifact" || !library_artifact(&message) {
            continue;
        }
        let (name, version) = crate_id(&message);
        if !linked(&name, panic) {
            continue;
        }
        let dep_info = crate::size::artifact_dep_info(&message)
            .ok_or_else(|| format!("{name}: no dep-info for the build-std artifact"))?;
        let sources: Vec<_> = read_dep_info(&dep_info, &dir)
            .map_err(|e| format!("{name}: dep-info unreadable: {e:#}"))?
            .into_iter()
            .filter(|f| f.extension().is_some_and(|e| e == "rs"))
            .collect();
        crates.push(sizer.size(name, version, &sources)?);
    }
    if !crates.iter().any(|c| c.name == "std") {
        return Err("cargo check -Zbuild-std reported no std artifact".into());
    }
    crates.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    Ok(Measured {
        crates,
        files_sha256: Some(sizer.finish()),
        non_rust_lines: None,
    })
}

fn library_artifact(message: &serde_json::Value) -> bool {
    message["target"]["kind"].as_array().is_some_and(|kinds| {
        kinds.iter().any(|k| {
            ["lib", "rlib", "dylib", "cdylib", "staticlib"].contains(&k.as_str().unwrap_or(""))
        })
    })
}

/// Crate name (the library target) and version (from the package id).
fn crate_id(message: &serde_json::Value) -> (String, String) {
    let name = message["target"]["name"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let id = message["package_id"].as_str().unwrap_or("");
    let fragment = id.rsplit_once('#').map(|(_, f)| f).unwrap_or("");
    let version = fragment
        .rsplit_once('@')
        .map(|(_, v)| v)
        .unwrap_or(fragment)
        .to_string();
    (name, version)
}

fn probe_dir(root: &Path, options: &Options) -> Result<PathBuf, String> {
    let dir = match &options.standard_library_target_dir {
        Some(dir) => dir.clone(),
        None => options
            .check_target_dir
            .clone()
            .unwrap_or_else(|| root.join("target/formal-coverage"))
            .join("standard-library"),
    };
    std::path::absolute(dir).map_err(|e| format!("standard library target directory: {e}"))
}

/// An empty binary crate whose dev profile uses the shipped panic strategy.
fn write_probe(dir: &Path, panic: &str) -> std::io::Result<PathBuf> {
    let probe = dir.join(format!("probe-{panic}"));
    fs::create_dir_all(probe.join("src"))?;
    let manifest = format!(
        "[package]\nname = \"{PROBE}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n\n[profile.dev]\npanic = \"{panic}\"\n"
    );
    write_if_changed(&probe.join("Cargo.toml"), &manifest)?;
    write_if_changed(&probe.join("src/main.rs"), "fn main() {}\n")?;
    Ok(probe)
}

/// Keep cargo's fingerprints (and the cached build) when nothing changed.
fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    fs::write(path, text)
}

/// Sizes crates from source files, records each file's hash for the toolchain digest, and
/// caches SLoC by content hash (std is ~400k lines; tokenizing it dominates a report).
struct Sizer {
    library: PathBuf,
    files: BTreeMap<String, String>,
    cache: BTreeMap<String, usize>,
    cache_path: Option<PathBuf>,
}

impl Sizer {
    fn new(library: &Path, dir: Option<PathBuf>) -> Self {
        let cache_path =
            dir.map(|d| d.join(format!("sloc-cache-{}.json", env!("CARGO_PKG_VERSION"))));
        let cache = cache_path
            .as_ref()
            .and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            library: library.to_path_buf(),
            files: BTreeMap::new(),
            cache,
            cache_path,
        }
    }

    fn size(
        &mut self,
        name: String,
        version: String,
        sources: &[PathBuf],
    ) -> Result<StdCrate, String> {
        let base = self.library.parent().unwrap_or(&self.library).to_path_buf();
        let mut sloc = 0;
        for file in sources {
            let bytes = fs::read(file)
                .map_err(|e| format!("{name}: {} unreadable: {e}", file.display()))?;
            let hash = sha256(&bytes);
            sloc += *self
                .cache
                .entry(hash.clone())
                .or_insert_with(|| crate::sloc(&String::from_utf8_lossy(&bytes)));
            let key = match file.strip_prefix(&base) {
                Ok(relative) => relative.to_string_lossy().into_owned(),
                Err(_) => format!(
                    "generated/{name}/{}",
                    file.file_name().unwrap_or_default().to_string_lossy()
                ),
            };
            self.files.insert(key, hash);
        }
        Ok(StdCrate {
            name,
            version,
            origin: ORIGIN.into(),
            sloc,
            size_known: true,
            files: sources.len(),
        })
    }

    /// Save the cache (best effort) and return the digest of every measured file.
    fn finish(&self) -> String {
        if let Some(path) = &self.cache_path {
            if let Ok(bytes) = serde_json::to_vec(&self.cache) {
                let _ = fs::create_dir_all(path.parent().unwrap_or(path))
                    .and_then(|_| fs::write(path, bytes));
            }
        }
        let text: String = self
            .files
            .iter()
            .map(|(path, hash)| format!("{path}\0{hash}\n"))
            .collect();
        sha256(text.as_bytes())
    }
}

/// Every `.rs` file of each crate in std's lockfile closure, plus the files its library root
/// loads through `#[path]` from elsewhere in rust-src (core's stdarch and portable-simd).
/// A crate that cannot be located is listed with an unknown size.
fn whole_crate(library: &Path, panic: &str, sizer: &mut Sizer) -> Measured {
    let packages = lock_packages(library);
    let dirs = path_crates(library);
    let vendor = vendor_dir(library);
    let inventoried: BTreeSet<_> = rs_files(library, false)
        .iter()
        .filter_map(|f| f.canonicalize().ok())
        .collect();
    let mut crates = Vec::new();
    for (name, version) in closure(&packages, panic) {
        let dir = match packages.get(&(name.clone(), version.clone())) {
            Some(p) if p.source.is_none() => dirs.get(&name).cloned(),
            _ => vendor
                .as_ref()
                .map(|v| v.join(format!("{name}-{version}")))
                .filter(|d| d.is_dir()),
        };
        let Some(dir) = dir else {
            crates.push(StdCrate {
                name,
                version,
                origin: ORIGIN.into(),
                sloc: 0,
                size_known: false,
                files: 0,
            });
            continue;
        };
        let sources = crate_files(&dir, &inventoried);
        match sizer.size(name.clone(), version.clone(), &sources) {
            Ok(c) => crates.push(c),
            Err(_) => crates.push(StdCrate {
                name,
                version,
                origin: ORIGIN.into(),
                sloc: 0,
                size_known: false,
                files: 0,
            }),
        }
    }
    Measured {
        crates,
        files_sha256: Some(sizer.finish()),
        non_rust_lines: None,
    }
}

fn crate_files(dir: &Path, inventoried: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let mut files = rs_files(dir, true);
    let lib_root = lib_root(dir);
    let resolution = crate::module_files::resolve(
        &[crate::module_files::CrateRoot {
            file: &lib_root,
            test_crate: false,
        }],
        inventoried,
    );
    let mut seen: BTreeSet<_> = files.iter().filter_map(|f| f.canonicalize().ok()).collect();
    for claim in resolution.claims {
        if seen.insert(claim.file.clone()) {
            files.push(claim.file);
        }
    }
    files.sort();
    files
}

/// `.rs` files below `dir`, not following symlinked directories. With `own_package`, stop at
/// nested packages (another crate's directory).
fn rs_files(dir: &Path, own_package: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if !(own_package && path.join("Cargo.toml").exists())
                    && entry.file_name() != "target"
                {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") && path.is_file() {
                out.push(path);
            }
        }
    }
    out
}

fn lib_root(dir: &Path) -> PathBuf {
    fs::read_to_string(dir.join("Cargo.toml"))
        .ok()
        .and_then(|t| toml::from_str::<toml::Value>(&t).ok())
        .and_then(|m| m.get("lib")?.get("path")?.as_str().map(|p| dir.join(p)))
        .unwrap_or_else(|| dir.join("src/lib.rs"))
}

struct LockPackage {
    source: Option<String>,
    dependencies: Vec<String>,
}

fn lock_packages(library: &Path) -> BTreeMap<(String, String), LockPackage> {
    let lock = fs::read_to_string(library.join("Cargo.lock"))
        .ok()
        .and_then(|t| toml::from_str::<toml::Value>(&t).ok());
    let mut out = BTreeMap::new();
    for p in lock
        .as_ref()
        .and_then(|l| l.get("package")?.as_array())
        .into_iter()
        .flatten()
    {
        let field = |k: &str| p.get(k).and_then(|v| v.as_str()).map(String::from);
        let (Some(name), Some(version)) = (field("name"), field("version")) else {
            continue;
        };
        let dependencies = p
            .get("dependencies")
            .and_then(|d| d.as_array())
            .into_iter()
            .flatten()
            .filter_map(|d| d.as_str().map(String::from))
            .collect();
        out.insert(
            (name, version),
            LockPackage {
                source: field("source"),
                dependencies,
            },
        );
    }
    out
}

/// Lockfile closure from `roots`, every target and dev edge included (fail toward counting).
fn closure(
    packages: &BTreeMap<(String, String), LockPackage>,
    panic: &str,
) -> BTreeSet<(String, String)> {
    let roots = ["std".to_string(), format!("panic_{panic}")];
    let find = |spec: &str| -> Option<(String, String)> {
        let mut parts = spec.split(' ');
        let name = parts.next()?;
        let version = parts.next();
        packages
            .keys()
            .find(|(n, v)| n == name && version.is_none_or(|want| want == v))
            .cloned()
    };
    let mut seen = BTreeSet::new();
    let mut pending: Vec<_> = roots.iter().filter_map(|r| find(r)).collect();
    while let Some(key) = pending.pop() {
        if !seen.insert(key.clone()) {
            continue;
        }
        for dep in &packages[&key].dependencies {
            if let Some(next) = find(dep) {
                if !linked(&next.0, panic) {
                    continue;
                }
                pending.push(next);
            }
        }
    }
    seen
}

/// Workspace crates under `library/` by package name (vendored crates excluded).
fn path_crates(library: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut pending = vec![(library.to_path_buf(), 0)];
    while let Some((dir, depth)) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() || entry.file_name() == "vendor" || depth >= 3 {
                continue;
            }
            let name = fs::read_to_string(path.join("Cargo.toml"))
                .ok()
                .and_then(|t| toml::from_str::<toml::Value>(&t).ok())
                .and_then(|m| m.get("package")?.get("name")?.as_str().map(String::from));
            if let Some(name) = name {
                out.entry(name).or_insert_with(|| path.clone());
            }
            pending.push((path, depth + 1));
        }
    }
    out
}

/// linked-lines: DWARF rows under the toolchain's `library/` (the remapped `/rustc/<commit>/`
/// prefix of a prebuilt std, or the local rust-src) and std's vendored crates
/// (`/rust/deps/<name>-<version>/`). Non-Rust rows are counted separately.
fn linked_lines(
    table: &DwarfLines,
    commit: &str,
    library: Option<&Path>,
    dependencies: &[crate::Dependency],
) -> Result<Measured, String> {
    // Dependency sizing already credits `/<name>-<version>/` paths to a same-version runtime
    // dependency; never count those lines twice.
    let owned = |name: &str, version: &str| {
        dependencies
            .iter()
            .any(|d| d.name == name && d.version == version)
    };
    let mut prefixes = vec![format!("/rustc/{commit}/library/")];
    if let Some(library) = library {
        prefixes.push(format!("{}/", library.to_string_lossy()));
        if let Ok(canonical) = library.canonicalize() {
            prefixes.push(format!("{}/", canonical.to_string_lossy()));
        }
    }
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut non_rust = 0;
    for (file, lines) in &table.lines {
        let rust = file.ends_with(".rs");
        if !rust {
            non_rust += lines.len();
            continue;
        }
        let key = prefixes
            .iter()
            .find_map(|p| file.strip_prefix(p.as_str()))
            .and_then(|rest| {
                let mut parts = rest.split('/');
                let first = parts.next()?;
                if first == "vendor" {
                    return parts.next().map(split_versioned);
                }
                Some((first.replace('-', "_"), String::new()))
            })
            .or_else(|| {
                file.split_once("/rust/deps/")
                    .and_then(|(_, rest)| rest.split('/').next())
                    .map(split_versioned)
            });
        if let Some(key) = key.filter(|(n, v)| !owned(n, v)) {
            *counts.entry(key).or_default() += lines.len();
        }
    }
    if counts.is_empty() {
        return Err("the binary has no DWARF line rows for standard library sources (std built without debug info?)".into());
    }
    let crates = counts
        .into_iter()
        .map(|((name, version), lines)| StdCrate {
            name,
            version,
            origin: ORIGIN.into(),
            sloc: lines,
            size_known: true,
            files: 0,
        })
        .collect();
    Ok(Measured {
        crates,
        files_sha256: None,
        non_rust_lines: Some(non_rust),
    })
}

/// `hashbrown-0.15.2` → (`hashbrown`, `0.15.2`).
fn split_versioned(dir: &str) -> (String, String) {
    match dir
        .match_indices('-')
        .find(|(i, _)| dir[i + 1..].starts_with(|c: char| c.is_ascii_digit()))
    {
        Some((i, _)) => (dir[..i].to_string(), dir[i + 1..].to_string()),
        None => (dir.to_string(), String::new()),
    }
}

/// The one Markdown line every report prints.
pub fn summary_line(report: &Report) -> String {
    let Some(std) = &report.standard_library else {
        return String::new();
    };
    if !std.counted {
        return format!(
            "Standard library: not counted (reason: {}).\n\n",
            crate::report::cell(std.reason.as_deref().unwrap_or(""))
        );
    }
    let unit = if std.size_mode == SizeMode::LinkedLines.as_str() {
        "linked lines"
    } else {
        "SLoC"
    };
    let size = if std.size_known {
        format!("{} {unit} unverified", std.total)
    } else {
        format!("UNKNOWN size ({} {unit} measured)", std.total)
    };
    let mut line = format!(
        "Standard library: counted in the Shipped tree; size mode `{}`; {size} in {} crates; toolchain `{}` (panic = {}).",
        crate::report::cell(&std.size_mode),
        std.crates.len(),
        crate::report::cell(&std.toolchain.rustc),
        std.panic_strategy
    );
    if let Some(reason) = &std.fallback_reason {
        line += &format!(" **{}**", crate::report::cell(reason));
    }
    if let Some(lines) = std.non_rust_linked_lines {
        line += &format!("\n\nNon-Rust linked code (C, assembly; informational, not counted): {lines} linked lines.");
    }
    line + "\n\n"
}

/// The per-crate table.
pub fn markdown(report: &Report) -> String {
    let Some(std) = report.standard_library.as_ref().filter(|s| s.counted) else {
        return String::new();
    };
    let mut out = format!(
        "\n## Standard library\n\nOrigin `{ORIGIN}`, status `unverified`, size mode `{}`. Toolchain commit `{}`.\n\n| Crate | Size | Files |\n| --- | ---: | ---: |\n",
        crate::report::cell(&std.size_mode),
        crate::report::cell(&std.toolchain.commit_hash)
    );
    for c in &std.crates {
        out += &format!(
            "| {}@{} | {} | {} |\n",
            crate::report::cell(&c.name),
            crate::report::cell(&c.version),
            if c.size_known {
                c.sloc.to_string()
            } else {
                "unknown".into()
            },
            c.files
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versioned_directories_and_package_ids() {
        assert_eq!(
            split_versioned("hashbrown-0.15.2"),
            ("hashbrown".into(), "0.15.2".into())
        );
        assert_eq!(
            split_versioned("wasi-0.11.0+wasi-snapshot-preview1"),
            ("wasi".into(), "0.11.0+wasi-snapshot-preview1".into())
        );
        assert_eq!(
            split_versioned("rustc-demangle-0.1.24"),
            ("rustc-demangle".into(), "0.1.24".into())
        );
        let message = serde_json::json!({
            "package_id": "registry+https://github.com/rust-lang/crates.io-index#libc@0.2.189",
            "target": {"name": "libc", "kind": ["lib"]}
        });
        assert_eq!(crate_id(&message), ("libc".into(), "0.2.189".into()));
        let message = serde_json::json!({
            "package_id": "path+file:///x/library/core#0.0.0",
            "target": {"name": "core", "kind": ["lib"]}
        });
        assert_eq!(crate_id(&message), ("core".into(), "0.0.0".into()));
    }

    #[test]
    fn linked_lines_attribute_toolchain_rows_and_count_non_rust_rows_apart() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let rows = |n: u64| (1..=n).collect::<BTreeSet<u64>>();
        let mut table = DwarfLines::default();
        for (file, n) in [
            (format!("/rustc/{commit}/library/core/src/fmt/mod.rs"), 7),
            (format!("/rustc/{commit}/library/std/src/io/mod.rs"), 5),
            (
                format!("/rustc/{commit}/library/compiler-builtins/compiler-builtins/src/mem.rs"),
                2,
            ),
            ("/rust/deps/hashbrown-0.15.2/src/raw.rs".to_string(), 3),
            ("/rust/deps/libc-0.2.170/src/unix/mod.rs".to_string(), 4),
            (
                "/home/u/.cargo/registry/src/x/serde-1.0.0/src/lib.rs".to_string(),
                9,
            ),
            ("/build/glibc/string/memcpy.S".to_string(), 6),
            ("/build/zlib/inflate.c".to_string(), 8),
        ] {
            table.lines.insert(file, rows(n));
        }
        // The project's own libc 0.2.170 already owns `/libc-0.2.170/` rows.
        let mut libc: crate::Dependency = serde_json::from_value(serde_json::json!({
            "name": "libc", "version": "0.2.170", "security": true, "sloc": 0,
            "size_known": true, "source": null, "unsafe_sites": null, "status": "unverified"
        }))
        .unwrap();
        libc.size_mode = "linked-lines".into();
        let measured = linked_lines(&table, commit, None, &[libc]).unwrap();
        let found: Vec<_> = measured
            .crates
            .iter()
            .map(|c| (c.name.as_str(), c.version.as_str(), c.sloc))
            .collect();
        assert_eq!(
            found,
            [
                ("compiler_builtins", "", 2),
                ("core", "", 7),
                ("hashbrown", "0.15.2", 3),
                ("std", "", 5)
            ]
        );
        assert_eq!(measured.non_rust_lines, Some(14));
        let empty = DwarfLines::default();
        assert!(linked_lines(&empty, commit, None, &[]).is_err());
    }

    #[test]
    fn a_rust_src_for_another_commit_is_refused() {
        let dir = std::env::temp_dir().join(format!("fc-std-commit-{}", std::process::id()));
        let library = dir.join("library");
        fs::create_dir_all(&library).unwrap();
        assert!(same_commit(library.clone(), "abc").is_ok());
        fs::write(dir.join("git-commit-hash"), "abc\n").unwrap();
        assert!(same_commit(library.clone(), "abc").is_ok());
        let error = same_commit(library, "def").unwrap_err();
        assert!(error.contains("is for rustc commit abc, the toolchain is def"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_the_shipped_panic_runtime_links() {
        assert!(linked("panic_abort", "abort"));
        assert!(!linked("panic_unwind", "abort"));
        assert!(linked("panic_unwind", "unwind"));
        assert!(!linked("panic_abort", "unwind"));
        assert!(!linked("proc_macro", "unwind"));
        assert!(!linked(PROBE, "abort"));
    }
}
