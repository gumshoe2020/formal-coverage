# Progress

## v1.2a

2026-10-28: Require an explicit combined or first-party security threshold for
`gate` (either or both), preserving completeness/baseline/hazard checks. CLI
regressions cover neither flag (CLI error, exit 2, no report), each alone, and
both, including explicit zero and enforcement of each positive threshold.
README gate text updated.

Local verification: `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test
--frozen` and `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo clippy
--frozen -- -D warnings` both exited 0. Output retained in
`logs/v1.2a-test.log` and `logs/v1.2a-clippy.log`; only `tail -n 30` read.
Formatting and `git diff --check` also passed. One local commit requested;
no push. Independent acceptance has not been performed.

- [x] M1 inventory — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (2 tests).
- [x] M2 security classification — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (3 tests, exact expected split).
- [x] M3 evidence and status — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (8 tests, including six escape variants and negative evidence cases).
- [x] M4 reports and gate — `CARGO_HOME="$PWD/.cargo-home" cargo test` (12 tests) and `CARGO_HOME="$PWD/.cargo-home" cargo clippy -- -D warnings` passed.
- [x] M5 scratch-server dogfood — `python3 scripts/dogfood.py --directory "$(cat logs/dogfood-export-path)"` ran all seven exported branches (five verifier runs, all 18/0); `python3 scripts/check_dogfood.py` passed for all seven artifacts and archive source identities.

Final revised-spec revalidation: `CARGO_HOME="$PWD/.cargo-home" cargo test` (20 tests), `CARGO_HOME="$PWD/.cargo-home" cargo clippy -- -D warnings`, `CARGO_HOME="$PWD/.cargo-home" cargo build`, `CARGO_HOME="$PWD/.cargo-home" cargo fmt --check`, `git diff --check`, and `python3 scripts/check_dogfood.py` passed. Detailed output: ignored `logs/m5-test.log`, `logs/m5-clippy.log`, `logs/m5-build.log`, `logs/fmt-check.log`, `logs/m5-acceptance.log`.

These are local agent-run acceptance checks. Independent human acceptance has not been performed. Kani/F* and scratch-server application/container tests were not run.

## v1.1-a

- [x] Syntax classifier, proof-code totals and global hazard regression — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (`logs/v1.1-a-test.log`).
- [x] Schema 2 baseline refusal and explicit schema-change acknowledgment — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed, including CLI exit checks.
- [x] All 13 scratch-server branches remeasured — `python3 scripts/dogfood.py --directory "$(cat logs/dogfood-export-path)"` passed (`logs/v1.1-a-dogfood.log`); 11 fresh passing verifier scripts, plus separate parser runs for 6 multi-root stages.
- [x] Stage 12/13 invariant — `python3 scripts/check_dogfood.py` passed (`logs/v1.1-a-acceptance.log`): both first-party 453/1363 (33.24%); combined 453/1626171 (0.02785685%). Proof-code SLoC: 322 vs 4732.
- [x] `CARGO_HOME="$PWD/.cargo-home" cargo test` (23 tests), `cargo clippy -- -D warnings`, `cargo fmt --check`, `python3 scripts/check_dogfood.py`, `python3 -m py_compile scripts/dogfood.py scripts/check_dogfood.py` and `git diff --check` passed. Logs: `logs/v1.1-a-{test,clippy,fmt,acceptance}.log`. Pinned v1 build helper and same-commit export reuse check also passed.

Independent acceptance remains outstanding; ticks record only commands run locally.

## v1.1-b

- [x] Multi-receipt union, module resolution and conservative/hazard regressions — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (31 tests, `logs/v1.1-b-test.log`), including repeated Verus/Kani CLI options and module hazard gate exits.
- [x] All 13 scratch-server stage branches measured with all roots in one report call — `python3 scripts/dogfood.py --directory "$(cat logs/dogfood-export-path)"` passed (`logs/v1.1-b-dogfood.log`): 11 fresh verifier scripts and 23 separate root runs.
- [x] Stage 12/13 invariant, 644/1363, intent proof credit and archived receipt identities — `python3 scripts/check_dogfood.py` passed (`logs/v1.1-b-acceptance.log`). Both stages: 644/1363 first-party; 644/1626171 combined. Proof code: 322 SLoC, 39/39 verified vs 4732 SLoC, 200/200 verified. Intent module: 4410 SLoC, all 161 units verified.
- [x] `CARGO_HOME="$PWD/.cargo-home" cargo test` (31 tests), `cargo clippy -- -D warnings`, `cargo build`, `cargo fmt --check`, Python syntax and `git diff --check` passed. Logs: `logs/v1.1-b-{test,clippy,build,fmt-check,python,diff-check}.log`. Final-binary replay of all branch reports passed (`python3 logs/v1.1-b-refresh.py`, `logs/v1.1-b-refresh.log`); source-bound receipts are from this session’s fresh verifier runs. Runtime security unit identities, sizes and proven membership also match scratch-server’s retained external stage-13 union exactly (`logs/v1.1-b-external-union-check.log`).

Ticks record local command acceptance only; independent acceptance remains outstanding.

## v1.1-c

- [x] Per-item cfg, scoped attribution, explicit trust, distinct hazards and Kani regressions — `CARGO_HOME="$PWD/.cargo-home" cargo test` passed (40 tests; `logs/v1.1-c-test.log`), plus `cargo clippy -- -D warnings`.
- [x] All 13 scratch-server branches remeasured — `python3 scripts/remeasure.py "$(cat logs/dogfood-export-path)"` and `python3 scripts/check_survey.py` passed. Stages 12/13: 644/1363 each, 0 first-party hazards; proof code 322/4732 SLoC, 39/39 and 200/200 units verified. Dependency site-count reductions are explained in NOTES.md and docs/scratch-server.md; exact source-site sets are unchanged.
- [x] Fresh pinned Vest run (2935/0) and Anvil attempt (exit 1, missing dependencies) recorded; release survey replay and `python3 scripts/check_survey.py` passed (`logs/v1.1-c-{survey,survey-acceptance}.log`). Vest security/runtime credit: 2961/10555 and 2961/11916, relying on 31 cfg-active trusted items (234 SLoC) and 5 escapes. Firecracker: 412 distinct unsafe sites, no kani::assume escapes; inventory only.
- [x] Survey/evidence docs, retained receipts and timing notes complete. `CARGO_HOME="$PWD/.cargo-home" cargo test` (40 tests), `cargo clippy -- -D warnings`, `cargo fmt --check`, release build, `python3 scripts/check_survey.py`, `python3 scripts/check_dogfood.py`, Python syntax and `git diff --check` passed (`logs/v1.1-c-*`).

Ticks require passing local acceptance commands; independent acceptance remains outstanding.

## v1.2

2026-10-28: Read PLAN-TARGET-DEPS.md v1.2 and all required source/docs before editing. Implementing closure, headline, then docs/table as separate local commits. Acceptance A–D pending. All commands use offline/frozen Cargo, repository-local CARGO_HOME/TMPDIR; build output retained in logs.

2026-10-28 v1.2 closure checkpoint: A/B passed via `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test --frozen` (logs/v1.2-closure-test.log): fixture asserts exact normal/transitive set, build/proc-macro/transitive set and counts, dev exclusion, disabled optional absence, Linux/Windows filtering, and forced invalid-target metadata fallback equal to the former lockfile set. Existing tests pass after correcting classification fixture to declare its external path dependency and exclude it from workspace membership. `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo clippy --frozen -- -D warnings` passed (logs/v1.2-closure-clippy.log). Initial failed fixture/build iterations retained in logs; final checks above passed.

2026-10-28 v1.2 headline checkpoint: `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test --frozen` and `cargo clippy --frozen -- -D warnings` (same environment) passed; logs/v1.2-headline-{test,clippy}.log. Regression asserts first output line, all six headline rows, and independent first-party vs combined threshold behavior, including CLI --target and invalid threshold rejection. JSON retains the existing summary.first_party/third_party/all figures per block. C and final D pending release replay.

2026-10-28T11:26:05-04:00 v1.2 optional-edge correction: `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test --frozen` and `cargo clippy --frozen -- -D warnings` passed (logs/v1.2-optional-{test,clippy}.log). A now additionally checks a renamed optional dependency referenced only by a weak feature, and its explicit activation. Frozen metadata retains some weak optional edges even when their feature is disabled; corrected graph traversal checks declarations plus resolved feature activation rather than assuming every emitted optional edge is enabled. Release replay updates follow in docs/table change.

2026-10-28T11:30:02-04:00 v1.2 final local acceptance record:

- [x] **A** — `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test --frozen` passed. `tests/target_dependencies.rs` checks normal + transitive runtime packages, build + transitive/proc-macro packages with source SLoC/unsafe counts, a dev exclusion count, disabled optional absence, weak renamed optional absence and explicit activation, and Linux versus Windows target selection. CLI target handling is also covered in `tests/reports.rs`.
- [x] **B** — the same test forces full metadata failure with an invalid target, asserts nonempty reason and `closure: lockfile (fallback)` in Markdown, exact name@version equality with the former lockfile inventory, and unknown-security-size gate failure. The real main/nix-scratch replays independently confirm fallback sets equal their historical sets and gates still fail on unknown sizes.
- [ ] **C exact set equality is unmet** — `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" python3 scripts/target_deps.py` completed all 13 branches and exited **1**, explicitly reporting the literal set mismatch (logs/v1.2-scratch-acceptance.log). Its exact comparison is `cargo tree -e normal --target aarch64-apple-darwin --frozen --prefix none --manifest-path target/v1.2-scratch/spec-lemmas/Cargo.toml` (the script records its absolute path form). Fifteen tree-only packages are in the required separate build-time inventory; two metadata-runtime-only packages are retained because dev-feature unification enables them in metadata. Full sets/differences, command and per-branch results: docs/scratch-server/v1.2-results.json. C's other checks **pass**: pinned commit 2fa5eb78a6f9, first output line proven 47.25% = 644/1363, third-party security runtime SLoC 336654 < 1626171. No false equality or all-acceptance-pass claim.
- [x] **D** — final `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo test --frozen` and `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo clippy --frozen -- -D warnings` both exited **0** (logs/v1.2-final-test.log, logs/v1.2-final-clippy.log). `cargo fmt --check` with the same environment, `python3 -m py_compile scripts/target_deps.py`, and `git diff --check` passed (logs/v1.2-final-fmt.log, logs/v1.2-python.log, logs/v1.2-diff-check.log). Release build `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" cargo build --release --frozen` passed (logs/v1.2-release.log).

