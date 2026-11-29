use formal_coverage::{analyze_with, GhostLines, Options, SizeMode};
use std::path::Path;

#[test]
fn hand_counted_inline_constructs_and_mixed_lines() {
    for mode in [GhostLines::Separate, GhostLines::Runtime] {
        let r = analyze_with(
            Path::new("fixtures/ghost"),
            &Options {
                size_mode: SizeMode::WholeCrate,
                ghost_lines: mode,
                ..Options::default()
            },
        )
        .unwrap();
        // Written from the fixture: braces/header/runtime statements stay runtime.
        for (name, runtime, ghost) in [
            ("signature", 4, 5),
            ("loops", 14, 7),
            ("statements", 5, 14),
            ("mixed", 1, 0),
            ("opaque", 6, 0),
            ("comments", 4, 0),
            ("literals", 3, 3),
            ("ordinary", 4, 0),
        ] {
            let u = r.units.iter().find(|u| u.name == name).unwrap();
            assert_eq!(u.ghost_sloc, ghost, "{name}");
            let expected = if mode == GhostLines::Separate {
                (runtime, ghost)
            } else {
                (runtime + ghost, 0)
            };
            assert_eq!(
                (u.runtime_sloc, u.inline_proof_sloc),
                expected,
                "{name} {mode:?}"
            );
            assert_eq!(u.sloc, u.runtime_sloc);
        }
    }
}

#[test]
fn unparseable_first_party_retains_every_nonblank_line_and_fails_closed() {
    let root = std::path::PathBuf::from(format!("logs/v1.6/malformed-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='malformed'\nversion='0.1.0'\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='malformed'\nversion='0.1.0'\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/lib.rs"),
        "fn broken() {\n // cannot prove this is harmless\n\n let x = 1;\n",
    )
    .unwrap();
    let mut r = analyze_with(
        &root,
        &Options {
            size_mode: SizeMode::WholeCrate,
            ..Options::default()
        },
    )
    .unwrap();
    formal_coverage::apply_evidence_many(&mut r, &root, &[], &[]).unwrap();
    assert_eq!(r.unparseable_files, ["src/lib.rs"]);
    assert_eq!((r.units[0].sloc, r.units[0].inline_proof_sloc), (3, 0));
    assert_eq!(r.units[0].status, "hazard");
    assert!(formal_coverage::gate(&r, 0., None, false)
        .unwrap()
        .iter()
        .any(|s| s.contains("unattributed file-scope hazard")));
    std::fs::remove_dir_all(root).unwrap();
}

/// Shaped like bertie's `hash_empty`: a short body under a hax `fstar::before` raw string
/// with more blank lines (5) than the unit has runtime lines (4).
const HASH_EMPTY: &str = r####"/// Get the hash of an empty byte slice.
#[cfg_attr(feature = "hax-pv", hax_lib::pv_constructor)]
#[cfg_attr(hax, hax_lib::fstar::before(interface, r#"
module Store = A.B

// a comment line inside the string

let x = 1


// another

"#))]
#[hax_lib::ensures(|result| fstar!(r#"result == 0"#))]
fn hash_empty(a: u8) -> u8 {
    a
}
"####;

fn crate_with(name: &str, source: &str) -> std::path::PathBuf {
    let root = std::path::PathBuf::from(format!("logs/v1.13.2/{name}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2021'\n[workspace]\n"),
    )
    .unwrap();
    std::fs::write(
        root.join("Cargo.lock"),
        format!("version = 4\n[[package]]\nname='{name}'\nversion='0.1.0'\n"),
    )
    .unwrap();
    std::fs::write(root.join("src/lib.rs"), source).unwrap();
    root
}

#[test]
fn blank_lines_inside_a_hax_raw_string_are_not_inline_proof_lines() {
    let root = crate_with("hash_empty", HASH_EMPTY);
    for mode in [GhostLines::Separate, GhostLines::Runtime] {
        let r = analyze_with(
            &root,
            &Options {
                size_mode: SizeMode::WholeCrate,
                ghost_lines: mode,
                ..Options::default()
            },
        )
        .unwrap();
        let u = r.units.iter().find(|u| u.name == "hash_empty").unwrap();
        // Counted lines: 2, 3, 4, 6, 8, 11, 13, 14, 15, 16, 17 (blank lines and the doc
        // comment are not SLoC). Proof lines among them: 3, 4, 6, 8, 11, 13, 14; the
        // `//` lines inside the string count for both. Runtime: 2, 15, 16, 17.
        assert_eq!(u.ghost_sloc, 7, "{mode:?}");
        let expected = if mode == GhostLines::Separate {
            (4, 7)
        } else {
            (11, 0)
        };
        assert_eq!((u.sloc, u.inline_proof_sloc), expected, "{mode:?}");
        // The unit's SLoC before ghost lines were taken out of it is 11.
        assert!(u.ghost_sloc <= u.sloc + u.inline_proof_sloc);
        let json = serde_json::to_string(&r).unwrap();
        for wrapped in ["18446744073709551", "1844674407370955"] {
            assert!(!json.contains(wrapped), "wrapped count in {mode:?} report");
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}