README/evidence documentation and the current 13-branch table include the closure used, build/dev exclusions, explicit fallback and the three headline figures. All historical reports remain intact. Eleven branches use metadata, main/nix-scratch use fallback because atomic-waker@1.1.2 is not cached. All first-party units/statuses and proof totals match retained reports; all retained receipts are accepted. Source/runtime/build reports are under logs/v1.2-scratch-*; source archives stay under target/v1.2-scratch/.

Local verification only; independent acceptance, new verifier runs and scratch-server application/container tests were not performed. Scratch-server `git status --short` remains empty. No network, push, external diary/message, AGENTS.md edits or scratch-server writes. Four local commits split closure, headline, weak-optional correction and docs/table; the plan remains unchanged and C requires reconciliation of its conflicting set expectation.

## v1.3

2026-10-28: Plan and evidence source read before edits. Release baseline build passed (`logs/v1.3/build-before.log`, only tail -n 30 read). Retained baseline executable: `logs/v1.3/formal-coverage-before`. Running all 16 reports through `scripts/check_perf.py capture before`; logs, raw JSON/Markdown and timings stay in logs/v1.3. Acceptance A–D pending. Survey/scratch exports remain read-only.

2026-10-28 v1.3 evidence-index checkpoint: indexed test identifiers, first-party escapes, trusted ownership and final proof-credit retention; contract identifiers computed once per Verus unit. All 32 JSON/Markdown files pass raw-byte comparison (`logs/v1.3/diff-indexes.log`). Vest 31.552→25.724 s, Anvil 2.131→1.226 s, Firecracker 30.378→2.070 s. `cargo test --frozen` and `cargo clippy --frozen -- -D warnings` passed (logs/v1.3/{test,clippy}.log). Required ignored release regression passed: 5,000 runtime units plus 2,000 test functions, full CLI report including metadata/serialization, 1.084 s (`logs/v1.3/performance-indexes.log`). Profiling remaining Vest cost before selecting a follow-up change.

2026-10-28 v1.3 reachability checkpoint: Whole-run sampling identified redundant reachability work at 68.27% of main-thread samples, above the plan's 20% threshold. Skip edge expansion once all units are reachable. Vest now 7.407 s, Anvil 0.652 s, Firecracker 0.744 s. All 32 output files remain byte-identical (`logs/v1.3/diff-reachability.log`). Frozen tests and clippy passed again (logs/v1.3/{test,clippy}-reachability.log). Vest still exceeds target; profile again before the next change.

2026-10-28 v1.3 final report measurements (release, wall seconds, one full CLI invocation per workspace; identical source/cache/options before and after):

| Workspace | Before | After |
| --- | ---: | ---: |
| vest | 31.552 | 2.865 |
| anvil | 2.131 | 0.582 |
| firecracker | 30.378 | 0.622 |
| scratch-main | 0.133 | 0.139 |
| scratch-nix-scratch | 0.126 | 0.137 |
| scratch-verified-boundary | 0.715 | 0.722 |
| scratch-browser-whitelist | 0.735 | 0.710 |
| scratch-https | 1.494 | 1.448 |
| scratch-https-headers | 1.496 | 1.440 |
| scratch-idle-connections | 1.463 | 1.447 |
| scratch-proven-transport | 1.529 | 1.542 |
| scratch-firefox-headers | 1.522 | 1.511 |
| scratch-chromium-headers | 1.541 | 1.552 |
| scratch-pragma-header | 1.579 | 1.503 |
| scratch-header-policy | 1.600 | 1.519 |
| scratch-spec-lemmas | 1.753 | 1.686 |

- **A passed locally:** `python3 scripts/check_perf.py diff` exited 0; all 32 JSON/Markdown files match raw bytes, no timing exclusions or normalization. `logs/v1.3/diff-final.log`; SHA-256 evidence in `logs/v1.3/identical-sha256.json`. Baseline/candidate reports and full command/timing manifests are in `logs/v1.3/{before,after}/`. Reproduction: capture `before` with the baseline executable, build candidate, capture `after`, then `diff`; capture refuses to overwrite a retained measurement directory. Intermediate index-only and reachability outputs/binaries are retained separately.
- **B passed locally:** before/after table above covers all 16 workspaces. All three survey reports are below 5 seconds, satisfying the plan's stopping condition. Baseline/final timings were collected without concurrent builds/tests; the index/reachability checkpoint measurements overlap some local checks and are diagnostic only.
- **D passed locally:** `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" CARGO_NET_OFFLINE=true cargo test --frozen` and `cargo clippy --frozen -- -D warnings` (same environment) exited 0. `cargo fmt --check`, Python syntax and `git diff --check` also passed. Build/check output retained in `logs/v1.3/final-*.log`; only tail -n 30 read. Final release build: `logs/v1.3/build-lines.log`.

Profile-based changes: evidence membership indexes; stop saturated reachability (68.27% of prior full-run samples); index source lines (at least 52.16% after the reachability fix). Profile files and selection rationale are recorded in NOTES.md. Stop after reaching the three-survey timing target; no additional hot spots changed.

- **C passed locally:** `CARGO_HOME="$PWD/.cargo-home" TMPDIR="$PWD/.tmp" CARGO_NET_OFFLINE=true cargo test --release --frozen --test performance -- --ignored --nocapture` exited 0. Full report for 5,000 runtime units plus 2,000 test functions took **0.336 s**, below 2 s; also asserts all 7,000 units exist and the 4,000 called versus 1,000 uncalled runtime functions have the expected statuses. Log: `logs/v1.3/final-performance.log`.

All A–D checks above were run locally by Codex; independent acceptance has not been performed. No new verifier runs or survey/scratch application tests. No network, pushes, branch creation, survey/scratch source writes, external messages or diary writes. Four local commits separate the replay harness, evidence indexes/regression, reachability stop and source-line index. Repository-only artifacts retained; historical survey/scratch reports unchanged.

## v1.4 — PLAN-VERIFY-RUNS.md

- [x] M1 Firecracker execution/accounting: pinned Kani 0.67.0 container; 37 pass, 2 CBMC OOM, 1 x86-only not compiled. All 42 actual receipts rejected with reasons; zero unbounded and zero bounded credited coverage (historical M1; bounded result superseded by M2b). Passing-target bounded-credit acceptance remains **unmet**, documented rather than bypassed.
- [x] M2 Anvil: 11 fresh subtree runs, raw verifier count 935 verified (formal-coverage credits 0 of 53 receipts: cargo verus focus is outside the Verus receipt grammar by design, so measured proven is 0.00%) / 0 errors; 4 nonselectable roots skipped with reasons. All logs replayed as repeated Verus receipts; rejections retained. Correct verus-partial cache cleaned before each run; source/pin unchanged.
- [x] M2b authorized closed Kani grammar: 34/37 raw passes credited as bounded harnesses with source-derived scopes; 2 multi-harness logs and 1 expected-panic test rejected. Runtime targets 0; unbounded credit 0. All original tests unchanged plus 7 new policy regressions pass; clippy, fmt and diff checks pass. M1 files remain byte-identical.
- [x] M3: fresh locked fetch-only containers exit 0 for Vest/Anvil/Firecracker. Offline host reports use cargo metadata (runtime), with zero unknown runtime/build sizes. Before/after figures and separate fetch manifests retained.
- [x] M4: survey/results updated with named outcomes, raw-vs-credited counts and model assumptions, ARM64/x86 limit, and dependency before/after figures. Extended artifact checker, cargo test --frozen, clippy -D warnings, fmt --check and git diff --check all exit 0 locally; runs/v1.4/checks.json records commands/results.

Only local verification will be claimed; independent acceptance remains outstanding.

M1 local checks: source-derived 40-harness inventory reconciled; accounting regression passed; offline report run with all 42 retained receipts; zero proof credit confirmed. Manifests include immutable image/base digests, actual Rust/Kani versions, system package versions, lock/log hashes and commands. Logs are under runs/v1.4/firecracker/. No independent acceptance.

Final v1.4: Anvil 11 fresh subtrees / raw verifier count 935 verified (formal-coverage credits 0 of 53 receipts: cargo verus focus is outside the Verus receipt grammar by design, so measured proven is 0.00%) / 0 errors, 4 roots skipped; partial Verus receipts rejected with reasons. Firecracker raw 37 pass / 2 OOM / 1 architecture skip; M2b credits 34 bounded harnesses under explicit source stubs/contracts/vtable assumptions, 3 raw passes rejected, no inferred runtime targets and no unbounded credit. M1 entry above is the retained pre-M2b historical outcome. All runtime/build dependency source sizes now known; Vest library proof numbers unchanged; headline reliance includes the dependency inventory, with receipt scope reported separately. Local checks only; independent acceptance not performed.

## v1.4.1 release pass

- [x] M1 honest prose and current timing: baseline tests passed; Vest replay 8.19 s, identical summary; quoted tool inventory reliance.
- [x] M2 output wording and diagnostic regression tests: 51 tests pass, 1 ignored; three report JSON replays differ only in rejection messages.
- [x] M3 pinned offline Firecracker rerun: final idle-VM rerun passed in 96.58 s; unchanged grammar accepts it; 35/38 harnesses credited, runtime targets 0. Earlier shared-VM pass retained separately.
- [x] M4 reproducible evidence bundle and portable checkers: all three local checkers pass, including 16 source/receipt replays; 409 MB bundle + SHA-256 written outside git; tracked tree 3.4 MB. Fresh clone check follows public cleanup in M5.
- [x] M5 public hygiene, MIT license and final checks: denylist/key scan 0; 51 tests pass/1 ignored; clippy/fmt/diff checks pass; package includes LICENSE; fresh temporary clone with staged candidate + SHA-verified bundle builds frozen and all three checkers pass. External independent acceptance not run.

Final v1.4.1 local acceptance (2026-10-29): final idle-VM Kani rerun 96.58 s, 38 raw passes / 1 OOM / 1 architecture skip; 35 bounded harnesses credited, runtime targets 0. Published proven percentages preserved. All 16 final clone replays preserve coverage and receipt decisions. Build/check logs retained under ignored logs/release-pass/fresh-clone-*.log; final bundle and SHA-256 are in ../release. Tracked tree about 3.5 MB. No push or history rewrite.

## v1.4.2 public evidence pass

- Baseline main 0bbf2b3 and original v1.4.1 bundle retained; no verifiers or Docker started.
- Probe found plain author prefixes in evidence and 11 pinned source archives; no JSON slash, Unicode slash/dot or URL-encoded variants found. Debug-quoted and Kani/Verus output use plain prefixes.
- **Round 1, superseded by round 2 authorization:** pinned source archives contain private paths in upstream documentation. Source-archive bytes/hashes must remain unchanged, while the bundle scan may exclude only Cargo registry sources. Preserving the explicit archive fence leaves public-scan failures; v1.4.2 cannot be declared public-safe.
- [x] Deterministic normalization and transitive re-hash; bundled old/new SHA-256 table. 305 complete JSON/report/summary outputs match v1.4.1 after only path and mapped-hash substitutions; the retained diff is empty.
- [x] Cargo package/lock bumped from 0.1.0 to 1.4.2; current docs, fetch URL and bundle generator use v1.4.2. Original v1.4.1 bundle checksum verified unchanged.
- [x] Fresh clone under TMPDIR with staged candidate and bundle: frozen release build, survey/dogfood checks and all 16 full replays pass. Before extraction all three checkers give one-line v1.4.2 fetch failures.
- [x] Local frozen tests: 51 passed, 1 ignored; clippy all targets with warnings denied, fmt and diff checks pass; tree public scan passes. 55,518 immutable archive/third-party/cache files (1,543,868,226 bytes) verified byte-identical.
- Round 1 bundle public scan: **failed**, 645 matching lines: 428 source archives, 99 third-party Git sources, 13 CI runner paths, 105 GitHub API URLs. Only registry sources excluded as requested. These findings cannot be resolved with only author-prefix substitution while preserving archives/third-party files and the specified exclusion. Candidate must not be published as public-safe.
- Acceptance logs retained under logs/release-v1.4.2/. All verification was run locally by Codex; independent external acceptance has not run. One combined commit because version/source-provenance changes are coupled to evidence hashes; no push or tag.

## v1.4.2 round 2

- Archive preservation fence relaxed only for eleven affected scratch exports.
- Deterministic raw-record rebuild preserves tar metadata; substitutions use private runtime inputs. Audit lists every replacement position/rule and every changed member; protected source/Cargo bytes checked independently.
- Bundle scanner adds only the two specified substring masks and Git checkout path exclusion; tree mode retains its original behavior.
- Codex stopped on a usage limit before final integrity; round 2 left 33 bundle-scan hits (28 in the unchanged Firecracker export, 5 public PGP signature headers in pinned Anvil metadata).

## v1.4.2 round 3 (Claude Code takes over from Codex)

- [x] Codex's staged work reverified: archive redaction rerun from the SHA-verified v1.4.1 baseline reproduces all 13 archives, the 421-replacement log and the member proof byte-for-byte.
- [x] Firecracker exclusion justified first by scripts/check-upstream-archive.py: pin metadata, PAX commit and v1.4.1 SHA-256 agree; no author path, private LAN address or private term in the raw bytes (logs/release-v1.4.2/firecracker-provenance.log).
- [x] Exactly two new bundle-mode allowances, printed at scan start: Firecracker export exclusion; exact PGP signature/public key block armor masks. Regression cases: private-key armor still fails, exclusion is exact-path, tree mode unchanged.
- [x] Bundle rebuilt with .sha256; bundle scan 0 hits after six printed allowances (33 without the two new ones, matching round 2); tree scan 0.
- [x] No .rs/Cargo.* member changed (138 protected instances byte-identical); deterministic double rebuild of all 13 scratch archives matches the final archives; v1.4.1 bundle checksum unchanged.
- [x] Fresh TMPDIR clone: one-line v1.4.2 fetch failures without the bundle; frozen release build; survey, dogfood and perf checkers pass with 16 identical full replays. 305 v1.4.1 report/summary outputs compare with an empty diff.
- [x] cargo test --frozen 51 passed/1 ignored; clippy --all-targets -D warnings, fmt --check and git diff --check pass. Local acceptance only; no push, tag or publication.

## v1.5 — PLAN-SECURITY-SCOPE.md (Claude Code)

- [x] Baseline for F captured before code changes: the v1.4.2 binary reproduces the four bundle reports byte-for-byte; spec-lemmas host export 644/1,363 first-party, 336,654 third-party (logs/v1.5/baseline/).
- [x] Section 1, size modes: `--size-mode whole-crate|compiled-files|linked-lines` (default compiled-files), `--binary`, `--check-target-dir`; fail-closed fallbacks listed at the top of the report; mode/target/profile/binary sha256 in JSON and on Markdown line 1. A, B and C pass (tests/size_modes.rs): compiled 19 vs whole-crate 35 SLoC; linked-lines counts the called function and not the uncalled one; no-debug binary falls back to exactly 35; a deleted `.d` falls back for that dependency only. F after section 1: 5/5 cases identical (logs/v1.5/s1/F.log).
- [x] Section 2, structural test detection: `Category::Test` from test attributes, `cfg(test)` at any depth (including out-of-line module declarations) and integration-test/bench targets; reported as its own TEST CODE line. D fixture passes (tests/test_detection.rs). D on spec-lemmas without the glob: 1,363 → 1,301 first-party security SLoC (−62 = policy_tests exactly), proven 644 unchanged. `*::tests::*` dropped from the example config. F after section 2: 5/5 identical.
- [x] Section 3, explicit inputs: schema-3 config (`[[security.include]]`, `[[security.exclude]]`, `[dependencies."name[@version]"]` with `security`/`sloc`, required `reason`); schema 2 still parses and warns per entry; `migrate-config` (TODO reasons); a TODO reason fails `gate`. E (tests/inputs.rs): missing/empty reason, unmatched pattern, unmatched dependency key, ambiguous name and TODO gate all fail as required; migration round-trips the scratch-server overrides, and on spec-lemmas gives identical units, overrides and summary. F after section 3: 5/5 identical.
- [x] Section 4, reporting: an `## Inputs` section (pattern/key, direction, reason, matches, SLoC moved in/out, size change); every security headline printed with inputs and under default rules only; `summary_default_rules` in JSON; `gate --max-override-shift <pct>`. E: the default-rules figure equals a run with the inputs deleted, in the fixture (tests/inputs.rs) and on spec-lemmas (all five summary blocks equal; 644/1,348 default vs 644/1,301 with the v1.4.2 inputs). F after section 4: 5/5 identical.
- [x] Section 5, docs and numbers: README, docs/evidence.md, docs/scratch-server.md (three-mode spec-lemmas table), docs/survey.md (nine runs); worked schema-3 config examples/scratch-server.formal-coverage.toml with only code-justified inputs; debatable candidates are in NOTES.md for Andrew. Version 1.5.0.

Final v1.5 acceptance (local, 2026-10-29; logs under ignored logs/v1.5/):

- A pass: compiled-files fixture dependency 19 SLoC against 35 whole-crate (the cfg(windows) module, tests/, benches/, examples/ and the 3-line spec function excluded), asserted exactly.
- B pass: linked-lines counts the called function's lines and none of the uncalled function's; a no-debug-info binary sends both dependencies to whole-crate fallback, sized exactly 35.
- C pass: deleting one dependency's `.d` file sends only that dependency to whole-crate fallback, reason "dep-info file missing"; the other stays compiled-files at 19.
- D pass: fixture puts `#[cfg(test)] mod policy_tests`, nested `#[cfg(test)] mod a { mod b { fn helper() } }` and a free `#[test] fn` (plus out-of-line and integration-test cases) in Category::Test. spec-lemmas without `*::tests::*`: 1,363 → 1,301 (−62 = policy_tests exactly), proven 644 unchanged.
- E pass: missing/empty reason, non-matching pattern, non-matching dependency key, ambiguous name and a TODO reason (gate) all fail; migrate-config round-trips the scratch-server overrides (spec-lemmas: identical units, overrides, summary); the Inputs section shows SLoC moved per input; the default-rules figure equals a run with the inputs deleted (fixture and spec-lemmas). CLI gate log: logs/v1.5/final/E-cli-gate.log.
- F pass: `--size-mode whole-crate` with the v1.4.2 config reproduces the v1.4.2 JSON and Markdown byte-for-byte for the bundled spec-lemmas case, the spec-lemmas host export, Vest, Anvil and Firecracker after removing only the listed new fields (scripts/v15_regression.py; logs/v1.5/final/F.log).
- G pass for spec-lemmas: compiled-files libc 11,645 (< 20,000), third-party runtime security 140,348 (< 150,000); linked-lines 8,721 linked lines (lower still). Survey: Vest, Anvil and Firecracker exit 0 in all three modes. The new modes fall back for every survey dependency on this host (no aarch64-linux standard library or binaries), so their totals stay 1,035,488 / 2,974,275 / 1,718,910; recorded in docs/survey.md.
- H pass: cargo test --frozen 63 passed, 0 failed, 1 ignored (the performance test, separately passing in 0.37 s); clippy --all-targets -D warnings clean; fmt --check clean; scripts/check-public.sh tree scan 0 lines.

All verification ran locally under Claude Code; no independent acceptance, push, tag, release bundle, Docker, Kani or Verus runs. scratch-server and the survey checkouts were only read (git archive / bundle archives); builds went to this repository's target/.

## v1.5 Linux (Claude Code)

- [x] Container: local `rust:1.98.0-bookworm` arm64 (sha256:82150a52ec20…), `fcsurvey-main`, `--cpus 6 --memory 4g`, repository at `/fc`. Firecracker's pinned 1.97.0 (`rustup toolchain install` from its rust-toolchain.toml) and the musl target for 1.98.0 installed; rustup self-updated 1.29.0 → 1.29.2 while doing so. Linux formal-coverage built in the container (`--frozen`, `.cargo-home`).
- [x] Driver: `scripts/v15_replay.py --container NAME [--target TRIPLE]` runs the Linux binary through `docker exec`; `scripts/v15_size_check.py` checks per-dependency ordering and reference equality; tests in `scripts/test_v15_linux.py`.
- [x] Firecracker system build dependencies from its own devctr (libclang, musl-tools, static musl libseccomp v2.6.1) installed in the container; crates still only from pinned cargo homes with --frozen.
- [x] Survey in the container (gnu): whole-crate equals macOS v1.5 (totals and every dependency size); compiled-files third-party Vest 669,825 (0 fallbacks), Anvil 1,298,101 (0), Firecracker 465,089 (2: errno, aho-corasick, built by no cargo check).
- [x] linked-lines: Firecracker musl binary (release.sh's default target, sha256 3e31ea7e…) 4,571 linked lines, 1 fallback (wyz); Anvil plain-cargo glibc controllers, largest vstatefulset_controller 123,754 (8 fallbacks), seven binaries 119,266–123,754; Vest is a library and stays on compiled-files. aws-lc's ~108k C/asm linked lines and static musl are outside all modes (.rs only), reported separately.
- [x] spec-lemmas aarch64-unknown-linux-musl: whole-crate 336,654 (= macOS); compiled-files libc 15,868 (< 20,000), third-party 144,872 (< 150,000); linked-lines 8,873 (static ELF sha256 4b3940ed…). macOS 11,645 / 140,348 / 8,721 kept as comparison rows.
- [x] Sanity: compiled-files ≤ whole-crate everywhere; linked-lines ≤ compiled-files for every measured dependency, 9 exceptions all whole-crate fallbacks (wyz; Anvil's 8); first-party unchanged macOS vs Linux in every mode (logs/v1.5-linux/sanity.log).
- [x] Tool fix: cargo_version read in the project root (reports the rustup-selected cargo).
- [x] Docs: survey.md (Linux nine-run table, provenance, fallback list), scratch-server.md (Linux musl headline, macOS comparison rows), evidence.md, README.
- [x] Acceptance (logs/v1.5-linux/acceptance/): all runs exit 0; F PASS 5/5 identical; cargo test --frozen 63 passed/1 ignored; clippy --all-targets -D warnings, fmt --check, git diff --check clean; 11 driver tests pass; public tree scan 0 lines.

## v1.6 — PLAN-PROOF-RATIO.md

- [x] M1 ghost lines — default separate / compatibility runtime, per-unit counts, mixed-line ownership; hand-counted eight-unit fixture (including the later literal regression) covers all required constructs. logs/v1.6/M1.log and ghost-literal-after.log pass (both modes).
- [x] M2 v1.5 regression — all five v15 cases byte-identical in runtime mode after only enumerated additions removed; logs/v1.6/M2.log. Baseline built before edits; measurement sources identical to 887b730. Normalizer negative tests pass.
- [x] M3 ratio and range — first-party security/all, crate/module rows, both-mode figures, unbounded/bounded split, configurable range and gate. Three fixture tests pass: logs/v1.6/M3.log; full suite and clippy pass in M3-initial.log / M3-clippy.log.
- [x] M4 retained evidence and survey measurements — five paired final release replays; strict invariants PASS (logs/v1.6/M4.log), final M2 still 5/5 identical. Spec: 4,732 standalone; runtime 0 inline, 644/1,363 proven/runtime, ratio 7.35 within; separate 198 inline, 446/1,165, ratio 11.05 above. Survey security ratios: Vest 8.05 → 14.19, Anvil/Firecracker n/a. All crate/module rows and portable provenance in docs/scratch-server/v1.6-results.json; docs tables updated.
- [ ] M5 docs and checks — README/range limits/example config/evidence rule complete. Final frozen test suite: 69 pass, 1 existing release-only performance test ignored; clippy all targets with -D warnings, fmt, diff checks and 2 normalizer tests pass (logs/v1.6/M5-*). Structural public scan: 0 hits. Full private-denylist scan remains unverified: no denylist exists inside the permitted repository. Independent acceptance not run.

## v1.7 — hax/F* evidence

- [x] M1: fail-closed receipts, separate status, reporting and rejection tests.
- [x] M2: conservative mapping, extraction identity, contracts and model trust.
- [x] M3: seven synthetic acceptance cases.
- [x] M4: two Docker Bertie attempts, shipped lock and dependency measurement.
- [x] M5: survey, worked example and unchanged v1.6 replay.

Evidence: logs/v1.7/ and runs/v1.7/bertie/. Independent acceptance is Dudley's.

M1 evidence: logs/v1.7/m1-test.log (existing suite and closed-command rejection unit test pass). Receipt acceptance infrastructure does not yet promote units; mapping arrives in M2.

M2 evidence: logs/v1.7/m2-unit-final.log (mapping-parser/contract/comment policy tests); full synthetic receipt tests in M3. Added explicit per-definition JSON/Markdown, module/interface byte identity and patch trust, Rust hax trust inventory. Unknown contract forms receive no credit.

M3 evidence: logs/v1.7/m3-final.log — four integration tests pass, covering seven required synthetic variants, malformed/missing receipts, command/identity/hash/path/inventory/outcome rejection boundaries, and failed/partial checks. These are synthetic policy tests, not verifier execution.

M4 evidence (resumed by Claude Code after Codex's usage-limit stop mid-M4; Codex's staged uncredited-model-reporting diff in src/fstar.rs/src/report.rs/README.md was verified — cargo test 7/7 fstar_evidence + full suite, clippy, fmt all clean — and committed as-is): runs/v1.7/bertie/manifest.json, differences.json, summary.json, work/{upstream,shipped}/{report.json,report.md,typecheck-extraction.log(.evidence.json),typecheck-panic-free.log(.evidence.json),extract.log,extract.exit,patches.log,patches.exit,lock-audit.json}. Codex's own in-progress attempt (hax built natively via OCaml, F* native build failing) is in those same work/ directories as `typecheck-native-*.log`. F* has no Linux arm64 prebuilt; Docker Desktop's `--platform linux/amd64` QEMU emulation runs F*'s Linux x86_64 prebuilt (both 2025.03.25 and 2025.10.06) correctly, unblocking the run without a native OCaml build. Found and fixed (in scripts/hax/amd64-check.sh, not src/, so no cargo regression needed) a destructive-but-vacuous bug: `hax-driver.py typecheck --clean` chains `make clean` (`rm *.fst`) straight into `make verify`, leaving zero ROOTS and reporting trivial success. Fresh hax extraction is blocked for both trees by the conservative lock-drift audit (rand_core 0.10.1 presence changes via an optional getrandom feature pulled in by an unrelated scratch-server workspace member, traced exactly; not relaxed — see scripts/hax/README.md). `--fstar-log` therefore correctly rejects both trees with `unsupported or failed extraction`: zero proven-extracted credit. A diagnostic-only typecheck of the archived/committed `.fst`/`.fsti` snapshot (not fresh extraction, so no credit either way) was run with both F* 2025.03.25 (fails immediately, "Namespace Core cannot be found") and 2025.10.06, Bertie's own CI pin (verifies 54/47 modules before failing on the same error in `Bertie.Tls13utils.fsti`, identically for both trees — most likely stale-snapshot drift, since Bertie's CI only runs `extract-fstar`, never `typecheck`). Both trees measured in `compiled-files` mode: upstream 5,832/294,934/300,766 first-party/third-party/combined security SLoC, shipped 5,863/294,934/300,797; both 0.00% proven-extracted, 2 hazards, 3,054 escapes, 46 trusted items (10,924 SLoC). 4 Rust files differ between trees; all .fst/.fsti identical. Secondary fresh-resolution libcrux diff recorded (25 packages for bertie alone vs. 39 in the shipped lock).

M5 evidence: docs/survey.md "Bertie run (v1.7)" section (table, worked `certificate_verify`/`ecdsa_signature` example with real file:line from the archive) and docs/scratch-server.md/README/evidence.md touches. v1.6 replay unchanged: `scripts/v17_regression.py logs/v1.6/ratio-runtime logs/v1.7/replay-m4-check` (the true pre-v1.7 v1.6 baseline, not `logs/v1.7/replay/runtime`, which already carries the v1.7 `proven-extracted` field) — all five retained cases (`scratch-spec-lemmas`, `spec-lemmas-host`, `vest`, `anvil`, `firecracker`) byte-identical except the new empty `proven-extracted` column, PASS, against a binary rebuilt from the post-M4-commit source (logs/v1.7/m5-v16-replay-final.log).

## v1.7.1 — real Bertie numbers (PLAN-HAX-FSTAR-v1.7.1.md)

Codex hit its usage limit before writing anything for v1.7.1; Claude Code took over at a clean tree (2026-11-02).

- [x] M1 Audit v2 + harness — `scripts/hax/lock_audit_v2.py` (21 unit tests in `scripts/hax/test_v171.py`: exact lock passes; version change, source change, checksum change, removal, closure-internal addition, dropped edge (inside and outside the closure), closure-internal edge addition, non-dev Bertie edge, non-path Bertie, unresolvable reference and tree-hash mismatch are each rejected; dev-only package and edge additions accepted and listed), `scripts/hax/v171_workspace.py` (workspace builder with recorded manifest edits and tree hash check), Docker driver `scripts/hax/v171-docker.sh`. Both workspaces built under `runs/v1.7.1/{upstream,shipped}/ws`, `cargo metadata --offline` ran in Docker; audit v2 passes for both trees (75-package closure, 45 added packages + 8 Bertie dev edges, all listed in `lock-audit-v2.json`; the full lock diff is `lock.diff`). Evidence: logs/v1.7.1/m1-*.log, runs/v1.7.1/*/.
- [x] M2 Fresh extraction — `scripts/hax/v171-extract.sh` (Docker, offline) ran the hax-driver arguments plus the `rand_core@0.9.5` pin from the workspace root for both trees: exit 0, 19 fresh files each, all different from the committed snapshot, Rust sources/manifests byte-identical before and after (`extract/pre.sha256`, `post.sha256`). `scripts/hax/v171_inventory.py` hashes every file against the snapshot (`extraction-inventory.json`). Receipt label caveat in dev/NOTES.md. Evidence: logs/v1.7.1/m2-*.log, runs/v1.7.1/*/{extract,fresh}/.
- [x] M3 Typecheck and patches — F* 2025.10.06 (QEMU amd64, Z3 4.13.3) typechecks all 8 `.fst` modules of the fresh extraction in both trees (73–98 s each) through one grammar-compliant `fstar.exe --include ... FILE` command per module, logged in `typecheck-extraction-2025.10.06.log` with v1.7 receipts (`*.log.evidence.json`, accepted by the validator); 2025.03.25 not needed. `patches.sh apply` fails in both trees: 30 of 31 hunks fail (per-hunk record `patches/hunks.json`), the same on the committed snapshot (`patch-control/`), so patch failure is independent of the fresh extraction; the extraction-panic-free tier was not reached and receives no fresh-Rust credit. Report root = the bertie package alone with the audited lock pruned by cargo (`root-manifest.diff`, `root-lock-check.json`: 101 packages pruned, none added, no identity or version change, one dropped optional edge); 4 rootlock unit tests added (25 tests total pass). Evidence: logs/v1.7.1/m3-*.log, runs/v1.7.1/*/{typecheck-*,patches,patch-control,root-lock*}.
- [x] M4 Report and regression — fixed `unsafe_options()` (commit 56188b3, regression test `implicit_argument_lines_are_not_file_options_but_real_pragmas_still_are`; cargo test, clippy -D warnings, fmt --check pass), rebuilt this repository's tool from a `git archive` export in Docker (offline, pinned 1.98.0; `runs/v1.7.1/tool-build.*`), reported both trees in `compiled-files` mode, receipts accepted. upstream: 1,068/5,507 first-party security SLoC proven-extracted (19.39%, 50 units, all safety-only); shipped: 1,081/5,538 (19.52%, 51 units). `scripts/hax/v171_numbers.py` (3 unit tests; 28 total pass) derives trusted/escape/contract-kind/out-of-scope/libcrux figures into `numbers.json`; docs/survey.md Bertie section rewritten. Regression: `scripts/v17_regression.py logs/v1.6/ratio-runtime logs/v1.7/replay-m4-check` still PASS (logs/v1.7.1/m4-v16-retained-regression.log); fixtures/ and tests/ byte-identical to 8afd9df; **no new v1.6 replay was run** (see NOTES: it needs host cargo running third-party build scripts, which this task forbids). Evidence: logs/v1.7.1/m4-*.log, runs/v1.7.1/*/{report.json,report.md,numbers.json}.

## v1.7.2 — honest F* options and let-rec names (PLAN-HONEST-OPTIONS.md)

Codex hit its usage limit before writing anything for v1.7.2; Claude Code took over at a clean tree (2026-11-03).

- [x] M1 Option whitelist — `--split_queries {always,on_failure,no}` added to the F* option whitelist (F* help text and source quoted in NOTES, no soundness concern found); a rejected option is named in the escape kind (`unsupported F* option: <text>`). Unit tests plus one end-to-end test (`assume`, `--admit_smt_queries true`, `--lax` still block inside a split_queries region). cargo test --frozen 81 passed, clippy --all-targets -D warnings and fmt clean. Logs (untracked, gitignored): logs/v1.7.2/m1-*.log.
- [x] M2 `let rec` names — `let rec f` yields `f` (was `rec`), column-zero `and g` continues the group; two unit tests with literal `Bertie.Der.fst` snippets. cargo test --frozen 83 passed, clippy -D warnings clean: logs/v1.7.2/m2-*.log.
- [x] M3 Regression on existing runs (report-only) — new tool (sha256 01311d9e…) vs the v1.7.1 binary on identical copies of both trees; control reproduces v1.7.1 reports exactly (0 changed leaves), new vs control 72 changed leaves per tree, all explained in NOTES: upstream proven-extracted 1,068 -> 1,078 (`padlen` credited), 3 hazard-region functions trusted -> unverified, 15 `rec` names fixed, 6 escape kinds now name the option. Receipts do not bind the tool binary; none edited. Rerun: `bash dev/v172/run-m3.sh`. Logs: logs/v1.7.2/m3-*.log, dev/v172/m3-diff-*.txt.
- [x] M4 bertie-der re-measure (report only) — `fixed` (f694480) with the v1.7.2 tool: proven-extracted 1,068 -> 1,557 of 5,973 SLoC (17.88% -> 26.07%), credited units 50 -> 80 (20 functional); control reproduces v1.7.1 exactly, 211 changed leaves all explained. Expectation holds for `der` (29 of 32 runtime units credited, 19 functional; 3 stay unmapped because hax appends `_`), with caveats in SUMMARY.md. Rerun: `bash dev/v172/run-m3.sh && bash dev/v172/run-m4.sh`. Evidence: `projects/bertie-der/evidence/m5-v1.7.2/`, logs/v1.7.2/m4-*.log.

V1.7.2-READY


## v1.8 — PLAN-FSTAR-RATIO.md

- [x] M1 Denominator — extracted denominator 824; 469 Bertie units identical; Verus ratio assertions and full suite pass. Evidence: logs/v1.8/m1-*.log.
- [x] M2 Annotations — independent scanner matches 350 security/all-first-party SLoC exactly; 101 changed sizes, no tier changes; runtime sizes identical to baseline.
- [x] M3 Patches, files, models — strict receipt filtering/config tests pass; independent Bertie patch count matches (105 excluded hunks, 0 eligible lines); models 18 SLoC, excluded from ratio.
- [x] M4 Replay and docs — final paired Bertie/scratch-server/Vest and six fixture replays pass; independent counts match; every changed size in dev/v18/compare.md; docs/README/version 1.8.0 and report schema 4 updated.

Independent acceptance remains Dudley’s.

Final local validation: cargo test 139 passed / 0 failed / 1 existing ignored performance test; cargo clippy --all-targets -- -D warnings, cargo fmt --check, release build/version, Python syntax and git diff --check passed. No fresh verifier execution or independent acceptance. Four milestone commits on main, local only.

V1.8-READY

## v1.8.1 — PLAN-FSTAR-RATIO-v1.8.1.md

- [x] M1 Classification — 22 independently matched units / 254 full-source SLoC; 16 credited → verified, six retain status, zero proof hazards. Evidence: dev/v181/m1.md and logs/v1.8.1/m1-*.
- [x] M2 Inline statements — exact independent match: 57 cfg inline lines, 13 annotation overlaps, 44 additional lines separated. Evidence: dev/v181/m2.md and logs/v1.8.1/m2-*.
- [x] M3 Paired replays, identity checks, docs and version: final source independent counts match; patches=[] figures identical; scratch-server/Vest/fixtures identical in both modes, schema 4 retained. Evidence: dev/v181/compare.md and logs/v1.8.1/m3-*.

Final local validation: cargo test 152 passed / 0 failed / 1 existing ignored performance test; clippy all targets -D warnings, fmt --check, release build/version 1.8.1, Python/shell syntax and diff checks pass. Bertie gate failures are unchanged (below 5-15 and existing file-scope hazard); no new proof-code hazard or other failure. No fresh verifier execution or independent acceptance. Three milestone commits on main, local only; no push, tag or release bundle.

Independent acceptance remains with Dudley.

V1.8.1-READY

## v1.8.1 acceptance fix

- [x] Test precedence guard, three both-mode regressions, plan clarification and independent scanner exclusion.
- [x] Replay/compare, documentation and required checks: 18 units / 197 standalone SLoC; all tests retain v1.8.0 category/status/size; controls identical in both modes. One local commit on main; no push/tag/release.

V1.8.1-FIX-READY

## v1.8.2

- [x] M1 — backend and inactive-feature trust (R1–R3); required local checks pass.
- [x] M2 — unique inherent impl mapping (R4); required local checks pass.
- [x] M3 — Bertie/control replays, comparison and docs.

2026-11-22: **HONEST-FINDING — stopped during M3.** Bertie gate returns below-range proof ratio (0.47) and unattributed file-scope hazard. See dev/NOTES.md and logs/v1.8.2/m3-gates.log. M3 uncommitted; readiness not recorded.

2026-11-22T22:34:57-05:00: HONEST-FINDING resolved by Dudley: both gate failures pre-exist in the v1.8.1 baseline (see NOTES). V1.8.2-READY

## v1.8.3

- [x] M1 — R1 unique uppercase v_ fallback and evidence regressions; test/clippy/fmt pass on installed Rust 1.97.1.
- [x] M2 — exact CI baseline; five Bertie statuses (+141 SLoC, 67.29% → 69.90%); 16 control pairs identical; 62 unmapped definitions inventoried; docs/version 1.8.3.

Independent acceptance remains Dudley’s.

Final local validation: 161 tests passed, zero failed, one existing ignored performance test; clippy all targets -D warnings, fmt --check, release build/version, Python syntax and diff checks pass on installed Rust 1.97.1. Default Cargo 1.100 hit an existing dep-info layout assumption; recorded in NOTES. Fresh F* fallback: all 18 modules pass, exit 0. CI baseline: all 510 entries (506 distinct IDs) and first-party totals match exactly. Both-mode paired scope audit passes; scratch-server, Vest and six fixtures preserve exact JSON/Markdown. No fresh Verus execution or independent acceptance. Two milestone commits on main, local only; no push/tag/release.

V1.8.3-READY

## formal-coverage v1.12.0

- M0: receipt format, full F* dependency closure and trust boundary recorded in dev/NOTES.md.
- M3 preparation: scratch Bertie inputs archived from origin/main 110802a under target/v1120/bertie; full fresh strict check started with FSTAR_JOBS=1 and the prescribed Docker toolchain. Consumer checkout remains read-only.
- Shared memory search/diary tools unavailable in this session.
- M1: implemented opt-in --fstar-reuse plus check-fstar-receipt. Existing source-bound extraction, strict command, cached-artifact, mapping/hazard and proof-cost checks retained. Markdown labels provenance; JSON remains stable. Unit tamper matrix covers module/interface, dependency/library bytes, all tool identities, options, missing entries, wrong module/log, malformed records; integration test proves exact report JSON equality and stale Rust rejection.
- M1 validation: cargo test --locked PASS (one pre-existing ignored performance test); cargo clippy --locked --all-targets -- -D warnings PASS; cargo fmt PASS. Initial compile issues in new test scaffolding/export placement fixed before these passing runs. Logs target/v1120/logs/m1-*.log. Full Bertie check still running.
- M2: standard-library-only context/closure builder, PR selector sharing the Rust verifier, main artifact preparation, and main-only publish-receipts action/append-only recorder implemented and documented in ci/README.md. Real selector tests and temporary bare Git remotes cover unchanged/missing/mismatched/malformed receipts, immutable append/no-op/conflict, coexistence with baselines, main-event/SHA guard and token plumbing. 85 kit tests PASS; actionlint including new composite PASS. No hosted action, real remote publication or network API tested/executed.
- M3 in progress: full fresh Docker run is strict/uncached at FSTAR_JOBS=1; 16/18 roots have passed, no failures/137 so far. Fresh real F* --dep full contexts include 117–148 source files per root. Der.fsti is in exactly Der and Tls13formats closures. The acceptance adapter and byte-comparison checks are in dev/v1120; all artifacts stay in target/v1120. Origin hardening additionally binds every reused receipt to its exact fetched main data-branch record; forged-log integration and malformed-module-field tests pass. Current Rust tests/clippy and all 85 kit tests/actionlint pass. Required equality/touch/tamper results still pending.
- M3 PASS: all 18 fresh strict roots exit 0 (1,689.2 s); unchanged inputs check zero roots (24.8 s verifier phase); Rust leaf canary changes only Der.fsti, selecting exactly Der + Tls13formats, both strict exit 0 (463.6 s); restored Rust re-extracts and checks zero roots (25.6 s). Debug reports separately 120.6/119.8/116.6 s for the incremental cases. No 137/retries. Source restored byte-for-byte.
- M3 equality PASS: full fresh / unchanged / reverted JSON are literally identical (4,557,458 bytes, SHA-256 924c77d9d316173406feacd553c5ccbbfaff017cbe7a3d5146e9962452c860e8). Default JSON and Markdown also exactly match immutable v1.11.0. Original compiled-files/[ship] scope, 4125/5092 security SLoC, ratio 0.142303 unchanged; existing chacha20/getrandom sizing fallbacks unchanged.
- M3 tamper PASS (expected nonzero): standard-library hash corruption rejected naming Der and FStar.Attributes.fsti dependency field. Origin-forgery and typed malformed-field tests also pass. Results/reproduction in dev/v1120; artifacts/logs target/v1120. Final version/check milestone remains pending. No hosted action or independent acceptance execution; all real-remote publication deferred to Dudley.

- M4 PASS: version 1.12.0 (unreleased changelog), root README integration link; no new runtime dependencies or dependency-lock changes beyond the package version. Final cargo test --locked: 200 passed, 0 failed, 1 existing ignored performance test not run. cargo clippy --locked --all-targets -- -D warnings, cargo fmt --check, cargo build --locked, 85 kit tests, actionlint (all composites including publish-receipts), version and git diff --check PASS. Logs target/v1120/logs/final-*.log.
- Design/trust: per-module main-only append-only receipts bind full transitive source closure and strict check; PR fresh extraction/context, exact hashes/tools/options/log and fetched-main origin must all agree. `.checked` is never evidence. New trust is main's protected publisher/artifact chain; execution/extraction claims remain caller-owned, not signed attestations.
- Local milestones: M0 0c046ee; M1 f1f2ffc; M2 61be93f; M3 450a947; M4 is the final version/checks commit containing this entry. All authored as Dudley with Assisted-by: Codex (GPT-6). No real-remote push, tag, release, gh/GitHub API, hook bypass or consumer edits. Temporary local Git fixtures exercise publisher writes only.
- Acceptance is deliberately on requested 110802a, not newer consumer/main changes made concurrently. Hosted workflow/publication, independent reviewer rerun and the pre-existing ignored performance test remain unverified. Shared memory tools unavailable; no palace diary filed. The existing untracked dev/CODEX_PROMPT-v1.12.0.md was left untouched.

FC-V1120-READY

Ratchet depth M1: committed and main record writers carry validated optional depth.
M2: check accepts a strict functional-line gain at equal share. Missing depth retains the share-only comparison.
M3: all 90 kit tests passed, including missing and malformed depth, both functional categories, independent regression checks, and a main record consumed by a PR. Direct comparison also rejects boolean depth counts that Python would equate to integers.
M4: updated kit rules, evidence reference and unreleased 1.12.0 changelog. Local verification: cargo test --locked (200 passed, one existing ignored), cargo clippy --locked --all-targets -- -D warnings, cargo fmt --check, 90 kit tests and git diff --check passed. No workflow changes. Independent acceptance pending.
Ratchet opt-in M1: the action passes an exact boolean string. Only policy failures and stale committed numbers become advisory.
M2: added not-enforced output and neutral off badge, including publication. Successful advisory runs use current measured numbers.
M3: documented the default, accepted input values and existing-project migration in the template, CI guide and changelog.
M4: tested enforced and advisory decisions, exception reporting, invalid inputs,
stale committed outputs, invalid floor and measurement errors, action outputs
and badge publication. Offline local verification passed: 200 Rust tests (one
existing ignored), clippy with warnings denied, fmt, 91 Python tests,
actionlint via ci/lint-actions.py and git diff --check. Hosted CI, live
publication and independent acceptance were not run.

2026-11-26 M1: Fetch, baseline, receipt and badge publication use the shared
GitHub auth environment. It resets extraHeader before setting the job header.

2026-11-26 M3: Documented persisted checkout credentials in Recorded floor
and the unreleased 1.12.0 changelog. The README template retains
`persist-credentials: false`. Offline local verification passed: cargo test
--locked, cargo clippy --locked --all-targets -- -D warnings, cargo fmt --check,
and python3 -m unittest discover -s ci/tests (92 tests). No action or workflow
YAML changed. actionlint passed on .github/workflows/ci.yml.

## formal-coverage v1.12.1 — the ratchet must not pass on uncommitted work

- 2026-11-26 (Claude Code takes over; Codex left no v1.12.1 changes, tree clean at bb08606).
- M1: `run.py` refuses a dirty tree before measuring. One check at the top of `run()`
  covers both ratchet paths (committed `floor_and_diff`, recorded `ratchet_recorded`), in
  both enforcement modes. Uncommitted = any `git status --porcelain -z --untracked-files=all`
  entry. Exit 1, one-line message naming the workspace, fix and base, then up to 10 paths.
  Existing fixtures adjusted: they now ignore their own outputs and commit their tracked edits.
- M2: inventoried every workspace write (NOTES table). Only the action's
  `logs/ci-kit/{build,coverage}.log` exist in the workspace before run.py; exempted by exact
  untracked path. No kit step touches tracked files; no opt-out flag needed. Offline replay
  of the action on a clean fixture-consumer clone (committed + recorded): clean proceeds,
  tracked edit and untracked .rs refuse; v1.12.0 false PASS reproduced and now refused.
  Consumer finding: bertie-tls checks out `hax-src/` into the workspace without ignoring it,
  so it must ignore that path before adopting 1.12.1 (reported, not exempted).
- M3: ci/tests/test_dirty_tree.py (14 tests): clean proceeds; tracked edit, staged-only edit,
  deletion, untracked file (also in a new directory, named individually) refuse; ignored
  files proceed; false PASS: the same uncommitted security edit gives `ratchet PASS` with the
  guard removed, refuses with it, and once committed fails on the ratchet rule itself;
  advisory mode refuses; recorded floor refuses; action-log exemption is exact (other files
  in logs/ci-kit and tracked files at those paths refuse); the path list is capped at 10;
  the exempt paths match action.yml. 106 kit tests pass.
- M4: ci/README.md gains "Commit before measuring" (why, what counts, the one exemption,
  no override). The local example now keeps report/log under ignored `target/` and commits
  before run.py. The action section and root README template ask that pre-coverage steps
  write to ignored paths or runner.temp. CHANGELOG `## 1.12.1 — unreleased`. The Cargo
  version stays 1.12.0 (not requested; a release pass bumps it).
- Final verification (offline): cargo test --locked 200 passed, 0 failed, 1 existing ignored;
  cargo clippy --locked --all-targets -- -D warnings PASS; cargo fmt --check PASS;
  `python3 -m unittest discover -s ci/tests` 106 tests OK; actionlint via ci/lint-actions.py
  (README workflow + all composites) PASS; git diff --check PASS. Logs target/v1121/logs.
  No push, tag, release, gh/GitHub API, network or consumer edits. Hosted CI and
  independent acceptance not run. Shared-memory diary not filed (tools unavailable here).
- Consumer action before adopting 1.12.1: bertie-tls must git-ignore `/hax-src/` (or check
  hax out outside the workspace); otherwise its coverage job refuses, listing hax-src files.

DIRTY-TREE-READY

## formal-coverage v1.12.2 — tests must not touch the real repo when run from a git hook

- 2026-11-26 (Claude Code takes over; Codex left no v1.12.2 changes, tree clean at 85880c2).
- Reproduced the bug offline against v1.12.1 test code: `GIT_DIR=<decoy>/.git cargo test
  --test fstar_evidence reused_checks` committed "main receipt fixture" by Test <test@local>
  onto the decoy, deleting its tracked file.
- M1: inventory of every test git spawn (Rust: one fixture closure plus the in-process
  reuse `git show`; Python: helpers in test_recorded/test_kit/test_record/test_receipts/
  test_gitauth, run.py subprocesses, in-process record/publish_receipts/fetch_data_branch/
  run). Table in NOTES.
- M2: shared helpers `tests/common/mod.rs` and `ci/tests/gitenv.py` remove git's
  `--local-env-vars` list, isolate config and fix the commit identity. All test git calls,
  run.py/receipts.py subprocesses and (via a process-wide clean on import / in the reuse
  test) in-process kit code go through them. cargo test fstar_evidence 27 pass; Python 106 OK;
  fmt and clippy clean.
- M3: tests/hook_env.rs and ci/tests/test_hook_env.py point GIT_DIR (alone, and with
  GIT_WORK_TREE+GIT_INDEX_FILE) at a decoy, run the shared git fixtures and assert every
  decoy file is byte-unchanged; a v1.12.1-style unscrubbed control proves the decoy is
  reachable. Both fail with the decoy mutated when the helpers stop scrubbing (v1.12.1
  behaviour), pass with them. dev/v1122/decoy_suite.sh: whole Rust (201 passed, 1 ignored)
  and Python (109 OK) suites under the hook env, decoy unchanged, for both env shapes.
- M4: production call sites judged in NOTES. Read-only sites (reuse.rs, run.py, receipts.py)
  and fetch_data_branch.py inherit GIT_DIR correctly. Real but gated risk: record.py,
  publish_receipts.py and publish.py run `git -C <tempdir> init/checkout/commit/push`, so
  with GIT_DIR exported in a repo without `origin` they switch that repo's HEAD to the data
  branch, commit and push (offline decoy probe); with `origin` they abort harmlessly.
  CI-only gates make this unreachable on hosted runners. Reported, not fixed.
- M5: CHANGELOG `## 1.12.2 — unreleased`: test-only fix, plus a known-issue entry for the
  M4 publisher risk (reported, not fixed). ci/README.md tells contributors to route test
  git through the helpers and points to the decoy script. Cargo version left at 1.12.1.
- Final verification (offline): cargo test --locked 201 passed, 0 failed, 1 existing ignored;
  cargo clippy --locked --all-targets -- -D warnings PASS; cargo fmt --check PASS;
  `python3 -m unittest discover -s ci/tests` 109 tests OK; git diff --check PASS.
  dev/v1122/decoy_suite.sh with `GIT_DIR=<decoy>/.git GIT_WORK_TREE=<decoy>` and with
  `GIT_DIR` only: same counts, decoy unchanged both times. Logs target/v1122.
  No push, tag, release, gh/GitHub API, network or consumer edits. `git push` and the
  pre-push hook were never run. Each milestone commit did run the pre-commit quality gate
  (cargo fmt --check, clippy; no tests, no git fixtures): committing was required and hooks
  must not be bypassed.
  Shared-memory diary not filed (tools unavailable here).

HOOK-ENV-READY
2026-11-26 hook-env part 2 M1: isolated all three publishers. Milestone commits blocked by installed pre-commit hook and the no-hook/no-bypass instructions.
2026-11-26 hook-env part 2 M2: three publisher decoy controls failed with the scrub disabled and passed with it enabled. Local transfer substituted for push.
2026-11-26 hook-env part 2 M3: replaced known issue with the fix and documented publisher isolation in ci/README.md.
2026-11-26 hook-env part 2: all requested local checks passed using file-only fixture transfers. HOOK-ENV-2-BLOCKED on milestone commits only; HEAD remains e5588a1.
2026-11-26 M1: Added schema-2 inventory evidence to the existing baseline. Schema-1 floors remain readable.
2026-11-26 M2: Ratchet checks every formerly proven unit, classifies scope exits and demotions, and requires diff evidence for size loss. Accepted drops still require depth progress.
2026-11-26 M3: Seven deletion tests pass, including the hax fixture with real CLI reports and a Git diff. Synthetic F* receipts exercise the −2 proven, −2 total, +12 functional pass and unchanged-depth failure. Compared v1.12.2 and current projections on the same whole-crate reports (proven/tested/unverified): classification 0/0/3, evidence 0/3/8, hax 0/0/3, inventory 0/0/11, doc_comments 0/0/3, ghost 0/0/41. All matched.
2026-11-26 M4: Added consumer rule 1 and schema rollout to ci/README.md and an unreleased changelog entry. The root README has no consumer AGENTS.md template. All eight deletion tests pass. Against v1.12.2, the real CLI regression also preserved proven/tested/unverified at 14/0/1 before and 12/0/1 after, with identical serialized baselines under reversed report unit order. Offline cargo test (201), clippy with warnings denied, fmt check and actionlint passed. Python discovery ran 121 tests: 110 passed, 11 publisher/record tests require local fixture pushes and errored when the no-push guard refused them. The decoy suite reported the same 11 errors and a byte-unchanged decoy. Full acceptance is blocked on those fixture pushes.

### 1.12.3 fix 2
- M1 removed the inline-proof growth veto after confirming that the allowance operates after measurement and still checks the surviving unit's identity, scope and proven status.
- M2 verified the floor span 337–350 intersects four removed old-side lines (345–346 and 348–349), covering the two-line runtime loss. The second hunk replaces two lines. New-side additions contribute zero. The existing zero-context interval calculation needs no change.
- M3 added the real encoder entries and all three encoder hunks. The test supplies one stable tested line so a proven loss changes the share and exercises the allowance. It checks functional gains of 12 and zero.
- M4 full Bertie replay still fails the existing identity guard on the added encoder test. Exact output is in NOTES. README and CHANGELOG do not describe the dropped guard.
- Verification passed locally: cargo test --locked, clippy --locked --all-targets with warnings denied, fmt --check, all 122 Python tests, actionlint, and the hook-environment decoy suite (decoy unchanged). Checked the new fixture for local home and temporary path prefixes.

### 1.12.3 fix 3
- Blocked the proposed category-only replacement filter after reproducing a release-callable function classified as test. The in-memory M1 change accepted it. Counterexample and full Bertie replay are in NOTES. No ratchet or regression-suite changes committed.
- Local verification on the unchanged gate passed: cargo test --locked, clippy --locked --all-targets -- -D warnings, fmt --check, all 122 Python tests, the decoy suite (decoy unchanged), and actionlint.

### 1.12.3 fix 4
- M1. Compared compiled-files CLI reports before and after on all six Cargo fixtures, the fix-3 identity attribute, Bertie origin/main and scratch-server. Consumer counts and all six ordinary fixtures matched. Only example::authorize changed in the counterexample (two unverified runtime lines). Structural detection regression passed.
- M2. The unmatched-replacement loop accepts only the three structural evidence values. Eleven deletion tests passed, including a real Bertie test addition, runtime rename, cfg-test move with and without depth gain, and unverified identity-attribute helper.
- M3. Flushed stdout before the failure verdict and repeated the verdict after the action log tail. A failing committed-floor fixture ran the actual shell handler with a buffered report longer than the tail and observed the reason on the final line.
- M1 follow-up (blocked). Codex had left uncommitted work that stops a
  possibly shadowed bare `#[test]` from counting as built-in. I completed it
  for fn and impl scopes; it passes all tests. It fails the impact check on
  scratch-server: tested 824 -> 917, total 1710 -> 1803, five record_tests
  units. Parked on branch v1123/shadowed-test-attribute for Andrew. Details
  in NOTES.
- M4. Full Bertie check (fix-2 inputs) returns []: proven 4065 -> 4063 of
  5032 -> 5030, functional 369 -> 381. CHANGELOG 1.12.3 covers the
  classification measurement change with its measured impact, the allowance
  and the failure output.

## formal-coverage v1.12.4 — follow `#[path]` modules, don't trust a possibly shadowed `#[test]`

- 2026-11-26: Claude Code took over after Codex's usage-limit stop. Codex had left no v1.12.4 work (tree clean at cb3d236).
- [x] M1 cherry-picked fae5a14 and reviewed it against the rules. Added: std/core/alloc globs don't shadow, `{self}` imports, `#[macro_use] extern crate` applies crate-wide, a shadowed bare test/bench attribute gets the warning, and item-macro `use` items count. tests/test_shadowing.rs added. cargo test --locked: 203 passed, 1 ignored. clippy and fmt clean.
- [x] M2 src/module_files.rs follows `#[path]` (and default) module declarations from every target root as rustc does. Attributes on the declarations apply to every unit of a `#[path]` file. Escaping, unreadable, duplicate, circular, cfg_attr and malformed paths are file-scope hazards. Fixture layout cross-checked with rustc dep-info (15/15 files). cargo test 206 passed, 1 ignored. clippy and fmt clean.
- [x] M3 impact, v1.12.3 vs candidate, compiled-files reports. Fixtures and fix-3 counterexample unchanged. bertie-tls 0/1578/3454/5032 unchanged; 25 test units change evidence only. scratch-server 0/824/886/1710 → 0/666/700/1366: the approved 48 units / 344 SLoC leave runtime, and the 5 `record_tests::stage15_*` units stay test. Resolution made workspace-wide after the first run flagged a `#[path]` into another member's measured sources (judgment call in NOTES). Per-unit record: dev/v1124/impact.md.
- [x] M4 tests/path_modules.rs (sibling, subdirectory, mod.rs, non-mod-rs and nested inline, `#[path]` directory, cfg(test) on the mod item, outside/target/missing/duplicate/circular/cfg_attr hazards, cross-member) plus the M1 shadowing tests. CHANGELOG 1.12.4 (unreleased) states both measurement changes with measured impact. docs/evidence.md updated.
- Final (offline): cargo test --locked 207 passed / 1 ignored. clippy -D warnings, fmt --check and git diff --check pass. Python 125 OK. decoy_suite.sh passes in both modes, decoy unchanged. ci/lint-actions.py passes. No push, tag, network or consumer edits.

TEST-SCOPE-READY

## formal-coverage v1.13.0 part 1 — line-total receipts and Nix propagation (M0–M3)

- 2026-11-26: Claude Code took over after Codex's usage-limit stop. Codex had left no v1.13.0 work (tree clean at 9993d8e, no commits past v1.12.4).
- [x] M0 cherry-picked nix/flake 0edc04f, 46fe48c, 11a639c (conflicts in .gitignore and README resolved; the Nix section moved before Limitations). Version now read from Cargo.toml (1.12.4). The check phase needed git on PATH (tests/common runs `git rev-parse`). `nix flake check` passes on aarch64-darwin (full test suite inside the build). x86_64-linux was **not** built: no Linux builder is configured (`builders = @/etc/nix/machines`, file absent); `nix flake check --all-systems --no-build` evaluates all four systems.
- [x] M1 `report --totals-json FILE --totals-source SOURCE` (src/totals.rs) and `--ship-features`. Bucket map as in the spec. Package id: name/version and `[features]` table from `cargo metadata --no-deps` for the single `[ship]` package, features expanded from that table (not from the resolve graph, see NOTES), target from the report, source from `--totals-source` (`git+URL[?q]#40-hex` or `checksum:64-hex`). Refusals reuse the dirty-tree guard's rule (tracked/staged/untracked changes, HEAD = claimed rev) and gate's TODO-reason rule, plus missing/multi/unconfirmed `[ship]` and unparseable files. tests/totals.rs: hax fixture end to end with an accepted F* receipt (proven > 0), buckets sum to total, receipt equals report summary, byte-identical across runs, no absolute paths, dirty/untracked/wrong rev/no ship/TODO/unconfirmed ship/malformed source refused, cargo source parsing, feature expansion. cargo test --locked 216 passed / 1 ignored; clippy -D warnings and fmt clean. Real check: bertie main (d726e9a) receipt 0/1578/0/3454 = 5032, identical over two runs.
- [x] M2 `report --dependency-totals RECEIPT...` (src/shipped_tree.rs). Measured the gap first (NOTES): bertie-tls 9b55643 with scratch-server's 11 features gives a receipt total of 4831; scratch-server records `dependencies[].sloc` 6588 for bertie-tls; the receipt's 16 shipped files sum to exactly 6588, so the 1757-line gap is scope only. Comparison chosen: outside = dep.sloc − receipt.total counted unverified, receipt.total > dep.sloc fails (oversized), and additionally the receipt carries `shipped_files_sloc`, which must equal dep.sloc, and the dependency must be compiled-files-sized with no configured sloc. Rules 1–5 enforced; Shipped tree section in JSON and Markdown; `dependencies[].receipt`. Tests (local file:// git link, isolated CARGO_HOME): buckets applied, outside lines, tree totals, the whole JSON report minus the two additions byte-identical with and without receipts, Markdown identical outside the section; failing receipts for wrong rev, wrong URL, wrong features, wrong target, other kit version, no matching dependency, buckets not adding up, oversized, different files, duplicate file, same package with other features, whole-crate consumer. Real check: scratch-server clone + the 9b55643 receipt passes every rule; first-party 0/666/0/700 (1366) unchanged, Shipped tree 0/1817/25/300839 of 302681, report byte-identical outside the additions. cargo test 218 passed / 1 ignored, clippy and fmt clean.
- [x] M3 `lib.<system>.coverageTotals { src, url, package, features, cargoHash, verify, reportArgs, ... }` (nix/coverage-totals.nix): fetchCargoVendor (importCargoLock cannot vendor bertie's duplicate libcrux-platform 0.0.4), pinned hax/F*/Z3 from the devShell's inputs, the package's own verify script with FSTAR_JOBS = build cores, then `report --totals-json`; never substituted. (a) bertie-tls main 380c23f, default features: receipt 4063/253/161/553 = 5030, equal status for status to coverage-data `baselines/380c23f….json`. Unchanged rebuild reused the cached receipt in 4 s; `nix build --rebuild` reproduced the output bit for bit. (b) a swapped-bytes postcondition in `u16_as_be_bytes` (patched applyPatches source in a /tmp harness, never a real checkout): fresh build, Tls13utils.fst fails, proven 3660 (−403), trusted 557, tested 256, unverified 557. **Not sandboxed:** this user is not a trusted Nix user, so `--option sandbox true` was ignored and the builds ran with the Mac's default `sandbox = false`. No network was shown instead by running the build phase under `sandbox-exec` denying outbound IP: same buckets. Details in NOTES.
- Final: cargo test --locked 218 passed / 1 ignored; clippy -D warnings, fmt --check, git diff --check clean; Python 125 OK; decoy_suite.sh passes in both modes, decoy unchanged; ci/lint-actions.py passes; `nix flake check` passes on aarch64-darwin (`--all-systems --no-build` evaluates all four); x86_64-linux not built (no Linux builder).

## formal-coverage v1.14.0 — count the Rust standard library (std-count)

- 2026-12-03: Claude Code took over after Codex's usage-limit stop. Codex had left no v1.14.0 work (tree clean at v1.13.3, 2803d7d).
- [x] M1 (superseded note) spike on Linux (container queued: the Docker VM has been busy with another agent's fc-verify F* containers since 23:51; the resource rule forbids starting ours meanwhile). Host evidence so far in NOTES: build-std dep-info works offline with rustup's rust-src (`library/vendor`), 11 s cold; aarch64-apple-darwin rustc 1.100.1 unwind: 20 crates, 401,387 SLoC; nixpkgs rustc 1.95.0 abort: 20 crates, 336,168 SLoC.
- [x] M2 (committed before M1's Linux numbers because the container is queued; M1 needs no code) src/standard_library.rs: build-std dep-info sizing of an empty probe crate (offline, RUSTC_BOOTSTRAP=1, rust-src vendored crates, shipped panic runtime only, no proc_macro), whole-crate fallback with warning and label, unknown size without rust-src (gate failure, Shipped tree `unknown_dependency_sizes`), linked-lines DWARF attribution with a non-Rust informational line, reasoned `[standard_library] count = false` (TODO reason fails the gate), toolchain identity in JSON, Shipped tree `standard_library` bucket in `total`, Shipped tree always present when std counted, one Markdown line in every report. tests/standard_library.rs: build-std path (abort and unwind), fallback, unknown-size gate block, opt-out, byte-identity of everything but `standard_library`/`shipped_tree` on vs off (JSON and Markdown), Shipped tree sum; unit tests for linked-lines attribution, package ids, panic runtime and the rust-src commit check. tests/totals.rs adjusted: a report without receipts now has a Shipped tree holding std. cargo test --locked --no-fail-fast: 230 passed, 1 ignored; clippy -D warnings and fmt clean; Python 141 OK.
- [x] M3 nix/rust-src.nix (library/, its 33 pinned crates.io sources and git-commit-hash from the rustc source nixpkgs builds) wired into the package: check phase (231 passed in release) and a wrapper default used only for the same rustc commit; `nix build` consumers count std with no setup (shown with nixpkgs rustc 1.95.0 → compiled-files, rustup 1.100.1 → its own rust-src). scratch-server, read-only clone under target/m3: its full `nix build .#coverage` fails on aarch64-darwin with either kit because bertie's darwin F* run fails Tls13formats.Rfc8446_spec (out of scope; CI's figure is from x86_64-linux). Same derivation with `withReceipt = false`: old kit 887 / 226,927 (0.39%); this branch 887 / 563,095 (0.16%), std 336,168 SLoC compiled-files in 20 crates; summary/units byte-identical. The CI-configuration projection (x86_64-linux) comes from M1's Linux measurement.
- [x] M4 README "Standard library" section (scope, separate bucket, size modes, rust-src lookup and commit check, fallback/unknown rules, toolchain identity, reasoned opt-out example) plus Shipped tree and Nix notes; CHANGELOG 1.14.0 (unreleased); version 1.14.0. cargo test --locked --no-fail-fast 230 passed / 1 ignored (release-only performance test; it passed in the Nix check with --include-ignored); clippy -D warnings, fmt --check, git diff --check, ci/lint-actions.py pass; Python 141 OK.
- [x] M1 Linux spike (container ran 03:01 after a 3-hour wait for the Docker VM): rustc 1.95.0 (scratch-server's toolchain commit) with the Nix rust-src, build-std dep-info, 9–10 s per check. x86_64-unknown-linux-gnu: 20 crates, 1,048 files, 385,789 SLoC (abort; scratch-server's release profile) / 385,872 (unwind); aarch64-unknown-linux-gnu: 990 files, 342,764 / 342,847. The kit itself on the Mac with `--target x86_64-unknown-linux-gnu` reproduces 385,789 / 1,048 exactly. rustup's own 1.95.0 rust-src lacks `library/vendor` (labelled whole-crate fallback there; 1.97+ ship it). Details in NOTES.

DONE (M1-M4). formal-coverage 1.14.0 counts the Rust standard library: one `origin: "rust-std"` entry per linked std crate, all unverified, sized from `cargo check -Zbuild-std` dep-info of an empty probe crate (whole-crate fallback with a warning, unknown size failing security gates without rust-src, DWARF rows in linked-lines mode), in a separate `standard_library` bucket that the Shipped tree total includes. Everything else in the report (summary, inputs, units, dependencies, ratchet inputs) is byte-identical with std on or off, proven by tests; opting out needs a reasoned `[standard_library] count = false`. The Nix package ships rust-src for its rustc, so `nix build` consumers count std with no setup. scratch-server: in its CI configuration (x86_64-linux, panic abort, rustc 1.95.0) std adds 385,789 unverified SLoC, so the total badge goes from 5,173 / 232,470 = 2.23% to 5,173 / 618,259 = 0.84% (projection from the measured std size; std changes nothing else). On this Mac, scratch-server's own coverage derivation without the bertie receipt (its darwin F* run fails Rfc8446_spec with either kit) went from 887 / 226,927 (0.39%) to 887 / 563,095 (0.16%), std 336,168 for aarch64-apple-darwin. No push, tags, releases or remote changes; scratch-shipped untouched.
