# Notes

2026-10-27: Read PLAN.md fully and scratch-server PROOFS.md, TLS-PROVIDER.md and verify.sh. Work is confined to this repository and exported archives in /tmp. Cargo cache and build output are local and ignored. Each milestone will be committed on main as requested.

2026-10-27: Inventory uses balanced Rust token trees with span locations, including Verus syntax that ordinary syn cannot parse. Call classification will deliberately overapproximate ambiguous methods, macros and unresolved calls. Unknown evidence remains trusted.

2026-10-27: M1 acceptance passed: exact four-function inventory including nested module and Verus contracts; nested comments/string comment markers checked. Cargo output: logs/m1-test.log.

2026-10-27: M2 acceptance passed (logs/m2-test.log). Lockfile closure intentionally overincludes third-party crates; configured workspace-local dependency sources supply measured SLoC, otherwise size is explicitly unknown. No inferred zero-size verification claim. Overrides apply after reachability, with not_security last and all matches listed.

2026-10-27: M3 acceptance passed (logs/m3-test.log). Read primary Verus summary emitter, Kani output guide/attributes, and nine published libcrux archives (README verification sections, manifests and selected API implementations). Exact release/target correspondence remains unconfirmed as in TLS-PROVIDER.md. Registry claims are partial primitive coverage, so whole dependency units remain trusted. Source-bound receipts are required and caller-supplied, not cryptographic execution attestations. Any first-party escape invalidates local proofs conservatively across the workspace. Kani promotes only the harness under its model/bounds, never callees.

2026-10-27: M4 acceptance passed: cargo test (12 tests) and clippy -D warnings; logs/m4-test.log and logs/m4-clippy.log. Both output formats retain the security/other split, measured SLoC statuses, party subtotals, escapes, overrides and unconfirmed upstream claims. Gates reject missing dependency sizes, threshold failures, baseline drops and new escapes. CLI threshold failure and success exit codes tested.

2026-10-27T16:06:16-04:00: PLAN.md and CODEX_PROMPT.md changed externally during M5. Re-read the full authoritative spec and adopted unverified/hazard/proven-bounded vocabulary. First-party hazards get independent SLoC and a top security alert. Unsafe-only Kani target coverage requires an explicit harness mapping, direct unambiguous call and numerical unwind bound; bounded coverage never contributes to unbounded proven. Third-party unsafe sites are measured separately and do not downgrade upstream status. Confirmed whole-crate registry support is tested with an explicitly synthetic entry; all real libcrux seed claims remain partial/unconfirmed.

2026-10-27T16:06:16-04:00: Dogfooding exposed and resolved Verus match-contract braces truncating function bodies. Added regressions for complete bodies, raw/character literals and empty/generic/macro unresolved calls. Missing/stale lock inventories and unknown dependency SLoC fail gates closed; configured dependency source manifests must match lockfile name/version. Source symlinks cannot silently hide Rust code. Conditional Verus files remain unverified because file summaries cannot establish which cfg definitions were checked.

2026-10-27T16:06:16-04:00: Exported all seven scratch-server branch commits to /tmp using git archive, omitting tracked symlinks such as the Nix result link. Downloaded registry sources with Cargo.lock SHA256 checks to measure Rust dependency SLoC and unsafe sites. Ran every available verify.sh locally in isolated exported workspaces: five runs passed, each 18 verified / 0 errors. main and nix-scratch have no verifier script. Report regeneration reuses only these same-session source-bound runs; no historical scratch-server logs were reused. Original scratch-server remains on idle-connections with a clean working tree. No containers or external services were changed.

2026-10-27T16:06:16-04:00: Local cargo test (20 tests), cargo clippy -- -D warnings and cargo build passed with output under logs/. Final seven-branch artifact acceptance is in progress. No actual Kani/F* run, scratch-server application tests, container checks or independent human acceptance were performed.

2026-10-27T16:08:45-04:00: Final M5 acceptance passed via python3 scripts/check_dogfood.py: seven branch artifacts, both classifications, independent weighted-total recomputation, exact source hashes from recorded git archives, five successful 18/0 verifier logs and no unknown dependency sizes/unsafe scans. Added aggregate third-party unsafe columns to the branch comparison. Final formatting and git diff whitespace checks passed. Externally supplied PLAN.md/CODEX_PROMPT.md revisions are recorded with the implementation without alteration.

## Final summary

M1–M5 implemented and locally accepted; five local milestone commits on main, no push. First-party security-proven share: 0% on main/nix-scratch, 40.54% verified-boundary, 35.71% browser-whitelist, 18.80% https, 18.99% https-headers, 17.37% idle-connections. Everything-else proven share remains 0% on all branches. The conservative combined dependency denominator is much larger; full split/status/unsafe-site numbers and run receipts are in docs/scratch-server.md and docs/scratch-server/. All seed upstream release/target claims remain unconfirmed; no whole-crate libcrux proof is inferred. Twenty tool tests, clippy, build, formatting and seven-branch artifact acceptance passed locally. No actual Kani/F* or application/container tests or independent human acceptance. No remaining build blocker.

2026-10-27T21:04:04-04:00: v1.1-a started after reading PLAN-PROOF-CODE.md and the required supporting documents, scratch-server PROOFS.md and verify.sh. Thirteen local stage branches exist. Proof category is based on the immediate spec/proof mode token preceding fn; runtime contracts and ghost blocks remain runtime. Evidence scope remains complete invoked-root files only; no module or multi-root union is inferred. Cross-schema acknowledgment will skip percentage comparison while retaining escape comparison, because denominators differ.

2026-10-27T21:08:07-04:00: Syntax/evidence/gate regression tests passed locally (cargo test, logs/v1.1-a-test.log). Schema 2 represents category separately from status; proof units use verified/unverified/hazard, with hazard units included in unverified counts and shown explicitly. Even a non-security proof hazard blocks gates. Baseline schema changes require acknowledgment and skip incomparable percentage comparisons while preserving current thresholds, completeness and escape comparison. M5's parser-only receipt scope is retained; multi-root verify.sh outputs are stored separately, followed by a complete parser-only invocation rather than a fabricated combined receipt. v1 comparison binary is built from formal-coverage commit 4685da4841e9f9bf2e74442d2e9d24e82317ead3 into ignored logs/v1-tool.

2026-10-27T21:09:08-04:00: Expanded regression acceptance passed: restricted visibility, impl/macro proof modes, runtime contracts/ghost blocks, string/comment controls, independent proof split, invoked-root scope despite hashing another module, all five proof-side hazard types with otherwise successful synthetic evidence, CLI escape-gate failure, and schema 1 baseline acknowledgment. Synthetic receipts test parser policy only, not fixture mathematical correctness.

2026-10-27T21:17:00-04:00: Full branch sweep has completed through pragma-header with fresh passing verifier scripts. Final artifact acceptance will recompute weighted runtime/proof totals and compare stage 12/13 security runtime units plus both first-party and combined headlines. Integration-test additions remain in everything else under the unchanged M5 overrides. No classifier adjustment has been made in response to measured differences.

2026-10-27T21:23:28-04:00: v1.1-a local artifact acceptance passed on all 13 branch tips. Eleven fresh verify.sh runs succeeded; six multi-root stages also received separate complete parser-root evidence runs. Stage 13 script summaries: 211/0 parser, 237/0 transport, 9/0 AEAD (overlapping obligations). The source-bound parser rerun passed 211/0. Both stage 12 and stage 13 runtime security headlines are 453/1363 = 33.23551% first-party, and 453/1626171 = 0.02785685% with conservative M5 dependencies. Security runtime units, numerator and denominator match without changing classification. Proof-code SLoC is 322 vs 4732 (+4410). Stage 13 adds 96 SLoC of integration-test functions in everything else; that is outside the security invariant.

2026-10-27T21:23:28-04:00: Evidence scope explains the difference from the spec problem example: the same M5 parser-only receipt gives v1 502/1685 (29.79%) at stage 12 and 502/6095 (8.24%) at stage 13. The quoted 715 numerator was scratch-server's later explicit union of three root reports; multi-run union is not implemented here. Stage 13 proof totals are {"hazard_units": 0, "sloc": 4732, "units": 200, "unverified": 169, "verified": 31}. Imported intent functions remain unverified under existing invoked-root-only attribution despite the complete root verifier runs; no fabricated module/union evidence was introduced.

2026-10-27T21:23:28-04:00: Local cargo test (23 tests), clippy with warnings denied, formatting, archive/receipt artifact checks and Python syntax checks passed. All writes stayed within formal-coverage and /tmp exports; scratch-server source, branch checkout and containers were untouched. No push, Kani/F* reruns, scratch-server application/container tests, target-accurate dependency closure, self-measurement or independent human acceptance. Committing locally with the configured repository identity.

2026-10-27T21:59:29-04:00: v1.1-b started after reading the authoritative union/module spec and all requested supporting records, plus scratch-server PROOFS.md and verify.sh. Implementation will retain full-inventory hash requirements (missing module hashes reject the receipt), exact complete-command allowlisting, global hazards, and per-receipt provenance. Scratch-server stays read-only; only archive exports under /tmp will run verifiers.

2026-10-27T22:04:06-04:00: v1.1-b synthetic attribution acceptance passed (30 Rust tests) and clippy with warnings denied passed. Rejected receipts remain isolated with reasons; Kani mappings/bounds are receipt-local, and bounded evidence cannot demote an existing unbounded Verus result. Pinned Verus --help confirms --verify-root, --verify-module, --verify-only-module, --verify-function and --no-verify; all restricted/unknown commands are rejected, not interpreted. Help output is in logs/v1.1-b-verus-help.log.

2026-10-27T22:04:06-04:00: Extended the existing inventory to retain source filenames with no function units. Those files now participate in full-inventory hash requirements and global escape scans; otherwise module-level assumptions could disappear. An unattributed escape in a functionless file stays explicit, gets a top warning and blocks gates. Fixture receipts are synthetic policy tests, not verifier executions. Conditional files and descendant modules remain conservatively uncredited; cfg enablement is not inferred.

2026-10-27T22:06:58-04:00: Review added rejection of a flag supplied as the alleged Verus input filename, even if a caller hashes a file with that name. Final Rust checks pass with 31 tests, clippy with warnings denied and cargo build (logs/v1.1-b-{test,clippy,build}.log). This does not change supported scratch-server commands or tune measured coverage.

2026-10-27T22:19:01-04:00: Full v1.1-b branch sweep passed: 13 branches exported via git archive, 11 verify.sh runs, and 23 independent root invocations with individual source-bound receipts. Stages 8–13 have three roots. Stage 13 fresh script and individual results are 211/0 parser, 237/0 transport, 9/0 AEAD (overlapping queries). Both stage 12 and 13 single-call runtime headlines are 644/1363 = 47.24872%; proof-code SLoC is 322 (39/39 units verified) vs 4732 (200/200 verified). No number or classification was tuned to force a match. Full artifact acceptance and final binary replay are pending.

2026-10-27T22:26:42-04:00: v1.1-b final artifact acceptance passed for all 13 branch tips (python3 scripts/check_dogfood.py, logs/v1.1-b-acceptance.log). Every branch was also replayed through the final binary with all of its same-session receipts in one call (logs/v1.1-b-refresh.py and logs/v1.1-b-refresh.log). The replay adds no proof claims or post-processing union; the tool independently checks each receipt again. Both stages 12 and 13 are 644/1363 first-party runtime security SLoC (47.24872%), or 644/1626171 with conservative lockfile dependencies (0.03960225%). Security runtime units match in identity, size, classification and status. Source hashes match the recorded git archives. Stage 13 runtime security identities, SLoC and proven membership also match scratch-server logs/stage13-coverage-union.json exactly (logs/v1.1-b-external-union-check.log). No discrepancy required a classifier adjustment.

2026-10-27T22:26:42-04:00: Stage 12 proof code is 322 SLoC, 39/39 verified; stage 13 is 4732 SLoC, 200/200 verified (100% of units and SLoC). intent.rs contributes 4410 SLoC in 161 inventoried spec/proof units, all credited from the complete parser run. No proof module remains uncredited in the measured stages. Transport's #[path] mod http remains excluded from its receipt with a warning; the independent parser root credits that file and its plain intent module. IO/TLS/entry-point/test modules outside those Verus scopes remain tested/unverified, and uncontracted runtime functions receive no inferred proof credit. Docs retain parser-only pinned v1 comparison columns and explicitly distinguish their evidence scope from v1.1-b's internal union.

2026-10-27T22:26:42-04:00: Final local checks passed: 31 Rust tests, clippy -D warnings, build, fmt --check, Python syntax, archive/receipt acceptance and diff whitespace. Scratch-server remains clean on spec-lemmas; only archive exports under /tmp ran verifiers. No containers, scratch-server source/checkout, host configuration or external messaging were changed; no push. No actual Kani/F* runs, application/container tests, target-accurate dependency work, self-measurement or independent human acceptance were performed. Committing locally using the configured Dudley identity.

2026-10-27: v1.1-c started; read authoritative PLAN-REALWORLD.md and every requested supporting document. Source inspection confirms blanket cfg rejection, workspace-global hazard invalidation and per-unit hazard duplication. Survey clones and scratch-server stay read-only; third-party code will only be passed to pinned Verus on /tmp copies, never build/test scripts.

2026-10-27T23:07:04-04:00: v1.1-c checkpoint: synthetic policy tests now cover receipt-local cfg/features, harmless and unknown cfg_attr, nested/macro/module ownership, trusted external_body/assume_specification, in/out-of-scope escapes, distinct sites and Kani proof code/input assumptions. Local cargo test and clippy -D warnings pass (logs/v1.1-c-{test,clippy}.log). Fresh pinned Vest run passed 2935/0 in 15.99 s; Anvil direct run exited 1 after 168.04 s with missing dependencies, including verus_temporal_logic, kube and k8s_openapi. This does not establish a Verus-main incompatibility; dependency builds are prohibited, so inventory only is the honest Anvil outcome.

2026-10-27T23:07:04-04:00: First release replay of all 13 retained source-bound scratch-server branch runs preserved every first-party unit/status/size and runtime/proof totals, including 644/1363 at stages 12/13 and zero first-party hazards. Retained verifier runs are from v1.1-b earlier on 2026-10-27, not new verifier executions this milestone. Reports are remeasured with release builds. Final replay follows the completed code.

2026-10-27T23:07:04-04:00: Survey discrepancy analysis: Vest's old 73 external_body entries reduce to 29 distinct sites (same archived sources); four assume_specification directives are now also inventoried as trust. All 18 Firecracker kani::assume sites constrain harness inputs: four are in cfg(kani) Arbitrary generators/stubs rather than directly in proof functions. These proof-only helpers are now recognized syntactically and covered by a regression, while kani::assume outside proof context remains a hazard. Per-run cfg-active site counts are separate from the complete inventory and are being remeasured; no classifier has been tuned to an expected percentage.

2026-10-27T23:11:33-04:00: Checkpoint correction: the last Kani string-negative fixture had a raw-string delimiter collision; the checkpoint's latest-test claim was premature (earlier tests had passed). Corrected the delimiter and reran cargo test/clippy successfully. Added cfg-active site-scope and nested-owner regressions. A follow-up review found a file-scope unsafe impl inside cfg-disabled tests still downgraded active siblings via conservative affected-unit fallback; corrected attribution to consult the run's active site list. The inventory and escape gate retain that site. This is a scope bug fix, not adjustment to a target result; final survey numbers are being regenerated.

2026-10-28T00:48:12-04:00: Resumed after Andrew's usage-window reset; re-read PROGRESS.md, NOTES.md, git history, CODEX_PROMPT.md and PLAN-REALWORLD.md. Final release replay confirms runtime/proof numbers and unit attribution unchanged across all 13 scratch branches. Dependency unsafe counts do change under the required distinct (file,line,kind) metric: futures-util 136→135, http 65→64, httparse 78→75, hashbrown 455→451, r-efi 5.3.0 15→14 / 6.0.0 332→331, prettyplease and verus_prettyplease 26→23 where present. Root cause is multiple unsafe tokens on one source line, e.g. httparse's unsafe fn with unsafe fn-pointer parameter on the same line in neon.rs:246, sse42.rs:126, avx2.rs:186. Asserted exact old/new dependency unsafe site-set equality, while recomputing per-crate distinct counts. Updated docs/scratch-server.md with a current correction table and retained old reports as historical. No classifier tuning or source change was made.

2026-10-28T00:49:53-04:00: v1.1-c final local acceptance passed. cargo test: 40 tests; clippy -D warnings; fmt --check; release build; scripts/check_survey.py; scripts/check_dogfood.py; Python syntax; git diff --check. Final release survey replays the fresh pinned verifier executions from this milestone, with exact archive/log-hash checks. Vest actual direct run had cfg=[] plus the three confirmed Verus driver names; 2935 verified / 0 errors in 15.99 s. Security runtime 2961/10555 = 28.05% proven, relying on 31 cfg-active trusted items (234 SLoC) and 5 unsafe escapes; all-library runtime 2961/11916 = 24.85% proven with the same reliance. Complete vest_lib inventory separately lists 33 trusted sites (246 SLoC) and 15 unsafe sites; whole workspace lists 39 trusted sites (520 SLoC) and 68 escapes. Final artifact site lists and receipt are under docs/survey/.

2026-10-28T00:49:53-04:00: Firecracker inventory has 412 distinct unsafe sites, preserving the exact original unsafe-site set; all 18 model-input kani::assume sites are excluded from escapes. Kani proof code is 69 functions / 906 SLoC; no Kani run or bounded proof is claimed. Anvil remains inventory-only: pinned Verus exited 1 due to missing compiled external dependencies, so compatibility with its Verus-main dependency is unconfirmed, not diagnosed as a version failure. All 13 scratch branches retain runtime/proof counts and classifications, with stages 12/13 644/1363, proof 322/4732 SLoC (39/39 and 200/200 verified), and zero first-party hazards. Only dependency unsafe occurrence-to-distinct-site counts changed, documented separately.

2026-10-28T00:49:53-04:00: Local acceptance only; independent acceptance remains outstanding. No Kani/F*, application/container tests, target-accurate dependency analysis or self-measurement. No push, branch creation, host configuration edits, third-party build/test/script execution, scratch-server/container modification, or external messaging. Writes remain inside formal-coverage and /tmp; no external diary write was performed under this turn's strict write boundary. Committing the final milestone with the configured repository identity.

2026-10-28 (v1.2): Conservative decisions: packages needed by both runtime and build contexts appear in both sets; build-only transitive normal dependencies stay build-time. Full package source SLoC still includes cfg/test code (no claim of linked-line precision). Metadata failure retains the prior name-based lockfile closure and completeness checks. No network or external diary writes under repository-only fence.

2026-10-28 (v1.2): Scratch-server cached registry files were copied read-only from scratch-server/.tools/cargo/registry into this repository’s local Cargo cache (missing files only). Full frozen host metadata for exported spec-lemmas succeeds, no network required. Proc-macro packages reached through normal edges are classified build-time; dual-use dependencies remain in both sets. Dev exclusion count includes their normal/build transitive packages, excluding packages already counted in runtime/build sets. Build unsafe sites are separate counts, not runtime escape sites. Codebase learning proposed: classification fixtures should declare intended external dependencies in Cargo.toml, rather than depending on stale lockfile entries.

2026-10-28 (v1.2 headline): To allow a first-party-only threshold, the CLI combined threshold now defaults to zero when omitted; supplied --min-security-proven values retain their combined meaning. Global completeness/unknown-size/hazard checks still run for either threshold. First-party headline is literally the first Markdown/CLI line, including its trust/escape statement; fallback warning stays immediately under the title near the top.

2026-10-28T11:26:05-04:00 (v1.2): Source-bound spec-lemmas replay revealed Cargo metadata can include disabled weak optional edges: spki→base64ct despite spki features=[alloc], and rustls-webpki→ring despite features=[alloc,std]. Checked manifest feature definitions and resolved features, omitting only optional edges whose activation can be ruled out; renamed optional and explicit-enablement regressions pass. Unknown declaration matches stay included. Proposed codebase learning: dep_kinds alone does not establish optional dependency activation, even with --filter-platform.

2026-10-28T11:30:02-04:00 (v1.2 final decisions/limitations): Literal acceptance C conflicts with separating proc macros: normal-only cargo tree includes 15 packages that the plan requires in the build-time set (all confirmed members of that set). Retained those explicit build-time exclusions. Metadata additionally unifies rand default features through dev dependencies, while normal-only cargo tree excludes chacha20@0.10.2 and getrandom@0.4.3. Retained these two enabled normal-edge packages rather than lowering the denominator; did not substitute a pruned cargo-tree closure for the prescribed metadata graph. The exact set check returns failure and both sets are retained. Proposed codebase learning: cargo metadata resolution is not a production-only feature resolution; future strict linkage measurement needs a corrected acceptance oracle and explicit feature/context semantics. No claim that all A–D pass.

2026-10-28T11:30:02-04:00 (v1.2 cache/fallback): Scratch-server read-only cache supplies the later branches. main/nix-scratch require uncached atomic-waker@1.1.2; frozen metadata refuses a download, so their full 53-package old lockfile closures remain with unknown sizes and failing gates. Did not access prior /tmp archives or global caches outside the allowed directories, fetch sources, or import historical size numbers as fresh evidence. Added an empty [workspace] only to the early branches' exported manifests to prevent inheritance from formal-coverage; original checkout and Rust source bytes are unchanged. Replayed retained source-bound receipts; no verifier/application scripts were executed. No external diary write because the repository-only fence forbids it.

2026-10-28 (v1.3 decisions): Read PLAN-PERF.md v1.3 and src/evidence.rs before changes. Acceptance replay uses existing <temporary-export> survey exports and target/v1.2-scratch exports read-only, with the report commands/options from survey.py and target_deps.py. Use retained Vest log/receipt and repository docs/survey/vest.toml (the retained survey config), avoiding sibling config reads. Do not run those driver scripts: they export/write trees or run verifiers. Baseline and candidate use exactly the same paths/options/environment; comparison excludes no bytes or fields. Existing Cargo metadata calls use --frozen or --no-deps --offline; CARGO_NET_OFFLINE=true also guards child processes. No network, external diary writes or memory queries under this fence. Repository started clean; no branches or pushes. Acceptance is local only until independently rerun.

2026-10-28 (v1.3 evidence indexes): Hash sets serve membership only and never determine output order. Escape owners are deduplicated per escape; vectors preserve original escape order and include legacy primary ownership even when absent from affected_units. Final credited-id membership preserves the old any-matching-unit behavior for duplicate ids. Existing evidence/cfg/union regressions pass. The synthetic acceptance fixture exceeds the requested scale: 5,000 runtime units plus 2,000 tests (7,000 total), rather than counting tests inside 5,000 total units. Initial post-index byte diff passed for all 16 workspaces; intermediate outputs will be retained separately before the final replay.

2026-10-28 (v1.3 profile selection): A late 1-second Vest sample after indexing showed receipt inventory/source-line traversal (693/711 samples in inventory), but that phase-local sample is not a wall-time percentage. Collected a full-process sample from launch (`logs/v1.3/profile-full-indexes.txt`, 20,534 main-thread samples): analyze_target's reachability edge checks/inserts account for 5,911 + 4,771 + 3,337 = 14,019 samples (68.27%). Selected the simpler fix: stop computing edges when the reachable set already contains every unit. This preserves the fixed point and all later overrides. Did not optimize line extraction based on the misleading short sample; its whole-run share is below the threshold at this point. Intermediate index-only outputs and executable retained in logs/v1.3/after-indexes and formal-coverage-indexes.

2026-10-28 (v1.3 second profile): With full-set reachability short-circuited, Vest takes 7.407 s. Full-process sample (`logs/v1.3/profile-full-reachability.txt`, 5,661 main-thread samples) has two disjoint source.lines().skip(...).take(...) collection subtrees with 1,435 and 1,518 samples, already 52.16% combined, exceeding 20% without counting smaller instances. Index source.lines() once per file and pass the borrowed line slice through recursive inventory walking. Keep the original per-unit line range, CRLF handling, join separator and SLoC calculation. Both initial analysis and receipt validation inventory use this path. Other hot spots remain untouched pending final timing; stop if all three survey reports are below 5 s as the plan directs.

2026-10-28 (v1.3 final): All 16 final report invocations match baseline JSON and Markdown byte-for-byte (32 files, no exclusions). Vest 31.552→2.865 s; Anvil 2.131→0.582 s; Firecracker 30.378→0.622 s. Stop under the plan's all-three-below-5-seconds rule, even if a residual function could exceed 20%. Required synthetic full-report regression passed in release at 0.336 s for 5,000 runtime functions plus 2,000 tests. Final frozen tests, clippy -D warnings, formatting and Python syntax pass; local acceptance only. No independent acceptance or fresh verifier execution claimed. No external diary write under repository-only/no-network fences. Suggested codebase learning: saturated conservative reachability needs no edge expansion; sample whole executions before assigning a hot spot a wall-time share.

2026-10-28T20:35:58.149853-04:00 (v1.4 start): Read authoritative v1.4 plan, survey.md, survey.py, README receipt section, evidence.md and receipt validator. Re-probed Docker linux/aarch64, 12 CPUs, 8319238144 bytes; exact three clone commits and project toolchain/CI files. Clones read-only; all third-party execution restricted to containers with same-path read-only archive plus one project output mount. No host installs, branches, pushes or external messages. Existing receipt grammar intentionally rejects cargo-verus and parallel/CI Kani commands: retain rejection evidence, never rewrite a command as a different successful run. Diary writes outside repository are excluded by the task fence.

2026-10-28T20:37:42.740809-04:00 (v1.4): M1 first image build failed: Kani 0.67.0 ARM64 release requires GLIBC_2.39, absent in pinned Bookworm base. No verifier executed. Retained image-build.log; use pinned Rust 1.98.0 Trixie base for compatible libc. This is run setup, not a coverage-tool bug.

2026-10-28T20:39:26.569358-04:00 (v1.4): vest/fetch: exit 0, 13.74 s; image sha256:620dbcd124499c59e2406d3741574b5c5838cf9eb9656f0c3a03948f79b02959; log runs/v1.4/vest/fetch.log.

2026-10-28T20:39:26.694436-04:00 (v1.4): firecracker/fetch: exit 0, 15.36 s; image sha256:620dbcd124499c59e2406d3741574b5c5838cf9eb9656f0c3a03948f79b02959; log runs/v1.4/firecracker/fetch.log.

2026-10-28T20:40:07.822023-04:00 (v1.4): firecracker/versions: exit 0, 0.69 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/versions.log.

2026-10-28T20:40:42.067152-04:00 (v1.4): Anvil has no archived root lock. Resolve a generated lock in a container-only writable copy with exact Verus and verus-tla revisions selected before Anvil date; normalize only git source query strings back to the original manifests tracking those URLs. Copy only the generated lock into the host export, never alter archived bytes. Require cargo fetch --locked on the unchanged export to validate this lock; retain both lockfiles and hashes. No proof/dependency credit from a failed resolution.

2026-10-28T20:41:04.439988-04:00 (v1.4): firecracker/kani: exit 1, 51.55 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani.log.

2026-10-28T20:41:06.165611-04:00 (v1.4): anvil/resolve-lock: exit 101, 23.95 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/anvil/resolve-lock.log.

2026-10-28T20:41:57.116076-04:00 (v1.4): M1 CI workspace compilation failed before harness verification: cpu-template-helper/build.rs writes src/utils/mock_kernel/kernel.bin and hits EROFS. Preserve readonly source fence. Narrow to per-harness VMM package; no code patches or generated-file insertion.

2026-10-28T20:41:58.251639-04:00 (v1.4): Anvil first resolution failed: explicit rev on direct vstd created a distinct Cargo source from verus-tla unpinned transitive vstd, causing duplicate links=prettyplease-verus02. No lock/verification credit. Retry using unmodified manifests and container-local git URL redirects to bare repositories whose main/HEAD are pinned; git-fetch-with-cli forces the redirects. Exact dependency identities remain the original URLs and selected commits.

2026-10-28T20:42:02.815792-04:00 (v1.4): anvil/resolve-lock-pinned: exit 0, 4.47 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/anvil/resolve-lock-pinned.log.

2026-10-28T20:42:15.947446-04:00 (v1.4): firecracker/kani-ethernet: exit 1, 18.55 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-ethernet.log.

2026-10-28T20:42:29.643278-04:00 (v1.4): First narrowed Kani filter mistakenly used module verification instead of archived kani_proofs. It compiled VMM successfully but matched no harness; no proof result. Correct the setup filter from inventoried unit ID; retain the failed-filter log.

2026-10-28T20:42:30.803252-04:00 (v1.4): Pinned redirect resolution retained a pre-existing cached Verus main (6048d5d9); inspection of generated lock caught it before verification. Force cargo update -p vstd --precise selected SHA and assert all Verus git packages use the date pin before installing generated lock.

2026-10-28T20:42:35.073937-04:00 (v1.4): anvil/pin-lock: exit 0, 4.19 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/anvil/pin-lock.log.

2026-10-28T20:42:42.347637-04:00 (v1.4): firecracker/kani-ethernet-corrected: exit 0, 12.47 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-ethernet-corrected.log.

2026-10-28T20:43:55.090836-04:00 (v1.4): Installed generated Anvil Cargo.lock (no archived lock existed), exact SHA256 1fe68c8ac987aff474a0d663c5c2543efd04c8a03474a1ca6c05f06cae59b3ba. Asserted all Verus git packages resolve to 781a460f; original Cargo.toml and every archived file remain byte-identical. Rust 1.98.1 is required by built Verus; set RUSTUP_TOOLCHAIN in the container instead of changing archived rust-toolchain.toml (1.98.0).

2026-10-28T20:43:55.540950-04:00 (v1.4): anvil/versions: exit 0, 0.37 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/versions.log.

2026-10-28T20:43:56.998205-04:00 (v1.4): firecracker/kani-harness-00: exit 0, 13.42 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-00.log.

2026-10-28T20:44:07.889088-04:00 (v1.4): anvil/fetch: exit 0, 12.26 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/fetch.log.

2026-10-28T20:44:22.195840-04:00 (v1.4): firecracker/kani-harness-02: exit 0, 25.00 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-02.log.

2026-10-28T20:45:49.659998-04:00 (v1.4): firecracker/kani-harness-03: exit 1, 87.19 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-03.log.

2026-10-28T20:46:48.857932-04:00 (v1.4): anvil/verus: exit 101, 152.38 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus.log.

2026-10-28T20:47:40.236108-04:00 (v1.4): Anvil full run: pinned Verus built successfully (vstd 2060/0); Anvil dependencies built and verus-tla verified 139/0. Project verifier was SIGKILLed without an Anvil summary while Kani was using ~6 GiB. Resource-constrained result, confounded by overlapping VM workloads; do not claim Anvil-alone OOM or attribute library counts to Anvil. Required module fallback will run after Kani finishes. No nearby Verus commit retries: pinned toolchain built; resource pressure is not a toolchain incompatibility.

2026-10-28T20:48:35.516667-04:00 (v1.4): firecracker/kani-harness-04: exit 0, 165.59 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-04.log.

2026-10-28T20:51:10.356580-04:00 (v1.4): firecracker/kani-harness-05: exit 0, 154.62 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-05.log.

2026-10-28T20:54:59.900975-04:00 (v1.4): firecracker/kani-harness-06: exit 0, 229.33 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-06.log.

2026-10-28T20:56:44.579121-04:00 (v1.4): firecracker/kani-harness-07: exit 0, 104.46 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-07.log.

2026-10-28T20:58:16.332504-04:00 (v1.4): firecracker/kani-harness-08: exit 0, 91.55 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-08.log.

2026-10-28T20:58:44.413288-04:00 (v1.4): firecracker/kani-harness-09: exit 0, 27.87 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-09.log.

2026-10-28T20:59:17.435772-04:00 (v1.4): firecracker/kani-harness-10: exit 0, 32.82 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-10.log.

2026-10-28T21:01:08.664242-04:00 (v1.4): firecracker/kani-harness-11: exit 0, 111.00 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-11.log.

2026-10-28T21:01:50.543107-04:00 (v1.4): firecracker/kani-harness-12: exit 0, 41.67 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-12.log.

2026-10-28T21:02:11.929851-04:00 (v1.4): firecracker/kani-harness-13: exit 0, 21.13 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-13.log.

2026-10-28T21:02:34.161839-04:00 (v1.4): firecracker/kani-harness-14: exit 0, 22.02 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-14.log.

2026-10-28T21:02:55.150108-04:00 (v1.4): firecracker/kani-harness-15: exit 0, 20.77 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-15.log.

2026-10-28T21:03:17.825723-04:00 (v1.4): firecracker/kani-harness-16: exit 0, 22.46 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-16.log.

2026-10-28T21:03:41.345700-04:00 (v1.4): firecracker/kani-harness-17: exit 0, 23.31 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-17.log.

2026-10-28T21:03:51.255526-04:00 (v1.4): Grounding discrepancy: archived Anvil .github/workflows/ci.yml has a full-verification job running cargo verus verify --lib -- --rlimit 100, not the plan's stated separate per-controller CI jobs. build.md explicitly documents --verify-only-module. Follow the authoritative plan's per-module resource fallback regardless; do not infer changed CI topology or run e2e jobs.

2026-10-28T21:04:48.371382-04:00 (v1.4): firecracker/kani-harness-18: exit 0, 66.81 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-18.log.

2026-10-28T21:07:44.339550-04:00 (v1.4): firecracker/kani-harness-19: exit 0, 175.75 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-19.log.

2026-10-28T21:09:35.843503-04:00 (v1.4): Conservative acceptance resolution: actual successful Kani pilot is rejected by the existing deliberately closed command grammar (requires exactly cargo kani --harness ID --output-format=regular --unwind N). CI/-Z commands and source-only unwind attributes are not that command. Likewise Cargo Verus/module invocations are deliberately unsupported, not a newly demonstrated parsing/path bug. Preserve exact actual commands and rejection reasons. Do not fabricate explicit bounds or covered-unit mappings, delete flags, or broaden policy. M1 passing-target proven-bounded acceptance remains unmet; raw successes are still real results. No coverage-tool bug-fix commit is justified.

2026-10-28T21:10:24.379792-04:00 (v1.4): firecracker/kani-harness-20: exit 0, 159.83 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-20.log.

2026-10-28T21:10:43.400840-04:00 (v1.4): firecracker/kani-harness-21: exit 0, 18.80 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-21.log.

2026-10-28T21:11:09.789042-04:00 (v1.4): firecracker/kani-harness-22: exit 1, 26.19 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-22.log.

2026-10-28T21:11:16.482896-04:00 (v1.4): firecracker/kani-harness-23: exit 0, 6.49 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-23.log.

2026-10-28T21:11:24.015840-04:00 (v1.4): firecracker/kani-harness-24: exit 0, 7.32 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-24.log.

2026-10-28T21:11:31.493267-04:00 (v1.4): firecracker/kani-harness-25: exit 0, 7.28 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-25.log.

2026-10-28T21:11:40.158723-04:00 (v1.4): firecracker/kani-harness-26: exit 0, 8.46 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-26.log.

2026-10-28T21:11:47.922120-04:00 (v1.4): firecracker/kani-harness-27: exit 0, 7.55 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-27.log.

2026-10-28T21:11:55.411939-04:00 (v1.4): firecracker/kani-harness-28: exit 0, 7.29 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-28.log.

2026-10-28T21:12:02.803456-04:00 (v1.4): firecracker/kani-harness-29: exit 0, 7.18 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-29.log.

2026-10-28T21:12:10.650252-04:00 (v1.4): firecracker/kani-harness-30: exit 0, 7.63 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-30.log.

2026-10-28T21:12:18.853523-04:00 (v1.4): firecracker/kani-harness-31: exit 0, 7.99 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-31.log.

2026-10-28T21:12:27.102161-04:00 (v1.4): firecracker/kani-harness-32: exit 0, 8.03 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-32.log.

2026-10-28T21:12:33.768279-04:00 (v1.4): firecracker/kani-harness-33: exit 0, 6.45 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-33.log.

2026-10-28T21:12:54.220174-04:00 (v1.4): firecracker/kani-harness-34: exit 0, 20.24 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-34.log.

2026-10-28T21:13:00.957350-04:00 (v1.4): firecracker/kani-harness-35: exit 0, 6.53 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-35.log.

2026-10-28T21:13:27.219300-04:00 (v1.4): firecracker/kani-harness-36: exit 0, 26.06 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-36.log.

2026-10-28T21:14:01.177905-04:00 (v1.4): firecracker/kani-harness-37: exit 0, 33.74 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-37.log.

2026-10-28T21:14:34.519706-04:00 (v1.4): firecracker/kani-harness-38: exit 0, 33.13 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-38.log.

2026-10-28T21:14:41.407968-04:00 (v1.4): firecracker/kani-harness-39: exit 0, 6.60 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/kani-harness-39.log.

2026-10-28T21:15:28.183515-04:00 (v1.4): M1 batch complete. Corrected the new, not-yet-committed run adapter's raw accounting for two successful substring filters (verify_from_bytes and verify_src_mac each also verifies its longer-named sibling). All checked names retained; unique source harnesses counted once. Regression script test_accounting.py passes and rejects missing target, mismatched totals, mixed failure and nonzero exits. This is orchestration accounting, not a formal-coverage validator change. Actual totals: {'pass': 37, 'not-compiled-on-aarch64': 1, 'fail': 2}. Both real failed harnesses have CBMC OOM diagnostics. All original logs/receipts preserved.

2026-10-28T21:15:28.792708-04:00 (v1.4): firecracker/versions-nightly: exit 0, 0.32 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/versions-nightly.log.

2026-10-28T21:15:59.349480-04:00 (v1.4): M1 local accounting/report checks passed: 37 unique passes, 2 CBMC OOMs, 1 x86-only not compiled; all 42 receipts passed to report and rejected with reasons, no bounded/unbounded credit. Manifest complete with actual nightly Rust version and package closure. Commit M1 now; later milestones retain all coverage policy unchanged.

2026-10-28T21:16:07.493532-04:00 (v1.4): anvil/verus-crds: exit 1, 0.22 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-crds.log.

2026-10-28T21:16:07.780636-04:00 (v1.4): anvil/verus-external_shim_layer: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-external_shim_layer.log.

2026-10-28T21:16:08.060214-04:00 (v1.4): anvil/verus-kubernetes_api_objects: exit 1, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-kubernetes_api_objects.log.

2026-10-28T21:16:08.350143-04:00 (v1.4): anvil/verus-kubernetes_cluster: exit 1, 0.20 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-kubernetes_cluster.log.

2026-10-28T21:16:08.611007-04:00 (v1.4): anvil/verus-reconciler: exit 1, 0.17 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-reconciler.log.

2026-10-28T21:16:08.878160-04:00 (v1.4): anvil/verus-shim_layer: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-shim_layer.log.

2026-10-28T21:16:09.151878-04:00 (v1.4): anvil/verus-state_machine: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-state_machine.log.

2026-10-28T21:16:09.447342-04:00 (v1.4): anvil/verus-tla_demo: exit 1, 0.20 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-tla_demo.log.

2026-10-28T21:16:09.744260-04:00 (v1.4): anvil/verus-unit_tests: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-unit_tests.log.

2026-10-28T21:16:10.024364-04:00 (v1.4): anvil/verus-vstd_ext: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-vstd_ext.log.

2026-10-28T21:16:10.312812-04:00 (v1.4): anvil/verus-vdeployment_controller: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-vdeployment_controller.log.

2026-10-28T21:16:10.605218-04:00 (v1.4): anvil/verus-vreplicaset_controller: exit 1, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-vreplicaset_controller.log.

2026-10-28T21:16:10.880353-04:00 (v1.4): anvil/verus-vstatefulset_controller: exit 1, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-vstatefulset_controller.log.

2026-10-28T21:16:11.164787-04:00 (v1.4): anvil/verus-rabbitmq_controller: exit 1, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-rabbitmq_controller.log.

2026-10-28T21:16:11.448721-04:00 (v1.4): anvil/verus-composition: exit 1, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-composition.log.

2026-10-28T21:16:33.062837-04:00 (v1.4): anvil/focus-help: exit 0, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/focus-help.log.

2026-10-28T21:16:37.735723-04:00 (v1.4): anvil/focus-source: exit 0, 0.18 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/focus-source.log.

2026-10-28T21:17:16.746615-04:00 (v1.4): M2 documented per-module verify invocations all fail before source verification: pinned cargo-verus says "Partial verification must use cargo verus focus". Retain all 15 failures and null counts. Re-probed cargo verus focus --help inside the pinned container: "Verify only crate contents, without dependencies"; args after -- forwarded to Verus and focus defaults forwarding to roots. Conservative setup correction: same pinned binary, same --lib, --rlimit 100 and --verify-only-module scopes, using documented focus verb. No tool/validator/threshold/escape changes, no version override or nearby commit. Original attempts remain in previous_attempts and every receipt is reported. Apportion remaining six-hour budget across pending modules (maximum 30 minutes each) so every requested scope is attempted.

2026-10-28T21:18:23.094326-04:00 (v1.4): anvil/verus-focus-crds: exit 101, 66.20 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-crds.log.

2026-10-28T21:19:16.322103-04:00 (v1.4): anvil/verus-focus-external_shim_layer: exit 101, 53.10 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-external_shim_layer.log.

2026-10-28T21:19:48.552723-04:00 (v1.4): anvil/verus-focus-kubernetes_api_objects: exit 0, 32.09 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-kubernetes_api_objects.log.

2026-10-28T21:19:50.002118-04:00 (v1.4): anvil/verus-focus-kubernetes_cluster: exit 0, 1.32 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-kubernetes_cluster.log.

2026-10-28T21:19:51.446238-04:00 (v1.4): anvil/verus-focus-reconciler: exit 0, 1.32 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-reconciler.log.

2026-10-28T21:19:52.864979-04:00 (v1.4): anvil/verus-focus-shim_layer: exit 0, 1.30 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-shim_layer.log.

2026-10-28T21:19:54.283101-04:00 (v1.4): anvil/verus-focus-state_machine: exit 0, 1.29 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-state_machine.log.

2026-10-28T21:19:55.706721-04:00 (v1.4): anvil/verus-focus-tla_demo: exit 0, 1.30 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-tla_demo.log.

2026-10-28T21:19:57.092462-04:00 (v1.4): anvil/verus-focus-unit_tests: exit 0, 1.26 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-unit_tests.log.

2026-10-28T21:19:58.522618-04:00 (v1.4): anvil/verus-focus-vstd_ext: exit 0, 1.31 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-vstd_ext.log.

2026-10-28T21:19:59.936530-04:00 (v1.4): anvil/verus-focus-vdeployment_controller: exit 0, 1.31 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-vdeployment_controller.log.

2026-10-28T21:20:01.361550-04:00 (v1.4): anvil/verus-focus-vreplicaset_controller: exit 0, 1.30 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-vreplicaset_controller.log.

2026-10-28T21:20:02.769196-04:00 (v1.4): anvil/verus-focus-vstatefulset_controller: exit 0, 1.29 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-vstatefulset_controller.log.

2026-10-28T21:20:04.216090-04:00 (v1.4): anvil/verus-focus-rabbitmq_controller: exit 0, 1.33 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-rabbitmq_controller.log.

2026-10-28T21:20:05.636594-04:00 (v1.4): anvil/verus-focus-composition: exit 0, 1.29 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-focus-composition.log.

2026-10-28T21:20:50.112160-04:00 (v1.4): anvil/selector-help: exit 0, 0.20 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/selector-help.log.

2026-10-28T21:21:02.156726-04:00 (v1.4): anvil/selector-semantics: exit 0, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/selector-semantics.log.

2026-10-28T21:21:11.061569-04:00 (v1.4): anvil/selector-recursion: exit 0, 0.19 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/selector-recursion.log.

2026-10-28T21:23:07.207477-04:00 (v1.4): M2 focus retry exposed Cargo cache reuse: after one fresh kubernetes_api_objects root-only run (0 verified/0 errors), later selectors replayed that root's note and emitted no fresh project summary. Recorded unconfirmed/errors, never borrowed counts. Re-probed pinned config.rs and user_filter.rs inside Docker: --verify-only-module excludes descendants, --verify-module matches module prefix and descendants. Setup correction for intended controller/framework subtree coverage: cargo clean -p verifiable-controllers in /out target before every focus run, then same --rlimit 100 with --verify-module. Preserve both original attempts per root. Parsed 221 selectable module paths from the pinned verifier's diagnostic; four Rust-only/cfg-excluded roots (crds, external_shim_layer, shim_layer, unit_tests) have no selectable Verus module and are explicitly skipped with prior errors retained. No source, verifier, validator, bounds, or host-resource changes. This removes stale setup output, not proof failures.

2026-10-28T21:23:08.927712-04:00 (v1.4): anvil/verus-subtree-kubernetes_api_objects: exit 0, 1.58 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-kubernetes_api_objects.log.

2026-10-28T21:23:10.558550-04:00 (v1.4): anvil/verus-subtree-kubernetes_cluster: exit 0, 1.52 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-kubernetes_cluster.log.

2026-10-28T21:23:12.188587-04:00 (v1.4): anvil/verus-subtree-reconciler: exit 0, 1.50 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-reconciler.log.

2026-10-28T21:23:13.806056-04:00 (v1.4): anvil/verus-subtree-state_machine: exit 0, 1.49 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-state_machine.log.

2026-10-28T21:23:15.427144-04:00 (v1.4): anvil/verus-subtree-tla_demo: exit 0, 1.50 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-tla_demo.log.

2026-10-28T21:23:17.049026-04:00 (v1.4): anvil/verus-subtree-vstd_ext: exit 0, 1.51 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-vstd_ext.log.

2026-10-28T21:23:18.673459-04:00 (v1.4): anvil/verus-subtree-vdeployment_controller: exit 0, 1.51 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-vdeployment_controller.log.

2026-10-28T21:23:20.296456-04:00 (v1.4): anvil/verus-subtree-vreplicaset_controller: exit 0, 1.50 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-vreplicaset_controller.log.

2026-10-28T21:23:21.917710-04:00 (v1.4): anvil/verus-subtree-vstatefulset_controller: exit 0, 1.51 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-vstatefulset_controller.log.

2026-10-28T21:23:23.543565-04:00 (v1.4): anvil/verus-subtree-rabbitmq_controller: exit 0, 1.50 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-rabbitmq_controller.log.

2026-10-28T21:23:25.154556-04:00 (v1.4): anvil/verus-subtree-composition: exit 0, 1.49 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-subtree-composition.log.

2026-10-28T23:50:58.009845-04:00 (v1.4): Resume per Andrew/Dudley review: previous subtree cleans targeted /out/target/debug while focus uses /out/target/verus-partial; stale exits are setup failures, never verification evidence. Correct clean target before every focus command. Preserve all previous attempts; require fresh Checking verifiable-controllers, own selected module notes, and actual project summary for verified outcome. M1 commit stays intact. Andrew explicitly authorizes new M2b closed Kani feature grammar after M2, superseding only the earlier no-expansion fence. No other fences change.

2026-10-28T23:51:21.270942-04:00 (v1.4): anvil/verus-fresh-kubernetes_api_objects: exit 0, 23.08 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-kubernetes_api_objects.log.

2026-10-28T23:53:04.101064-04:00 (v1.4): firecracker/m2b-help: exit 0, 0.23 s; image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0; log runs/v1.4/firecracker/m2b-help.log.

2026-10-28T23:53:39.139404-04:00 (v1.4): anvil/verus-fresh-kubernetes_cluster: exit 0, 137.75 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-kubernetes_cluster.log.

2026-10-28T23:54:01.665347-04:00 (v1.4): anvil/verus-fresh-reconciler: exit 0, 22.40 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-reconciler.log.

2026-10-28T23:54:24.304339-04:00 (v1.4): anvil/verus-fresh-state_machine: exit 0, 22.52 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-state_machine.log.

2026-10-28T23:54:46.683926-04:00 (v1.4): anvil/verus-fresh-tla_demo: exit 0, 22.24 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-tla_demo.log.

2026-10-28T23:55:09.292871-04:00 (v1.4): anvil/verus-fresh-vstd_ext: exit 0, 22.48 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-vstd_ext.log.

2026-10-28T23:56:27.983456-04:00 (v1.4): anvil/verus-fresh-vdeployment_controller: exit 0, 78.57 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-vdeployment_controller.log.

2026-10-28T23:58:32.712153-04:00 (v1.4): anvil/verus-fresh-vreplicaset_controller: exit 0, 124.60 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-vreplicaset_controller.log.

2026-10-29T00:00:17.450813-04:00 (v1.4): anvil/verus-fresh-vstatefulset_controller: exit 0, 104.61 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-vstatefulset_controller.log.

2026-10-29T00:01:59.282503-04:00 (v1.4): anvil/verus-fresh-rabbitmq_controller: exit 0, 101.70 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-rabbitmq_controller.log.

2026-10-29T00:02:22.926139-04:00 (v1.4): anvil/verus-fresh-composition: exit 0, 23.52 s; image sha256:4a2a61e3b1e54ccf6227adba84935fef774ac3bb7e7302b4ab2555b7c86cdae2; log runs/v1.4/anvil/verus-fresh-composition.log.

2026-10-29T00:03:28.125099-04:00 (v1.4): M2 acceptance locally checked: 11 fresh own-scope project summaries total raw verifier count 935 verified (formal-coverage credits 0 of 53 receipts: cargo verus focus is outside the Verus receipt grammar by design, so measured proven is 0.00%)/0 errors; four roots absent from pinned selectable-module inventory skipped. All 53 retained run receipts passed to report and rejected with reasons under unchanged Verus policy. Historical survey regression and fresh-scope regression pass. M1 history left intact; proceeding to authorized M2b.

2026-10-29T00:08:36.658372-04:00 (v1.4): M2b implementation: closed feature allowlist, positive CLI bounds/source unwind/default checked model, source-derived stubs/contracts/vtable scopes and unique pretty-name resolution. Original tests pass unchanged; new feature/negative tests pass. M1 files retained byte-for-byte; normalized caller receipts and reports go in m2b/. No Kani rerun: two substring filters need unallowlisted --exact, so remain rejected; expected-panic source/log also remains rejected. Scope-omission receipt claims fail deny_unknown_fields. Expected eligible credit is 34/37 raw passes, not an invented 37/37; runtime targets need independent explicit mappings and are not inferred.

2026-10-29T00:25:10.409805-04:00 (v1.4): M2b acceptance re-verified after external wrapper interruption: build, 11 test suites (0 failed), clippy clean; cargo fmt --check and git diff --check exit 0. Replay artifacts reconcile 34 credited/37 raw passes, scopes for all 40 source harnesses (null with reasons for uncredited), runtime targets 0/unbounded credit 0. Original M1 manifest/harnesses/summary byte-identical to 1bb0948. Two ambiguous logs and expected-panic remain rejected; no verifier rerun or extra flag exception. Commit authorized M2b now.

2026-10-29T00:25:25.915885-04:00 (v1.4): vest/m3-fetch: exit 0, 0.60 s; image sha256:620dbcd124499c59e2406d3741574b5c5838cf9eb9656f0c3a03948f79b02959; log runs/v1.4/vest/m3-fetch.log.

2026-10-29T00:25:33.741672-04:00 (v1.4): anvil/m3-fetch: exit 0, 0.71 s; image sha256:620dbcd124499c59e2406d3741574b5c5838cf9eb9656f0c3a03948f79b02959; log runs/v1.4/anvil/m3-fetch.log.

2026-10-29T00:25:43.890968-04:00 (v1.4): firecracker/m3-fetch: exit 0, 0.39 s; image sha256:620dbcd124499c59e2406d3741574b5c5838cf9eb9656f0c3a03948f79b02959; log runs/v1.4/firecracker/m3-fetch.log.

2026-10-29T00:26:43.468987-04:00 (v1.4): M3 complete locally: three fresh cargo +1.98.0 fetch --locked container steps exit 0, no builds. Prior manifests restored unchanged; m3-manifest.json retains each actual command/log hash/lock hash. Offline inventories: Vest 121 runtime packages / 1035488 SLoC; Anvil 209 / 2974275; Firecracker 78 / 1718910. All build/runtime source sizes known. Before/after table in docs/survey/v1.4-dependencies.json; Vest proof numerator/denominator unchanged. No host third-party execution, source edits or verifier reruns.

2026-10-29T00:30:47.385701-04:00 (v1.4): M4 acceptance complete locally: extended survey checker verifies archive bytes, pinned manifests and permitted mounts, all log/receipt hashes, fresh matching Anvil scope summaries, Kani raw-versus-credited outcomes with source-derived stub/contract/vtable scopes, dependency rows and historical Vest/scratch invariants. cargo test --frozen, clippy --frozen -- -D warnings, fmt --check, git diff --check all exit 0 (runs/v1.4/final-*.log; checks.json). Docs retain the 34/37 limitation and zero runtime mapping credit, not a bare bounded count. Independent acceptance not run. Existing untracked DUDLEY-STATUS.md was not authored, edited or staged. No push, host installs, Docker setting changes, external messages or survey-clone edits.

2026-10-29T13:02:45.562875-04:00 (v1.4.1 M1): Baseline 260bb02 includes the release plan/prompt beyond a07ac51. Baseline cargo test --frozen passed. Vest current release replay took 8.19 s with identical summary. Tool headlines show Vest 39 trusted/520 SLoC/5110 escapes; Anvil 401/2732/21636; Firecracker 0/0/27142. Receipt scope and 412 first-party unsafe sites are separate. Scratch headline uses its retained whole inventory. No rule or percentage changed. Historical container helper lacks network isolation; release verifier will explicitly use --network none.

2026-10-29T13:05:05.458605-04:00 (v1.4.1 M2): 51 tests pass, 1 ignored. Three offline report JSON replays compared recursively against pre-change artifacts; differences only replace the combined rejection message. Markdown metadata parenthetical now appears only on fallback. Decisions, summaries and percentages identical. M3 initial attempt stopped after docker stats revealed concurrently started release-negative verifier containers owned by another agent; do not treat resource-contended attempt as the required idle rerun.

2026-10-29T13:13:45.372090-04:00 (v1.4.1 M3): Pinned image sha256:07252577f6970a9acd106f521ea8f1ad0534d7220826e5e3bd96363ecf84cad0, --network none, original flags/source/bounds, exact read-only source + project-only output mounts. First attempt stopped when another agent started verifiers. Second started without competing verifier and passed in 200.84 s; later Nix builds overlapped, so idle-VM timing criterion is not claimed. Receipt accepted unchanged grammar: 35/38 bounded harnesses, 38 pass/1 OOM/1 architecture skip, runtime targets 0, all unbounded percentages preserved. Original M1/M2b artifacts retained. Earlier iovec OOM is environmental: identical source/model now passes. Corrected scratch prose to quote the current v1.2 headline (2472 inventory escapes), distinct from old vendor-closure reports.

2026-10-29T13:20:02.587086-04:00 (v1.4.1 M4): All 13 scratch archives match the supplied pin list; git archive only, never the concurrent working tree. Replayed historical vendor closure to preserve every published status SLoC total, and kept the separate v1.2 runtime-closure table. New reports use relative artifact paths. Anvil metadata exports require empty [workspace] isolation inside this repository, leaving the original archive and Rust sources intact; exact runtime/dependency totals preserved. Anvil headers crate has known source size but unconfirmed unsafe count; checker preserves that distinction. Bundle includes raw logs/source archives/offline source caches; tracked full reports removed, tracked tree about 3.4 MB. All three missing-bundle invocations give one clear fetch/extract line. Raw verifier whitespace retained; .gitattributes excludes *.log whitespace checks. Survey and dogfood audits passed; performance replay and fresh clone acceptance pending.

2026-10-29T13:22:42.379225-04:00 (v1.4.1 M4): Completed all three local checkers. Sixteen full replays preserve unit identity/category/security/status/SLoC, summary totals, credited IDs and receipt decisions/reasons. Bundle 409470978 bytes, 56030 relative paths, SHA-256 sidecar in ../release; no upload. All newly generated reports/case paths have no local-user path prefixes. Fresh-clone reproduction will use the final M5 tree and final bundle after public path redaction.

2026-10-29T13:26:17.368603-04:00 (v1.4.1 M5): Moved build records to dev/ and fixed Markdown file links. Public README shortened; MIT license and Cargo metadata added. Known private paths/names redacted from tracked records. Receipt executable paths normalized to verus without changing flags, source hashes or raw logs; original receipt/manifest metadata retained in the ignored evidence bundle for audit. Refreshed affected presentation hashes and source provenance (Cargo license metadata only). Public scanner exits 0 and its key-marker/case-insensitive smoke checks pass. cargo test --frozen: 51 passed/1 ignored; clippy -D warnings and fmt --check pass; cargo package list includes LICENSE; git diff --check passes. Survey and dogfood checks pass after redaction. Final bundle/fresh clone acceptance pending.

2026-10-29T13:32:39.729251-04:00 (v1.4.1 final M3 acceptance): After other-agent builds finished, repeated iovec with the identical pinned image/flags and --network none on the idle VM. Passed in 96.58 s; no competing builds/verifiers observed at start, during, or after. Start snapshot retained in release-idle-start.txt. Earlier shared-VM pass retained separately. Existing grammar accepts final receipt; canonical replay preserves every unit status/SLoC and summary, still 35/38 harnesses, runtime targets 0. This final idle run satisfies the earlier outstanding timing condition.

2026-10-29T13:37:41.670282-04:00 (v1.4.1 final local acceptance): SHA-256 verified final bundle 409756240 bytes. Fresh local clone under .tmp, staged final candidate applied (no author target/ or sibling clones), bundle extracted, cargo build --release --frozen passed in 8.09 s. All three checkers pass, including 16 full replays with identical coverage/unit statuses/receipt decisions and all three one-line missing-bundle failures before extraction. Logs copied to logs/release-pass/fresh-clone-*.log. Separate current v1.2 spec-lemmas replay verified every Rust source byte against pinned archive, matched the retained full summary and 2472-escape headline. Final public scan, package LICENSE inclusion, Python compilation, Cargo tests (51/1 ignored), clippy, fmt and diff checks pass; tracked tree about 3.5 MB. Exact raw logs retained; no grammar/threshold/rule changes or published proven percentage movements. Final source changes since clone verification are these acceptance notes only. Independent external acceptance remains for the reviewer; no push, branch creation, identity change, history rewrite, host installs or private-source working-tree reads.

2026-10-29T14:54:00-04:00 (v1.4.2): Baseline and bundle snapshotted before changes. Probe (logs/release-v1.4.2/probe.json) found 296332 plain user-prefix occurrences in 72 files, including 11 source tar archives; no escaped/encoded variants. Those archives contain original scratch documentation with private paths and LAN addresses. Explicit prohibition on changing source archives/hashes takes precedence conservatively: keep bytes and report scan failures, without adding an archive exclusion. Cargo package previously still 0.1.0; bump directly to requested 1.4.2 and refresh only its source-provenance hashes. One combined commit is appropriate because tool-source provenance couples the version metadata to evidence hashes.

2026-10-29T15:01:50-04:00 (v1.4.2 local acceptance): Frozen tests 51 pass/1 ignored, clippy --all-targets -D warnings, fmt and diff checks passed. Fresh git clone under TMPDIR with staged candidate built --release --frozen; survey and dogfood audits plus all 16 full report replays passed, preserving unit statuses, totals and receipt decisions/reasons. All three pre-extraction checker failures are one-line v1.4.2 fetch messages. Independent byte comparison of 305 retained JSON/report/summary outputs yields empty logs/release-v1.4.2/report-summary.diff, allowing only normalized paths and mapped hashes. Compared 55,518 source-archive/third-party/cache files (1,543,868,226 bytes): all byte-identical. Original v1.4.1 archive checksum unchanged. Tree public scan passes. Bundle scan fails with exactly 645 lines: 428 in immutable source archives, 99 in third-party Git sources outside the permitted registry exclusion, 13 CI runner paths, 105 GitHub user API URLs matched by the case-insensitive user-directory denylist. No unrelated redaction or extra exclusion applied. Candidate bundle and sidecar in ../release are explicitly not public-safe; satisfying zero hits requires changing the preservation/exclusion requirements. No Docker, Kani/Verus reruns, sibling-source changes, network publication, branch creation, tag or push. Final changes after clone acceptance are normalizer audit/probe reporting and documentation only; measurement source and checker code are identical to the tested candidate.

2026-10-29T15:12:05-04:00 (v1.4.2 round 2): Explicit authorization supersedes the round-1 archive blocker. Thirteen scratch archives inspected from the retained bundle baseline; eleven need allowed non-Rust redactions, two remain unchanged. Raw tar record copying preserves format, git PAX commit metadata, member order/mode/mtime; only changed content size/checksum headers are refreshed. Rule IDs use denylist ordering and never store original terms. All substitution matches are case-sensitive with whole-word boundaries for private terms. Protected members abort before any archive writes. Metadata hash propagation and the cumulative v1.4.1-to-current mapping include rebuilt archives. Fresh acceptance pending.

2026-10-29T15:34:48-04:00 (v1.4.2 round 3, Claude Code): Codex stopped on a usage limit while writing the final integrity log; Claude Code takes over from its staged, uncommitted round-2 work and treats it as unverified. Reran redact-archives.py from the retained v1.4.1 baseline (all 16 baseline archives match the SHA-verified v1.4.1 index): the 421-replacement audit log, member proof and all 13 archives reproduce byte-for-byte; only the hash-map rows for edited docs moved. Decision on the remaining 33 bundle-scan hits (all reviewed as false positives): 28 in the unchanged Firecracker export (the prompt counted 27; the logged rule breakdown gives 21 example addresses, 5 substring matches, 1 documentation URL and 1 upstream public key, so the exclusion covers all 28) and 5 public PGP signature headers in pinned Anvil metadata. Added exactly two bundle-mode allowances: exclusion of the Firecracker export and masks for the exact PGP signature and public key block armor headers. The armor masks require the closing dashes and keep them, so a following marker still counts. New scripts/check-upstream-archive.py proves the exclusion first (pin/PAX commit, v1.4.1 SHA-256, absent from rebuild mapping, no private strings in raw bytes; rule IDs only). Local negative injections of each private-string class fail it. Regression cases show private-key armor headers still fail, the two public headers are masked, the exclusion is exact-path, and tree mode keeps every marker. Hash-map rows for dev/ files reflect the tree when the bundle is built; later bookkeeping-only notes edits are not re-mapped.

2026-10-29T15:40:45-04:00 (v1.4.2 round 3 acceptance, Claude Code): Bundle rebuilt (409633420 bytes, 56075 paths, SHA-256 520be9fbb31375be82660f82ae463f1c0369801f75e864e8b83410285a079d65); sidecar verifies. Provenance check on the extracted bundle passed before the scan relied on the exclusion. The bundle scan prints six allowances and reports 0 lines. With the two round-3 allowances removed, the same bundle gives exactly the 33 round-2 lines (28 Firecracker, 5 PGP signatures), so the new allowances hide nothing else. Tree scan 0. Final integrity: all 13 scratch archives rebuilt twice from the v1.4.1 baseline, both byte-identical to the final archives. 11 were rebuilt with 159 changed non-Rust members; all 138 .rs/Cargo.* members are unchanged. Tar member order, modes, mtimes, owners and PAX commit headers are preserved, all 16 indexed archive hashes verify, the three survey archives equal v1.4.1, and the v1.4.1 bundle checksum is unchanged. Fresh clone under TMPDIR with the staged candidate: three one-line v1.4.2 fetch failures before extraction, frozen release build, survey/dogfood/perf checkers pass, 16 full replays identical. The 305-output report/summary comparison against v1.4.1 produced an empty unified diff. cargo test --frozen 51/1 ignored, clippy --all-targets -D warnings, fmt --check, git diff --check and scripts/test_public_evidence.py all pass. Only dev/ notes changed after the bundle and clone checks. Local acceptance only; no push, tag, Docker, Kani or Verus.

2026-10-29T15:53:53-04:00 (v1.5 baseline, Claude Code): Before any code change, built the v1.4.2 tool at 9664c9f (`cargo build --release --frozen`, binary sha256 200bf00bdd2c6b36be8eab55eaf21ff6f11b6719cb3ec4ecc68270ff08ea297d, kept under ignored .tmp/v142/) and replayed five cases with scripts/v15_replay.py into ignored logs/v1.5/baseline/v142/: the bundled spec-lemmas case (lockfile closure with dependency_sources), Vest, Anvil and Firecracker (bundle archives, pinned cargo homes, aarch64-unknown-linux-gnu), and a fresh read-only `git archive` export of spec-lemmas 2fa5eb78a6f9 under target/v1.5-scratch with the v1.4.2 example config and host target (the v1.2 runtime closure: 38 runtime deps, 336,654 third-party SLoC, 644/1,363 first-party). The four bundle cases are byte-identical to the v1.4.2 bundle reports and match the index report hashes (logs/v1.5/baseline/sanity.log). The v1.4.2 example config is kept as fixtures/v1.5/v1.4.2-scratch-server.toml so acceptance F can rerun after the example changes.

2026-10-29T16:08:42-04:00 (v1.5 section 1, size modes): Decisions. (1) `--size-mode whole-crate` is the complete v1.4.2 behaviour, kept for comparison: the plan requires its output to stay byte-identical, so it also keeps the v1.4.2 first-party categories (no structural test detection, section 2). That is the larger-denominator choice. (2) compiled-files is the default for the CLI and for `analyze`/`analyze_target`; `analyze_with` takes explicit Options. (3) New crates come only from the local cargo cache, copied into the project .cargo-home with their index entries: object 0.37.3, gimli 0.32.3, rustc-demangle 0.1.28, fallible-iterator 0.3.0 and stable_deref_trait 1.2.1. addr2line is unnecessary because gimli reads the line program directly. object needs its `unaligned` feature: without it 0.37.3 rejects every current macOS executable ("Invalid Mach-O number of sections" on the zero-section __PAGEZERO/__LINKEDIT segments). (4) compiled-files subtracts only proof-code functions inside compiled files. Inline `#[cfg(test)]`/cfg-disabled items in a compiled file still count, which is conservative. (5) linked-lines fails closed: an unreadable binary, or one with no line rows for first-party sources, sends every dependency to whole-crate. A dependency with no line rows counts 0 only when a symbol table exists and no defined symbol starts in its library crate. A root-manifest profile override that disables debug info falls back. A dSYM is read only when its UUID matches. (6) Dependencies sized from `dependency_sources` (lockfile closure) have no package id, so they fall back in both new modes. (7) Report schema is 3. Two existing assertions follow mandated format changes: tests/reports.rs now expects schema 3, and finds the size-mode line on Markdown line 1 with the first-party headline on line 3. Neither weakens a bound. (8) The tool-source identity check in scripts/evidence_support.py compares src/ against the v1.4.2 bundle index, so check_dogfood/check_survey/check_perf report a tool mismatch until a v1.5 bundle exists; building one is out of scope.

2026-10-29T16:08:42-04:00 (v1.5 section 1 preview): spec-lemmas host export, compiled-files: libc 11,645 (whole-crate 118,894), vstd 13,940 (49,663), typenum 13,460 (35,003), third-party security 140,348. Two dependencies fall back: chacha20 0.10.2 and getrandom 0.4.3 are in the `cargo metadata` runtime closure, but `cargo check` (exit 0) never builds them for the host. That most likely comes from metadata's feature unification. Keeping their whole-crate size is the fail-closed choice; they are listed as fallbacks.

2026-10-29T16:13:43-04:00 (v1.5 section 2, structural test detection): A first-party function is test code when it carries a test attribute: a path ending in `test` (`#[test]`, `#[tokio::test]`, ...), or `bench`, `test_case`, `rstest`, `wasm_bindgen_test`, `quickcheck` or `proptest`. It is also test code under any `#[cfg(...)]` that can only hold with `test` (`test`, `all(.., test, ..)`, `any` of only such terms; `not(test)`, `any(test, feature)` and `cfg_attr` do not count), at any depth. That includes inner `#![cfg(test)]` and out-of-line `#[cfg(test)] mod name;` declarations, which are followed to `name.rs`/`name/...` by module path (`#[path]` targets are not followed, so they stay runtime). Ambiguity resolved here: spec-lemmas' integration tests in `tests/*.rs` carry `#[test]` but their helpers do not, and the plan's rule as written would leave those helpers in the runtime security set once the glob is gone. Cargo compiles integration-test and bench targets with `--test`, which sets `cfg(test)` for the whole crate. Files under a package's `tests/` or `benches/`, or the source path of a test/bench target, are therefore test code by the plan's own cfg(test) rule. Examples are not compiled with cfg(test) and stay runtime (the larger security set). Test units stay in the reachability graph, so first-party reachability is unchanged (out of scope to change). The category applies in compiled-files and linked-lines modes; whole-crate keeps v1.4.2 categories so F stays byte-identical. summary.test_code is omitted when empty. One existing assertion changed: tests/evidence.rs required runtime + proof SLoC to equal all unit SLoC. The fixture's `#[test] fn example()` is now test code, so the invariant adds test SLoC and pins it at exactly 1 unit / 2 SLoC.

2026-10-29T16:13:43-04:00 (v1.5 acceptance D, spec-lemmas): Host export, compiled-files, v1.4.2 config with `*::tests::*` removed (logs/v1.5/s2/D.log). First-party security 644/1,301 against 644/1,363: a drop of exactly 62 SLoC, the two `policy_tests` functions (19 + 43), and no other runtime security unit moved. Proven 644 unchanged. 55 units / 1,657 SLoC are test code. F after section 2: 5/5 identical (logs/v1.5/s2/run.log).

2026-10-29T16:19:01-04:00 (v1.5 section 3, explicit inputs): Schema detection is by shape, because the plan defines no `schema` key and `deny_unknown_fields` must stay. A file with flat `security = [...]` or any `not_security` is schema 2; anything else is schema 3 (an entry-points-only file means the same under both). Schema 3 requires a non-empty `reason` on every `[[security.include]]`, `[[security.exclude]]` and `[dependencies.*]` entry. A pattern matching no function, a dependency key matching no runtime dependency (build-only packages included), an ambiguous bare name and a dependency entry that sets neither `security` nor `sloc` are all errors. Schema 2 keeps v1.4.2 matching, so unmatched globs stay legal there, and adds one warning per entry (`override has no reason: ...`). A TODO reason (the word, case-insensitive) is a `gate` failure; `report` still runs. `migrate-config` writes schema 3 with `reason = "TODO"` and keeps `dependency_sources`. Comments are not carried over (the toml crate drops them), which is stated in the migrated header. Each unit an input moves keeps `default_security` in JSON, and dependency inputs keep `default_security`/`default_sloc`. A configured `sloc` marks the dependency `size_mode: configured` with the reason. It stays in `size_fallbacks` if the measurement was missing, because the evidence is still missing. Runtime SLoC moved is attributed to the last input that matched each unit, i.e. the one that decided it. F after section 3: 5/5 identical. The F comparison strips the new warnings by their exact prefix (logs/v1.5/s3/run.log).

2026-10-29T16:19:01-04:00 (v1.5 acceptance E, spec-lemmas migration): `migrate-config` on the v1.4.2 scratch-server config, run against the spec-lemmas host export (whole-crate). All 360 units have identical security/category/status, the five overrides match identically, and the summary is identical to the schema-2 run. The schema-2 run carries 5 no-reason warnings, the schema-3 run none (logs/v1.5/s3/E-migrate-spec-lemmas.log). Inputs moved out of security: port 6, healthcheck 41, `*::tests::*` 1,595 SLoC in whole-crate mode; both includes moved 0, because main already reaches them.

2026-10-29T16:24:44-04:00 (v1.5 section 4, reporting): Each SECURITY-RELEVANT headline line (first-party, third-party, combined) is printed twice, labelled `(with inputs)` and `(default rules only)`. EVERYTHING ELSE lines are printed once, since the plan asks for the security figures. The default-rules figures come from the same analysis with every explicit input undone: units take `default_security`, dependencies their default security and measured size. This avoids a second inventory pass, and the tests show it equals a run with the inputs deleted. JSON adds `summary_default_rules`. The new `## Inputs` section sits before the build-time dependencies, near the top rather than after the units table, and states both first-party figures and their shift. `gate --max-override-shift <pct>` compares first-party security *proven* percentages in percentage points; it is off unless given. `gate` still gates on the with-inputs figure. F after section 4: 5/5 identical. The comparison removes the `(default rules only)` lines, the `(with inputs)` label and the Inputs section (logs/v1.5/s4/F.log).

2026-10-29T16:24:44-04:00 (v1.5 acceptance E, spec-lemmas default rules): Compiled-files, v1.4.2 config, against the same config with every override deleted: `summary_default_rules` equals the deleted-override run's `summary` in all five blocks (first_party, third_party, all, proof_code, test_code). First-party security with inputs is 644/1,301 (49.50%); default rules only, 644/1,348 (47.77%). The 47 SLoC difference is port (6) plus healthcheck (41); `*::tests::*` moves 0 runtime SLoC in this mode because all 53 of its matches are already test code (logs/v1.5/s4/E-default-rules.log).

2026-10-29T16:30:01-04:00 (v1.5 section 5, overrides for Andrew to decide): The worked config examples/scratch-server.formal-coverage.toml keeps only the two includes the code justifies: `http_subset::parse` (every byte read from a client goes to it) and `scratch_server::serve_connection` (reads each accepted stream). Both are already reachable from main, so they move 0 SLoC. Not made overrides, left security-relevant pending a decision: (1) `scratch_server::port` (src/main.rs, 6 SLoC) parses `SCRATCH_PORT` at startup. Startup code is debatable: the environment is operator-controlled, but a bad value decides the bind address. (2) `scratch_server::healthcheck` (41 SLoC). The plan's sample reason ("loopback only, never reads network input") is false for this code: it opens a TLS client to 127.0.0.1, loads `cert.pem` from `SCRATCH_TLS_DIR` and reads the server's reply with `read_to_string`, so it does read network input, from loopback only. (3) typenum: compiled-files 13,460 lines, linked-lines 0. Type-level, but its compiled files contain runtime trait impls, so "no runtime code paths" is not literally true. (4) vstd: compiled-files 13,940 lines after removing spec/proof functions; linked-lines 0. Its exec-mode functions can be called at runtime. (5) libc: compiled-files 11,645, linked-lines 0 (bindings: extern declarations and constants). It is the syscall surface, and its default `security = true` needs no input. Excluding (1)+(2) would give 644/1,301 (49.50%) first-party; keeping them gives 644/1,348 (47.77%), the lower and more conservative figure.

2026-10-29T16:30:01-04:00 (v1.5 acceptance G): spec-lemmas host export with the worked config (logs/v1.5/G/spec-lemmas-summary.log). compiled-files: libc 11,645 (< 20,000) and third-party runtime security 140,348 (< 150,000); both bounds met. linked-lines on a host release build with debug info (shipped opt-level z/LTO/1 CGU profile; only debug=true and strip=false overridden by environment; sha256 7ff3d9c4...): 8,721 linked lines, lower still. One fallback: getrandom 0.4.3, whose crate name appears in symbols that belong to getrandom 0.3.4. Survey (logs/v1.5/G/survey-summary.log): Vest, Anvil and Firecracker exit 0 in all three modes. The toolchain has no aarch64-unknown-linux-gnu standard library (rustup cannot fetch one offline), so compiled-files falls back for every survey dependency. I added a pre-check so `cargo check` is not started at all in that case, which means no survey build scripts ran on the host. No aarch64-linux binaries exist for linked-lines, so those runs fall back for every dependency, with the reason recorded. Survey third-party totals therefore equal whole-crate (1,035,488 / 2,974,275 / 1,718,910). I did not substitute a host-triple build of the survey projects: it would measure a different closure and execute their build scripts on the host. Recorded in docs/survey.md.

2026-10-29T16:30:01-04:00 (v1.5 docs): README, docs/evidence.md (modes, fallbacks, test detection, schema 3, two figures, the F exception list), docs/scratch-server.md (three-mode table) and docs/survey.md (nine-run table) updated. The old examples/scratch-server/formal-coverage.toml stays as the schema-2 form used by historical replay scripts, without the tests glob since section 2. The v1.2 replay script (scripts/target_deps.py) asserts the v1.2 numbers and now needs `--size-mode whole-crate` with fixtures/v1.5/v1.4.2-scratch-server.toml to reproduce them; acceptance F covers that equivalence instead.

2026-10-29T17:52:18-04:00 (v1.5 Linux, Claude Code): Container fcsurvey-main from the local rust:1.98.0-bookworm arm64 image (digest sha256:82150a52ec202c1b14d7817e14516c392bb7f5cfebd88f1ed531cb37ebd39922; rustc 1.98.0 88d9e12ae 2026-08-18, host aarch64-unknown-linux-gnu), --cpus 6 --memory 4g --memory-swap 4g, repository bind-mounted at /fc. Toolchains: Anvil pins 1.98.0 (the image default); Firecracker pins 1.97.0, installed with `rustup toolchain install` from its rust-toolchain.toml (minimal profile plus its listed aarch64/x86_64 musl targets); spec-lemmas and Vest pin none and use 1.98.0, with aarch64-unknown-linux-musl added. rustup updated itself from 1.29.0 to 1.29.2 during the install (default rustup behaviour, logged in logs/v1.5-linux/rustup.log); the toolchains themselves are the pinned versions. The tool runs inside the container, so cargo metadata, cargo check and every build script run on Linux; the formal-coverage Linux binary is built there with --frozen from .cargo-home. The driver passes repository paths as /fc/... and removes the /fc/ prefix from reports exactly like the host prefix, so committed outputs have no absolute path.

2026-10-29T18:00:16-04:00 (v1.5 Linux, system build dependencies): The first container cargo check of Firecracker (gnu) failed in two build scripts, both on missing system libraries, not crates: seccompiler's build script links -lseccomp from /usr/local/lib, and userfaultfd-sys runs bindgen, which needs libclang. That left 4 dependencies on whole-crate fallback, and the firecracker binary cannot be built at all without them. Decision: install Firecracker's own documented build environment (tools/devctr/Dockerfile) in the disposable fcsurvey-main container: Debian bookworm libseccomp-dev 2.5.4-1+deb12u1, libclang-dev/clang 1:14.0-55.7~deb12u1, musl-tools/musl-dev 1.2.3-1, libtool/gperf/autoconf/automake (logs/v1.5-linux/apt.log), the devctr's musl-gcc header symlinks, and the devctr's static libseccomp: tag v2.6.1 (commit a81cc2de8ee7) cloned and built with CC='musl-gcc -static', installed under /usr/local exactly as the devctr does (logs/v1.5-linux/libseccomp-musl.log). Debian's 2.5.4 alone is not enough: seccompiler calls seccomp_export_bpf_mem, which arrived in libseccomp 2.6. This is network use beyond the rustup installs the prompt names explicitly. It changes no measured source: crates still come only from the pinned cargo homes with --frozen. The alternative, listing Firecracker's dependencies as fallbacks with no binary, would leave the Linux measurement this round exists to produce unmeasured. Conservative reading, logged here.

2026-10-29T18:09:10-04:00 (v1.5 Linux, survey compiled-files): Container runs, target aarch64-unknown-linux-gnu, cargo check --frozen inside the container (logs/v1.5-linux/survey/). Vest 0 fallbacks, third-party 669,825 (whole-crate 1,035,488). Anvil 0 fallbacks, 1,298,101 (2,974,275); plain cargo check of Anvil succeeds without Verus. Firecracker 2 fallbacks, 465,089 (1,718,910; 465,115 in the earlier run whose firecracker build script failed on libseccomp 2.5.4): errno 0.3.14, which rustix only uses under a cfg not taken on Linux, and aho-corasick 1.1.5, enabled through dev-dependency feature unification (criterion/env_logger -> regex). cargo metadata keeps both in the runtime closure; cargo check (exit 0) never builds them. They keep whole-crate sizes, as chacha20/getrandom do for spec-lemmas. whole-crate in the container reproduces the macOS v1.5 reports except the cargo_version string, and first-party figures equal macOS in both modes (logs/v1.5-linux/survey-check.log).

2026-10-29T18:09:10-04:00 (v1.5 Linux, tool fix): report.cargo_version ran `cargo --version` in the tool's working directory, while cargo metadata/check run in the project root. Under rustup that reported 1.98.0 for Firecracker, whose rust-toolchain.toml selects the 1.97.0 that actually ran. version() now runs in the project root (src/dependencies.rs). Host Homebrew cargo has no override, so host outputs, and F, are unchanged. Not unit-tested: the behaviour depends on a rustup override, and the container runs show it (Firecracker reports cargo 1.97.0).

2026-10-29T18:09:10-04:00 (v1.5 Linux, Firecracker linked-lines): tools/release.sh defaults to LIBC=musl and builds `--workspace --bins --examples`, so the shipped aarch64 target is aarch64-unknown-linux-musl. I replicated that command with CARGO_PROFILE_RELEASE_DEBUG=true and CARGO_PROFILE_RELEASE_STRIP=false; the rest of the release profile (panic abort, LTO, 1 CGU, strip none) and the .cargo/config [env] aws-lc flags come from the project. release.sh's post-build strip step was not run. The binary is static aarch64 musl ELF with debug info, sha256 3e31ea7e48f5621a9d0b7239042bb83091f8f64eca2c8dd287b75585b8a56a27, built in 2m50s with no OOM. Side effect of debug=true: Firecracker's build.rs keys on DEBUG and embeds the empty seccomp policy (resources/seccomp/unimplemented.json) instead of aarch64-unknown-linux-musl.json. That is embedded data; the Rust code linked is unchanged. Runs were done with --target aarch64-unknown-linux-musl in all three modes so each comparison uses the binary's own target: the musl and gnu closures are the same 78 packages with the same whole-crate total, and compiled-files is 464,396 on musl against 465,089 on gnu. linked-lines gives 4,571 linked lines and 1 fallback: wyz 0.5.1, whose symbols are linked with no line rows, falls back to whole-crate 1,733. That exceeds its compiled-files 1,330, the one ordering exception. It comes from the fail-closed whole-crate fallback, not a measurement. Finding: aws-lc-sys counts 0 linked lines, yet the binary links aws-lc's C/asm: 161 compile units, ~108,116 distinct (file, line) pairs at live addresses, counted with readelf decodedline (logs/v1.5-linux/firecracker-aws-lc-c-lines.log). aws-lc-sys's build remaps the C debug paths to /aws-lc/..., so they match no package directory, and C symbols are not Rust crate paths. No mode counts that C code, because all three count .rs files only. The 0 means 'no Rust lines', not 'no code'. I did not change the attribution rule; that is a design decision for Andrew.

2026-10-29T18:19:35-04:00 (v1.5 Linux, Anvil linked-lines): Upstream builds Anvil controllers with `cargo verus build`. Verus is fenced, and plain `cargo check` of Anvil succeeds (Verus macros erase ghost code outside Verus), so the binaries come from plain `cargo build --frozen --release --bins --target aarch64-unknown-linux-gnu` with debug=true/strip=false. The manifest has no release profile, and the controllers ship as glibc binaries on Ubuntu (docker/controller/Dockerfile). The build took 2m12s at peak 3.3 GiB, with no OOM. Seven runnable binaries were measured; esr_composition is an empty `fn main() {}` verification target and was not. Headline: the largest total, vstatefulset_controller 123,754 linked lines. The four controllers give 123,338–123,754 with 8 fallbacks; the three admission controllers 119,266–119,274 with 3 fallbacks (getrandom@0.3.4, getrandom@0.4.3, hashbrown@0.14.5). Every fallback is 'symbols from this package are linked but have no line rows': each shares its crate name with another linked version, and symbols carry no version. These whole-crate fallbacks are the 8 ordering exceptions (fallback > compiled-files).

2026-10-29T18:19:35-04:00 (v1.5 Linux, spec-lemmas musl): Export verified against `git archive 2fa5eb78a6f9` (67 files, 0 differ). whole-crate equals macOS: same 38-package closure, 336,654 SLoC. compiled-files (check target dir target/v1.5-linux/spec-lemmas-check, kept apart from the host's darwin dir): libc 15,868, against 11,645 on macOS; third-party 144,872, against 140,348. Only libc, getrandom@0.3.4 (656 → 929) and libcrux-platform (186 → 214) change. Fallbacks are unchanged: chacha20@0.10.2 and getrandom@0.4.3. Both plan bounds hold on Linux. linked-lines: `cargo build --release --frozen --bin scratch-server --target aarch64-unknown-linux-musl` with only debug/strip overridden; the shipped profile is opt z, LTO, 1 CGU, panic abort. It gives a static ELF, sha256 4b3940edb56d…, 8,873 linked lines with 1 fallback (getrandom@0.4.3, 2,375 whole-crate), against 8,721 on macOS. Not counted: static musl libc itself, ~3,479 linked C lines in 175 compile units (readelf). The libc crate counts 0 because it is bindings. The Dockerfile builds on rust:1-alpine, while this build is bookworm with the rustup musl target. Both produce static aarch64 musl with Rust's bundled musl, but the toolchain differs (rust:1-alpine is unpinned), as recorded.

2026-10-29T18:19:35-04:00 (v1.5 Linux, acceptance): F rerun with the host binary built from the final sources (sha256 a334226cef58…): 5/5 cases byte-identical to v1.4.2 under whole-crate (logs/v1.5-linux/acceptance/F.log). cargo test --frozen 63 passed, 1 ignored; clippy --all-targets -D warnings, fmt --check and git diff --check clean; scripts/test_v15_linux.py 11 tests pass; check-public.sh tree scan 0 lines. Container fcsurvey-main is removed after the commit; no other container or image was touched.

2026-10-31 (v1.6 start): Read the authoritative plan and required source/docs/drivers. Re-probed inventory category rules, token spans, separate proof totals, input reasons and retained replay paths. Starting tree clean at 03945a1 (plan over v1.5); configured identity Dudley retained. Baseline built frozen from existing .cargo-home and all five v15 replay cases started before edits. No network, containers or external writes. Memory service writes deferred because this task is offline and repository-only.

2026-10-31 (v1.6 M1 rules): Ghost recognition is limited to Verus runtime functions and complete token constructs. All delimiters participate in line ownership; any runtime token keeps the line runtime. Arbitrary macro inputs are opaque. Keep a mode-independent ghost_sloc count for displaying both denominators without rerunning evidence acceptance; runtime mode reports zero inline_proof_sloc. No evidence or relevance policy changes.

2026-10-31 (v1.6 M1 acceptance): Seven units hand-counted: signature 4 runtime/5 ghost, loops 14/7, statements 5/14, mixed 1/0, opaque macro 6/0, comments 4/0, ordinary Rust 4/0. Both modes pass. Existing weighted-report fixture expectation changed from 12 to 10 security runtime lines (two contract-only lines removed); proven share becomes 30% instead of 25%. Initial full suite exposed that expected denominator change, not an evidence-policy failure. First-party malformed files currently abort inventory, contrary to the plan's claimed existing fallback; a separate conservative tool fix with regression will cover that discrepancy.

2026-10-31 (v1.6 tool fix, malformed first-party source): Inventory now retains every nonblank line of an unparseable first-party file as a synthetic runtime hazard and lists unparseable_files. Escape scanning records an explicit file-scope unknown hazard rather than claiming no escapes; gates fail closed. The synthetic unit is never Verus-eligible. No receipt or evidence acceptance rule relaxed. Regression covers report generation, all nonblank lines (including comments), zero inline proof and gate failure. logs/v1.6/unparseable.log: 2 tests pass.

2026-10-31 (v1.6 M2): Frozen baseline build at 03945a1 has no src/Cargo.* differences from 887b730. Replayed all five v15 cases with unchanged v1.4.2 configs and whole-crate sizing. logs/v1.6/M2.log: 5/5 JSON and Markdown byte-identical in runtime mode. scripts/v16_regression.py explicitly enumerates the new ghost/count/range/ratio keys, first-line suffix and ratio section; it preserves all old fields, warnings and report bytes. Two negative normalizer tests verify old SLoC/warnings or unrelated Markdown changes remain visible. A release replay including the M3 ratio implementation is also underway in logs/v1.6/ratio-runtime/ for final compatibility and M4 paired data.

2026-10-31 (v1.6 M3 decisions): Headline proof numerator includes security-relevant standalone and inline proof inventory, irrespective of proof status; denominator is accepted unbounded runtime proven only. All-first-party, crate and module rows cover all units of their scope. Empty module is explicitly <unattributed>; no proof cost is lost. Separate bounded column never contributes to ratio. CLI > schema-3 config > default inclusive 1:10; finite nonnegative bounds and nonempty reasons required. A configured TODO remains an input gate failure even when CLI overrides the range or disables the ratio gate. Module rows only warn. Ratios are checked unrounded, formatted to two decimals. Report schema stays 3 with additive fields, matching the plan's compatibility requirement.

2026-10-31 (v1.6 M3 acceptance): Synthetic source-bound receipt tests cover 8 standalone + 2 inline over 8 proven = 1.25, root attribution, below-range module warnings with passing headline gate, bounded runtime exclusion, n/a, default/config/CLI precedence, open bounds, invalid/missing reasons/bounds, TODO, inclusive limits, gate exits and disabled ratio gate. logs/v1.6/M3.log passes 3 tests; M3-initial.log passes full suite (one existing release performance test ignored); M3-clippy.log clean. No evidence acceptance changed.

2026-10-31 (v1.6 tool fix, multiline ghost literals): Review found that raw token spans include blank literal lines, while SLoC deliberately excludes blank lines. Added a raw ghost-string fixture with a blank line and comment-looking literal content. Regression fails before the fix (4 ghost lines versus hand-counted 3), passes after intersecting ghost-owned lines with original nonblank source lines. This prevents subtracting a line that was never runtime SLoC. Logs: logs/v1.6/ghost-literal-before.log and ghost-literal-after.log. Detection grammar and evidence unchanged; final M4 paired runs use this correction.

2026-10-31 (v1.6 M4 method): Use the same five v15 replay cases, unchanged v1.4.2 configs and whole-crate sizing to isolate ghost-line accounting. This reproduces the plan's 4,732 standalone / 644 proven / 1,363 security runtime starting point. Both bundle and host-metadata spec exports are retained. The survey uses its pinned aarch64 Linux targets and retained receipts. No dependency binaries, Linux build scripts or verifier execution are needed to calculate these first-party ratios; no Docker runs performed. Historical compiled-files/linked-lines dependency measurements remain labelled v1.5, not claimed as newly reproduced. scripts/v16_measure.py reconciles every unit's exact line movement, standalone+inline sums, ratio arithmetic, receipt outcomes, trust/escapes, dependencies and paired proven-mode figures before producing the portable artifact.

2026-10-31 (v1.6 tool fix, trusted footprint): M4's strict paired audit rejected Vest: accepted-run trusted_sloc changed 234 -> 178, and inventory trusted sizes changed in Vest/Anvil. Cause: trusted-item sizing summed the newly runtime-only u.sloc, silently dropping unchecked ghost source. Preserve the full trust footprint as u.sloc + u.inline_proof_sloc. No receipt or scope rule changed; proof_scope reliance text and trusted-item/run SLoC now remain identical in both modes. New synthetic source-bound receipt regression fails before (5 vs 6 trusted SLoC), passes after; all four ratio tests pass (logs/v1.6/trusted-before.log, trusted-after.log). M4 audit remains strict, rather than ignoring these changes; final measurements and required checks will be rerun.

2026-10-31T14:06:11-04:00 (v1.6 M4 acceptance): All five final paired replay audits pass without exceptions: exact per-unit runtime drop equals inline proof, standalone + inline equals total proof, full arithmetic reconciles, receipt decisions/credited IDs/statuses/scopes/trusted footprints/escapes/dependencies unchanged. Final runtime-mode M2 remains 5/5 byte-identical (logs/v1.6/M2.log). Both spec exports: 4,732 standalone; runtime 0 inline / 644 proven / 1,363 security runtime / 7.35 within; separate 198 inline / 446 proven / 1,165 security runtime / 4,930 proof / 11.05 above. All-first-party runtime 3,005 -> 2,807, same proof and proven totals. Survey security ratios runtime -> separate: Vest 8.05 within -> 14.19 above (all-first-party 34.99 -> 59.74 above); Anvil and Firecracker n/a, no unbounded runtime proven. All 79 spec module rows and three crate rows retained in both modes in the portable artifact; docs list every spec module. No range/detection tuning, Docker or new verifier runs.

2026-10-31T14:13:04-04:00 (v1.6 tool fix, range-input scope label): Final report review found that the configured ratio range's headline scope was rendered as “1 units” by the generic input renderer. Render the recorded first-party security-relevant scope explicitly instead of claiming one function match. Added a regression assertion; it fails before and passes after (logs/v1.6/range-scope-before.log, range-scope-after.log). No metrics, scope/evidence decisions or gate rules change. Rebuilt frozen, reran all five cases in both modes and the strict M4 audit plus M2: all pass. The results artifact changes only the report.rs provenance hash; every measured value is unchanged.

2026-10-31T14:13:04-04:00 (v1.6 M5 checks and limit): README documents the split, ratio, inclusive range, CLI precedence/disable switch, scope and cost-not-quality limit (ensures true). The worked schema-3 example gains a reasoned 1:10 table; evidence.md documents token ownership, mixed lines, unparseable hazards, paired modes and additive JSON. Final source tests: cargo test --frozen 69 pass / 0 fail / 1 existing release-only performance test ignored; cargo clippy --frozen --all-targets -- -D warnings, cargo fmt --check, git diff --check and two Python normalizer tests pass. Logs are all under logs/v1.6/M5-*. Last paired M4 audit and M2 5/5 compatibility pass after the final reporting fix. No new crates, network, containers, outside-repository writes, branch changes, identity overrides, push, tag or release.

2026-10-31T14:13:04-04:00 (v1.6 M5 public scan limitation): The required check-public.sh takes a private denylist argument. No such file exists in this repository (including hidden in-repository files); the existing docs reference a separately supplied private notes file. Respecting the explicit repository-only fence, did not read outside it or invent private-name rules. Ran the unchanged scanner with a local structural denylist for author-directory prefixes, agent directories and private LAN patterns, plus its built-in key-armor check: 0 matching lines (logs/v1.6/M5-public-structural.log). This is a limited scan, not the full private-term acceptance check. M5 stays unchecked pending that full scan; independent external acceptance and the existing ignored release-only performance test were not run. Memory diary service writes remain deferred under the offline/repository-only instruction; decisions and evidence are retained here.

## 2026-11-02 v1.7 initial decisions

Read authoritative v1.7 plan and required implementation/docs/replay sources; exported upstream ef65f76 from git objects. Docker re-probed: native aarch64, 12 CPUs, 7.748 GiB. Configured commit identity is Dudley; retain it as requested. Shipped lock copied read-only from scratch-server on bertie-boundary. CI pins hax-lib-v0.4.2 and F* v2025.10.06 but PROOFS.md specifies 2025.03.25; primary proof attempt will use PROOFS.md version. No Cargo.lock or Rust toolchain file in upstream archive. Source working trees are not used.

Conservative implementation choice: byte identity at whole F* module/interface granularity, so any patch change makes every definition in that module trusted. This deliberately undercredits unchanged individual definitions; no cross-model proof transfer. Closed supported F* commands use explicit source inputs and no checked-cache loading. Receipts remain caller evidence, not execution attestations.

## 2026-11-02 v1.7 M2

Mapping is exact and unique, with unsupported names left unmapped. F* Pure True postconditions are safety-only; meaningful ensures functional. Local references flag self-consistency heuristically and retain the postcondition text. All module/interface differences become trusted, conservatively including unchanged functions in the affected module. Assumptions block local module credit and remain globally gate-visible. PROOFS.md's certificate_verify ensures and ecdsa_signature True interface were re-probed from the ef65f76 archive. Synthetic contract tests pass. First setup attempt uses hax tag hax-lib-v0.4.2 and builds OCaml 5.4.1 inside Docker; F* 2025.03.25 provides Linux x86_64, Darwin arm64 and source, but no Linux arm64 prebuilt asset.

## 2026-11-02 v1.7 M3

Seven synthetic receipt variants pass: clean extracted credit, lax rejection, admission hazard, patch-altered trust with location, interface-only trust, stale-source rejection and functional self-consistency. Additional hostile receipt mutations cover identities, commands, hashes, paths, missing/unknown data, incomplete artifact inventories and partial outcomes. All fixture writes/logs are under logs/v1.7; no fixture Rust or third-party verifier runs on the host. These carry receipt-policy acceptance only, not real proof execution.

## 2026-11-02 v1.7 receipt-validation bug fix

Adversarial follow-up found that an unknown F* source pragma could weaken checking despite a strict command line, and cached artifacts / a claimed success without matching log output were not explicitly rejected. Added fail-closed source-option grammar, cached-artifact rejection, matching module success output, and unique fresh basename checks. Regression test `file_options_and_cached_or_unlogged_results_cannot_bypass_checks` passes with the seven-case suite (logs/v1.7/bug-regression.log). This strengthens validation; no evidence exceptions.

## 2026-11-02 v1.7 M4 re-probes and mount correction

Fork fbbcc13 was fetched inside Docker and exported by git archive. Exact archive comparison finds Rust changes only in src/stream/server.rs, src/tls13api.rs, src/tls13record.rs, tests/test_tls13api.rs; every .fst/.fsti is identical between trees. The current scratch-server commit is e51db51950f15adcd3b4834af70faec28b5940da with a clean Cargo.lock. Its lock includes newer libcrux versions alongside old ones; manifest records the actual complete set rather than relying on the plan's approximate inventory.

Before any Bertie execution, exports were re-created under .tmp/v1.7-sources, separate from the writable output directory. The initial setup container's read-only source mount had an unnecessary writable alias via /out/upstream; no Bertie code ran there. Actual Bertie runs will mount only the separate exports read-only at their host absolute path, with one output mount at its host absolute path. Mutable generated outputs use an explicit copy whose Rust identity is audited. Lock adaptation, if required for workspace/dev targets, starts from the copied shipped lock and fails on any changed existing dependency version/source; no fresh primary lock resolution.

## 2026-11-02 v1.7 interface-trust bug fix

A checked interface with a present but failed implementation must remain trusted. Fixed the distinction between a body merely appearing in the artifact inventory and a successfully checked implementation. `failed_implementation_leaves_its_interface_trusted` passes with all six hax integration tests (logs/v1.7/interface-bug-test.log). Also factored the mutation-test type alias to satisfy clippy; no validation relaxation.

## 2026-11-02 v1.7 trust-reporting bug fix

Opaque/replacement fixtures exposed that a definition row could say proven-extracted even when Rust trust correctly blocked runtime credit. Definition rows now inherit Rust trust; per-run reliance explicitly includes hax. Final receipt credit lists are reconciled with actual statuses and duplicate trust/escape sites are deduplicated. Extended opaque/replacement/assume-val regression assertions pass in logs/v1.7/trust-bug-test2.log (7/7 integration tests). Validation remains strict.

## 2026-11-02 v1.7 F* setup retry

hax 0.4.2 at 5ccf89dd2e996c9f88f2267eaa2a64739c4ca41a built successfully. F* 2025.03.25 source 71d8221589d4d438af3706d89cb653cf53e18aab failed with OCaml 5.4.1 / current Sedlex and ppxlib: malformed Unicode Sedlex pattern and Longident API mismatch. Retry uses the same pinned F*, a separate OCaml 4.14.2 switch, Sedlex 3.3 and ppxlib 0.35.0. Logs: fstar-setup.log and fstar-compatible.log. No alternative F* version yet; within setup budget.

## 2026-11-02T15:29:09-05:00 v1.7 Claude Code resumes mid-M4 after Codex's usage-limit stop

Read dev/PROGRESS.md, dev/NOTES.md, git log and PLAN-HAX-FSTAR.md before touching anything.
M1-M3 were already committed; the native OCaml F* build retry above was still unresolved
(rust-version.log/hax-version.log/z3-version.log present at `runs/v1.7/bertie/`, but
`fstar.exe --version` recorded "command not found"). Codex's uncommitted working-tree diff
(README.md/src/fstar.rs/src/report.rs: list ProVerif/SSProve upstream models as uncredited,
never Rust proof) verified clean — `cargo test --frozen` (all suites incl. fstar_evidence
7/7), `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` all passed — and
committed as-is (ef4333a) before continuing M4. hax extraction/patches had already run
natively for both trees (`work/{upstream,shipped}/`): extraction skipped (exit 125, lock
drift), patches failed without a working fstar.exe, archived-models snapshot restored into
`proofs/fstar/{extraction,extraction-panic-free}` by the existing fail-closed fallback.

Unblocked F*: it has no Linux arm64 prebuilt, but its GitHub releases do ship Linux x86_64 for
both 2025.03.25 and 2025.10.06, and this Mac's Docker Desktop runs that binary correctly under
`--platform linux/amd64` QEMU emulation (confirmed first with a plain `fstar.exe --version` in
a bare `debian@sha256:a3bba7dc…` amd64 container). No native OCaml F* build needed. First
amd64 attempt reused the existing `hax-driver.py typecheck --clean` invocation and reported
exit 0 for both `extraction`/`panic-free`/both trees — traced to a real bug, not progress:
Bertie's own `proofs/fstar/*/Makefile` `clean` target is `rm -rf .cache/*; rm *.fst`, and
chaining that straight into `make verify` leaves zero `*.fst` ROOTS, so "verify" vacuously
reports "Nothing to be done." PROOFS.md's documented command is plain `./hax-driver.py
typecheck`, no `--clean`. Fixed in `scripts/hax/amd64-check.sh` (not `src/`, so no cargo
regression needed): clear only `.cache/` directly and restore the archived-models `.fst`
snapshot before checking. Rerun with F* 2025.03.25 (matching PROOFS.md) now fails for real,
immediately: "Namespace Core cannot be found" inside the hax proof-libs themselves, before
reaching any Bertie code. Bertie's `hax.yml` CI actually pins hax-lib-v0.4.2 with F*
**2025.10.06**, not 2025.03.25; rerun with 2025.10.06 resolves that namespace and verifies 54
(`extraction`) / 47 (`panic-free`) modules — the hax proof-libs plus several early Bertie
modules — before failing on the same "Namespace Core cannot be found," now at
`Bertie.Tls13utils.fsti`, identically for both trees. Bertie's CI only runs `extract-fstar`,
never `typecheck`, so the committed snapshot can drift stale relative to the hax-lib version
CI pins without CI ever catching it; recorded as the most likely explanation, not asserted as
certain. This whole typecheck attempt is diagnostic only — it checks the archived snapshot,
not a fresh hax extraction — and earns zero proven-extracted credit either way.

Traced the lock-drift block precisely rather than accepting it as opaque: `audit-lock.py`'s
"changed" set for both trees is exactly `rand_core 0.10.1`, reached via `bertie -> hax-lib
0.4.2 -> hax-lib-macros-types -> uuid 1.29.0 -> getrandom 0.4.3`. In the shipped
(scratch-server) lock, that `getrandom 0.4.3` entry also lists `rand_core 0.10.1` as a
dependency (an optional `rand_core`-compatibility feature), switched on by feature
unification from some other, unrelated scratch-server workspace member; resolving bertie
standalone never enables it, so the edge disappears and the audit (correctly) calls that a
closure change. This has nothing to do with bertie's own code paths, but the audit is
deliberately strict about any closure change and was not relaxed: special-casing a
diagnosed-benign difference would be tuning validation to get a number, which the task
forbids. `--fstar-log` was fed real evidence.json sidecars (true `extraction_exit_code: 125`,
real `log_sha256`) for both trees/both logs; all four are correctly rejected with
`unsupported or failed extraction`, confirming the receipt grammar fails closed on a genuine
(not synthetic) run exactly as M1-M3 designed it to.

Rebuilt the Linux (arm64, native) `formal-coverage` tool binary from the already-current
`runs/v1.7/bertie/tool-source` (Codex had copied the working tree, including the
uncommitted M4 diff, before stopping) and ran the `compiled-files`-mode `report` step
(measure.sh's invocation) for both trees inside the same `rust:1.98.0-bookworm` arm64
container the dep-info paths were generated in. Results: upstream first-party/third-party
security SLoC 5,832/294,934 (combined 300,766), shipped 5,863/294,934 (combined 300,797);
both 0.00% proven-extracted (receipts rejected as above), 2 first-party hazards (same
`benches/client_stack.rs` functions, both trees), 3,054 escapes, 46 trusted items (10,924
SLoC). `differences.json` (already computed by Codex) confirms exactly 4 Rust files differ
between the trees and all `.fst`/`.fsti` files are byte-identical. Secondary, clearly
labelled, never primary: a fresh non-`--locked` `cargo metadata` resolution of bertie alone
needs only 25 of the shipped lock's 39 libcrux package entries; the other 14 (all
newer-line, `0.0.7`-`0.0.11`) belong to other scratch-server workspace members.

v1.6 replay reconfirmed unchanged after the M4 commit: rebuilt the release binary, reran
`scripts/v15_replay.py` for all five retained cases (`--size-mode whole-crate --ghost-lines
runtime`, `--host-config fixtures/v1.5/v1.4.2-scratch-server.toml` — the config that still
carries the `*::tests::*` glob the default example config dropped in v1.5), diffed against
the retained `logs/v1.7/replay/final-runtime/` baseline: 5/5 `report.json`/`report.md` pairs
byte-identical (logs/v1.7/m4-resume-*.log, logs/v1.7/replay-m4-check/).

`scripts/v17_regression.py logs/v1.7/replay/runtime logs/v1.7/replay/final-runtime` (the
pairing its own progress note implied) fails: both directories already carry the v1.7
`proven-extracted` field (identical bytes for vest, confirmed by direct `diff`), because
`logs/v1.7/replay/runtime` was captured post-M1, not pre-v1.7. The real pre-v1.7 baseline is
`logs/v1.6/ratio-runtime/` (confirmed: no `proven-extracted` key anywhere in its JSON).
`scripts/v17_regression.py logs/v1.6/ratio-runtime logs/v1.7/replay-m4-check` (current,
post-M4-commit binary) gives PASS, 5/5 identical except the empty column
(logs/v1.7/m5-v16-replay-final.log) — the plan's actual acceptance bullet.

Added a `runs/v1.7/bertie/*` gitignore allowlist (mirroring the existing `runs/v1.4/*/*`
pattern) for `manifest.json`, `differences.json`, `summary.json`, and per-tree
`report.json`/`report.md`/`typecheck-{extraction,panic-free}.log(.evidence.json)`/
`extract.{log,exit}`/`patches.{log,exit}`/`lock-audit.json`; everything else under
`runs/v1.7/bertie/` (toolchains, caches, full source checkouts, ~12 GiB total) stays
ignored. Wrote the M5 docs/survey.md "Bertie run (v1.7)" section, including the
`certificate_verify`/`ecdsa_signature` worked example with real file:line references
(`src/tls13formats.rs:1130/1163/1192` in the upstream archive, matching the plan's citation
and M2's existing synthetic regression).

## 2026-11-02 v1.7.1 M1 (Claude Code, after Codex's usage-limit stop with no v1.7.1 work done)

Tree was clean and had no runs/v1.7.1; started M1 from scratch. Exports: scratch-server e51db51 via `git archive` of ../scratch-server; Bertie ef65f76/fbbcc13 via `git archive` of the v1.7 bare clone `runs/v1.7/bertie/bertie.git` (../bertie-spike does not hold those commits); both Bertie exports are `diff -r` identical to the v1.7 exports under `.tmp/v1.7-sources`. Shipped scratch-server Cargo.lock hash equals the v1.7 manifest's (8040adf7...). Bertie's Cargo.toml is byte-identical between ef65f76 and fbbcc13, so no dependency-list difference to report.

Harness decisions (all conservative / toward disclosure):
- Audit v2 compares resolved dependency *targets* (name+version), not raw lock strings, because cargo rewrites a bare reference like `"object"` to `"object 0.40.0"` as soon as a second version exists. Found on the first real run (3 `-` lines in lock.diff are exactly such respellings, plus the Bertie `source` line).
- Closure for "inside Bertie's closure" is the union of four `cargo tree -p bertie -e normal,build` views: proof features (`--no-default-features --features defensive,std`) and Bertie's defaults (`api,std,defensive`), each with and without `RUSTFLAGS=--cfg hax`. The first pass without `--cfg hax` missed hax-lib's `cfg(hax)` dependencies (uuid, getrandom 0.4.3, hax-lib-macros...), which are exactly the packages the v1.7 block was about; the union is stricter than the plan's single feature set.
- Any package removal/version/source/checksum change anywhere in the shipped lock blocks; dropped edges block anywhere; added edges inside the closure block; added edges and packages outside it are accepted and listed. Bertie's own new edges are accepted only if cargo metadata marks them dev-only.
- Toolchain mounted read-only (`/out` -> runs/v1.7/bertie); HOME and CARGO_HOME are new writable dirs under runs/v1.7.1 (CARGO_HOME seeded by copying the v1.7 one); opam read with `--readonly` from the v1.7 root. Network used once: `cargo fetch --locked` on the unmodified scratch-server export, in Docker.
- Result: audit v2 passes for both trees, and the two resolved locks are byte-identical (sha256 f8a7af69...). The getrandom 0.4.3 -> rand_core 0.10.1 edge that blocked v1.7 is retained in the shipped-workspace lock.
- Shipped features (scratch-server default dependency on bertie): `api`, `std`, `defensive`; proofs use `defensive,std`, so `api` is the only difference.

## 2026-11-02 v1.7.1 M2 (Claude Code)

Fresh extraction ran in Docker (`--network none`, hax 0.4.2 / 5ccf89dd, nightly-2025-11-08) from the scratch-server workspace root, once per tree. Exit 0 for both; 19 `.fst/.fsti` files each, every one different from the committed v1.7 snapshot (upstream +5726/-5013 lines, shipped +5774/-5013; the 48-line difference is the shipped-only code). No file was added or removed relative to the snapshot, so nothing stale could be credited. Real command (`extract/command.txt`): `cargo hax -C -p bertie -p rand_core@0.9.5 --no-default-features --features defensive,std ; into -i '-**::non_hax::** -bertie::stream::**' fstar --interfaces '+** +!bertie::tls13crypto::** +!bertie::tls13utils::** +!bertie::tls13cert::**'` — the arguments in Bertie's `hax-driver.py extract-fstar` plus the `rand_core@0.9.5` pin (the plan's requirement: with two rand_core versions in the lock, an unpinned `-p rand_core` is ambiguous).

Pre/post sha256 snapshots of the whole workspace (excluding `target/`) show the Rust sources and manifests are byte-identical before and after extraction; only the 19 files under `bertie/proofs/fstar/extraction` changed.

Receipt decision (disclosure): the v1.7 validator accepts only `extraction_command == ["python3","hax-driver.py","extract-fstar"]`, and the receipt struct has `deny_unknown_fields`. I did not touch that grammar. The M3 receipts will carry that label, which stands for "the hax-driver.py extract-fstar arguments", while the real command including the pin is recorded in `runs/v1.7.1/*/extract/command.txt` and reported in docs/survey.md. The receipt's `hax-driver.py` hash covers the driver whose arguments were used, not a run of the driver itself. This is a labelling gap between the receipt and the real command, not a credit gap: the fresh files are hash-bound and the generator version/commit are real.

Fresh files are copied to `runs/v1.7.1/<tree>/fresh/` (hashes in `extract/fresh.sha256`, cross-checked against `extraction-inventory.json`).

## 2026-11-02 v1.7.1 M3 (Claude Code)

Typecheck: F* 2025.10.06 (prebuilt amd64 under QEMU, bundled Z3 4.13.3) passes all 8 `.fst` modules per tree; 2025.03.25 fallback not needed. The v1.7 module grammar allows only `fstar.exe [--include DIR]* FILE`, so each module is checked by its own command, with the hax/core/rust_primitives/libcrux-models libraries copied under `libs/` and listed in `checked` (their files are hashed; `apply_validated` therefore also classifies them, which inflates trusted-item and escape counts with library entries - M4 splits the counts by origin). No lax/admit options were used.

Patches: `patches.sh apply` (GNU patch 2.7.6) fails 30 of 31 hunks in both trees. Control: applying to the committed v1.7 snapshot fails identically, so the patch files are stale against hax 0.4.2 output *and* against the snapshot; recorded as the result, nothing was edited. Panic-free tier: not attempted, no credit.

Report root: the audited-workspace lock is not a valid lock for a standalone Bertie root. With Bertie's whole workspace as root, cargo pulled a git `libcrux-platform` through the `integration_tests` member (not part of the audited closure) and added 27 packages. Decision: root = the bertie package alone (the `[workspace]` members list removed, recorded in `root-manifest.diff`), audited lock copied in, cargo prunes it offline. `v171_rootlock.py` blocks on any source/checksum change and on any replaced version; here it passes: 101 packages pruned, none added, one edge (`getrandom 0.4.3 -> rand_core 0.10.1`, optional, enabled only by scratch-server) dropped. The extraction itself still ran on the unmodified workspace; the receipt's `Cargo.toml` hash is the scoped root's, which differs from the extracted Bertie manifest only by that members list (disclosed here and in the survey).

First report run (before any tool change): receipt accepted, 105 interface definitions `proven-extracted` per tree, 0 credited units. Cause: every Bertie `.fst` body is classified `hazard`, because `unsafe_options()` flags F* implicit-argument lines (`#u8`, `#t_Bytes`, `#FStar.Tactics.Typeclasses.solve`, `#pop-options`) as weakened options. Genuine hazards (`assume`, `--admit_smt_queries true`) also exist in some files. The false positive is fixed in a separate commit with regression test; no detection is loosened for real option pragmas.

## 2026-11-02 v1.7.1 M4 (Claude Code)

Tool fix (commit 56188b3): `unsafe_options()` treated every `#`-leading line without a quote as a weakened-options hazard, which includes F* implicit-argument lines (`#u8`, `#t_Bytes`, `#FStar.Tactics.Typeclasses.solve`, `#(t_Slice u8)`) and `#pop-options`. Every hax-extracted `.fst` body was therefore `hazard` and the first fresh report credited 0 units (174/176 hazard definitions). Now only hyphenated pragma words (`#push-options`, `#set-options`, `#reset-options`, unknown ones) are option lines; `#pop-options`/`#restart-solver` are benign; missing/odd quoted options stay hazards. This is not tuning to a number: the genuine hazards remain (Tls13formats.fst has 12 `assume` and a `--admit_smt_queries true` region; 29 `assume` in Bertie's extraction files overall). Before/after: 0 -> 50 credited units (upstream), 0 -> 51 (shipped); hazard definitions 174 -> 113 (upstream).

The v1.7 binary predates the fix, so the repo tool was rebuilt in Docker from `git archive HEAD` (offline, `--locked`, 1.98.0, CARGO_HOME copied from the v1.7 tool-cargo); the v1.7 toolchain directory was not modified. The sanitizer (`v171-sanitize.sh`) rewrote the committed typecheck logs after M3, which made the first M4 report reject the receipt ("log hash mismatch"); receipts were regenerated from the sanitized logs (no repo path remains in them) and accepted. Lesson: build receipts after sanitizing.

Out-of-proof-scope is computed by `v171_numbers.py` (syntactic cfg evaluation, exclusive reasons non_hax > stream > feature-gated). `stream` is both hax-excluded and `api`-gated; it is listed once under `stream`. No unit is gated by `api` outside `stream`, so "feature-gated, shipped-only" is 0; the 52 SLoC "inactive in both builds" are `hax-pv`/`secret_integers`/`test_utils` items the syntactic inventory counts as runtime.

Regression decision: the retained v1.6 baseline (`logs/v1.6/ratio-runtime`) records `cargo 1.99.1 (Homebrew)` and `aarch64-apple-darwin` targets, so a byte-identical new replay can only come from host cargo, which would run third-party build scripts (vest, anvil, firecracker, scratch-server) on the host; the takeover rules forbid that and Docker cannot reproduce those bytes. I did not run it. Evidence instead: `scripts/v17_regression.py logs/v1.6/ratio-runtime logs/v1.7/replay-m4-check` PASS (retained post-v1.7 replay), `git diff 8afd9df HEAD -- fixtures tests` is empty, the only `src/` change is `fstar.rs` (F*-evidence-only; the v1.6 replays pass no `--fstar-log`), and the full cargo test suite (including the v1.7 F* fixtures in tests/fstar_evidence.rs) passes. A new host replay should be run by Dudley if the byte-level check is wanted.

## 2026-11-03 v1.7.2 M1 (Claude Code; Codex hit its usage limit before writing anything for v1.7.2)

Tree at takeover: clean apart from two untracked v1.7.1 `report.log` files (left alone). `pgrep -f dudley-rerun-m5` was empty; no container started in M1.

Plan-required quote of F*'s own text for `--split_queries` (toolchain `runs/v1.7/bertie`, offline, no F* run):
- F* 2025.10.06 prebuilt, `runs/v1.7/bertie/fstar-bin-2025.10.06/fstar/bin/fstar.exe`, help strings extracted with `strings -n 8` (no execution): "Split SMT verification conditions into several separate queries, one per goal. Helps with localizing errors." / "Use 'yes' to always split." / "Use 'on_failure' to split queries and retry when discharging fails (the default)" / "Use 'no' to disable (this may reduce the quality of error messages)."
- Source for the older 2025.03.25 pin (only version whose source is vendored here), `runs/v1.7/bertie/fstar-src/fstar/src/basic/FStarC.Options.fst` lines 1405-1414: option type `EnumStr ["no"; "on_failure"; "always"]`, same description. The help text says 'yes' but the enum and `parse_split_queries` (line 2158) accept only `no`, `on_failure`, `always`; the plan's value list matches the code. The whitelist uses the code's values.
- Mechanism, `.../smtencoding/FStarC.SMTEncoding.Solver.fst` `do_solve_maybe_split` (line 1428): `No` -> `do_solve`; `OnFailure` -> `do_solve`, then `split_and_solve` on failure; `Always` -> `split_and_solve`. Every split goal is still sent to Z3 and must be discharged. `tcenv.admit` (the only bypass) is set by `--admit_smt_queries`/`--lax`, which remain rejected.
- Conclusion: nothing in the text suggests `--split_queries` can weaken soundness; the only quality warning is about error messages under `no`. No HONEST-FINDING.

Implementation: `unsafe_options(&str) -> bool` becomes `rejected_option(&str) -> Option<String>`, the first rejected option text in a pragma line. Whitelist: `--fuel N`, `--ifuel N`, `--z3rlimit N` (N parses as usize) and `--split_queries V` (V in always/on_failure/no). Rejected text is the option plus its value when the next token is not another `--` option (a missing value reports the bare option; a pragma with no quoted option string reports the trimmed line). Escape kind: `unsupported F* option: <text>`. `.fst` bodies still get one escape per rejected line; the `.fsti` interface check still only needs a boolean. `assume`/`admit`/`admitP` word detection and the `--admit_`/`--lax` interface substring check are untouched.

Rerun: `cargo test --frozen > logs/v1.7.2/m1-test.log 2>&1; tail -n 30 logs/v1.7.2/m1-test.log; cargo clippy --frozen --all-targets -- -D warnings > logs/v1.7.2/m1-clippy.log 2>&1; tail -n 30 logs/v1.7.2/m1-clippy.log`

## 2026-11-03 v1.7.2 M2 (Claude Code)

`declarations()` named every `let rec f` as `rec`. Now `declaration_start()` tries the prefix `let rec ` before `let `, so the name is `f` and the kind stays `let`. Column-zero `and g ...` continues the previous group and inherits its kind only when that kind is `let` or `type` (so `type t = ... and u = ...` stays a type and is filtered out as before; an `and` after `val` or with no previous declaration is ignored, unchanged from "unsupported syntax is uncredited"). Mid-line `and` stays inside the previous declaration's text; hax emits column-zero declarations and `Bertie.Der.fst` has no `and` at all, so no real-file effect is expected. Effect on mapping: `mapped()` now looks up `<module>::f` for recursive helpers instead of `<module>::rec`, so they can map to Rust units and no longer collapse into one trusted `rec` name.

Tests (src/fstar.rs): `let_rec_declarations_are_named_after_the_function` uses literal text copied from `projects/bertie-der/work/ws/bertie/proofs/fstar/extraction/Bertie.Der.fst` (be_value_prefix, pow256, skip_zeros, pow256_is_pow2 with their pragmas, and a plain `let`); `mutually_recursive_groups_name_every_member` covers `let rec ... and ...`, a type group and a stray `and`. cargo test --frozen: 83 passed; clippy -D warnings clean (logs/v1.7.2/m2-*.log).

Rerun: `cargo test --frozen > logs/v1.7.2/m2-test.log 2>&1; tail -n 30 logs/v1.7.2/m2-test.log`

## 2026-11-03 v1.7.2 M3 (Claude Code)

Report step only, no extraction or typecheck, on copies of both v1.7.1 trees (`dev/v172/prepare.sh` copies root, check-target, fresh, libs, proofs and the existing typecheck log + receipt into `.tmp/v1.7.2/<tree>`; `runs/v1.7.1` is not modified). New tool = `git archive HEAD` at cd7fc93 (src tree hash in `.tmp/v1.7.2/tool-source.src-tree`) built in the v1.7.1 Docker image (offline, `--locked`, 1.98.0): sha256 01311d9e11f3fdcaadb964ae27000f28685e8811feec6cab7da868488080b7b8 (v1.7.1 tool was dbebe2f1587fe235...). Docker was started only after `pgrep -f dudley-rerun-m5` was empty (checked before each step; no F* run, no container for F*).

Control: the v1.7.1 binary on the same copies reproduces the v1.7.1 `report.json` exactly after path normalisation (0 changed leaves, both trees) and the v1.7.1 `report.log` byte-for-byte for upstream. So every difference below is the tool change, not the environment. (v1.7.1 reports were path-sanitised to `<repo>`; `dev/v172/compare.py` maps the repo root and `.tmp/v1.7.2` to the same prefix.)

Receipts: the receipt binds file hashes and the log hash, not the tool binary (report line "binary sha256: n/a" is the measured crate's binary). Nothing in a receipt references the formal-coverage binary, so no receipt was edited or regenerated; the copied log and receipt are byte-identical and both are accepted by the new tool (`accepted: true`).

Changes, upstream (shipped is the same pattern, +1 unit each since shipped has one more Bertie unit; 72 changed leaves per tree, `dev/v172/m3-diff-{upstream,shipped}.txt`):
- Escape kinds: 6 existing escapes in `libs/` (`--max_fuel 0` x3, `--z3version 4.13.3`, `--admit_smt_queries true` x2) now say which option. Count unchanged (2,923 escapes; 6 option escapes), same files and lines. No `--split_queries` appears anywhere in either extraction or `libs/`, so the whitelist addition changes nothing here.
- `let rec` naming: 15 definitions named `<Module>.rec` now carry their real names (e.g. `Rust_primitives.Hax.Folds.fold_range`, `Bertie.Tls13formats.find_key_share`); definition count unchanged (2,837 upstream / 2,841 shipped), `rec`-named 15 -> 0.
- Because the `.fsti` `val`s for four Bertie functions now find their `let rec` body in the `.fst`, they are no longer "interface-only val" trusted items: `trusted_items` 2,541 -> 2,536 (-5), `trusted_sloc` 13,954 -> 13,911 (-43), definitions `trusted` 2,494 -> 2,489, `proven-extracted` 155 -> 160 (upstream).
  - `bertie::tls13record::padlen` (10 SLoC): `.fst` has no hazard, functional postcondition (`out <=. n`, with `decreases`): trusted -> **proven-extracted**, credited units 50 -> 51. First-party security proven-extracted 1,068 -> 1,078 (19.39% -> 19.57%; shipped 1,081 -> 1,091).
  - `find_key_share` (12), `check_server_extensions` (10), `check_extensions_slice` (11): their bodies are in `Bertie.Tls13formats.fst`, which carries the file-scope hazard (`assume`, `--admit_smt_queries true`), so the `.fst` definitions are `hazard` and the units move trusted -> **unverified** (not credited). trusted 2,407 -> 2,364 (-43 = 12+11+10+10), unverified 1,351 -> 1,384 (+33). This is the correct direction of the let-rec fix in both ways: padlen earns credit, the three hazard-region functions do not.
  - `Handshake_data.rec` (`impl_HandshakeData__find_handshake_message`, no Rust unit): interface `trusted` -> `unmapped`, 0 SLoC.
- Every number that changed is accounted for above; nothing unexplained, so no finding.

Observation, reported not changed (pre-existing, not part of v1.7.2): a `.fsti` definition is classified by its own file's hazards only, so the three Tls13formats `.fsti` rows read `proven-extracted` while their implementation is `hazard` and the unit is uncredited. The units, summary and gate numbers are right; only the per-definition table can mislead for interface rows. Same behaviour already applies to every non-recursive function in a hazard `.fst`.

Rerun (everything above, ~5 min): `bash dev/v172/run-m3.sh` (prints exit codes and changed-leaf counts: 0 for control, 72 for new, both trees); reads: `tail -n 30 logs/v1.7.2/m3-*.log`.

## v1.7.2 M4 — bertie-der re-measure (report only) — 2026-11-03

Same pipeline as M3 (`dev/v172/prepare.sh`, `docker.sh`, `report.sh`, `compare.py`), adding a third tree, `fixed` (bertie-der `fix/ecdsa-der` f694480), copied from the v1.7.1 M5 evidence. No extraction, no F* run: the existing typecheck log and receipt are copied byte-for-byte; receipts do not bind the tool binary and none was edited. Docker started only with `pgrep -f dudley-rerun-m5` empty.

Control: the v1.7.1 binary on the copied `fixed` inputs reproduces the v1.7.1 `report.json` exactly (0 changed leaves after path normalisation). New vs control: 211 changed leaves, written to `projects/bertie-der/evidence/m5-v1.7.2/diff-fixed-v1.7.1-vs-v1.7.2.txt`; all attributed to the two v1.7.2 changes:
- `--split_queries always` (3 pragmas in `Bertie.Der.fst`) no longer makes the whole module `hazard`: 32 bodies become 29 proven-extracted and 3 unmapped (hax appends `_` to `two_pow_256`, `be_value_prefix_upper_128`, `be_value_prefix_lower_128`; reported, not fixed).
- `let rec` naming: 26 definitions renamed in this tree (11 in `Bertie.Der`), same four non-`der` effects as upstream (`padlen` credited; three `Tls13formats` functions trusted -> unverified).
- 6 option escapes now name the option (v1.7.1 reported 9 generic ones, 3 were the `Bertie.Der` pragmas).
Nothing unexplained, so no finding.

Result: proven-extracted 1,068 -> 1,557 SLoC of 5,973 (17.88% -> 26.07%), credited units 50 -> 80 (20 functional). Expectation (`der` credited proven-extracted with functional postconditions) holds, with the qualifications in `SUMMARY.md` (only 120 of 479 credited `der` SLoC are the encode/decode path; `self_consistency_heuristic` false for the four key functions).

Rerun (~10 min): `bash dev/v172/run-m3.sh && bash dev/v172/run-m4.sh`; reads: `tail -n 30 logs/v1.7.2/m4-*.log`. Evidence: `projects/bertie-der/evidence/m5-v1.7.2/` (SUMMARY.md, der-units.md, numbers-*.json, diffs, report-fixed-v1.7.2.{json,md}).

## v1.8 — 2026-11-21

- Started from clean main, one existing local commit ahead of origin. Read authoritative plan and required source files. No memory tools available (discovery found neither search nor diary tool); local notes preserve evidence. All builds/replays write under logs/v1.8 or target/v18. Other checkouts stay read-only; replay sources will be copied under target/v18. Existing evidence::escapes detects assume identifiers, including qualified hax calls; retain that treatment unchanged.

- 2026-11-21T20:01:12.516069-05:00 M1 complete: separate extracted denominator field; proven + extracted only, bounded unchanged. Bertie baseline/candidate accept same receipt at f646099, all 469 units byte-identical; denominator 0 -> 824; ratio n/a -> 0. Existing Verus arithmetic assertions unchanged. Passed cargo test (89 pass, 1 existing ignored performance test), clippy all targets -D warnings, fmt --check, release build, diff --check. No verifier execution or independent acceptance. Rerun: `cargo test > logs/v1.8/m1-test.log 2>&1`; `cargo clippy --all-targets -- -D warnings > logs/v1.8/m1-clippy.log 2>&1`; `cargo fmt --check > logs/v1.8/m1-fmt.log 2>&1`; `target/v18/m1 report target/v18/bertie --config target/v18/bertie/formal-coverage.toml --fstar-log target/v18/bertie/target/ci-logs/fstar/fstar.log --json target/v18/bertie-m1.json --markdown target/v18/bertie-m1.md > logs/v1.8/bertie-m1.log 2>&1`; `python3 dev/v18/check-m1.py > logs/v1.8/m1-acceptance.log 2>&1`. Baseline binary preserved at target/v18/baseline from pre-edit main. Replay sources copied with rsync excluding .git/target; receipt directory copied byte-for-byte.

- 2026-11-21T20:04:56.738653-05:00 M2 design: closed suffix whitelist in src/hax.rs; hax_lib/hax and lexically scoped `use hax_lib as NAME` spellings. Explicit fstar variants include before/after/replace/replace_body/options/expr/prop/unsafe_expr; int/prop helpers are exact named paths, not namespace prefixes (reviewed cached hax-lib 0.4.2 source). Unknown subpaths remain runtime and are listed canonically as hax_lib paths. Entire cfg_attr wrappers move only when every applied attribute is whitelisted hax; standalone helpers/macros own their argument tokens and optional trailing semicolon; shared runtime lines stay runtime. Doc tokens use existing v1.7.3 exclusion. F* annotations are a subset of inline_proof_sloc (never added twice); Verus/Hax ownership uses a set union for mixed dialect sources. Assume escape detection and all evidence acceptance/status code remain unchanged. Separate independent lexical scanner under dev/v18/annotations.py retains per-unit line lists and size deltas.

- 2026-11-21T20:07:44.465549-05:00 M2 accepted locally: independent scanner exact 350 security / 350 all-first-party annotation lines; all 101 changed unit sizes are precisely those line moves; zero tier changes. Runtime-mode report retains all 469 baseline sizes/statuses and counts 0 annotation numerator. Separate denominator 696 (824 minus 128 annotations on extracted units), runtime security 5,468, ratio 350/696 = 0.5028735632183908. Unknown distinct paths are reported (including ProVerif and unapproved fstar::verification_status), no prefix heuristics. Passed full cargo test, clippy --all-targets -D warnings, fmt --check, release build, diff --check. The first scanner invocation ran before report completion and failed with missing output file; rerun after completion passes. Rerun scanner: `python3 dev/v18/annotations.py target/v18/bertie target/v18/bertie-before.json target/v18/bertie-m2.json target/v18/annotations.json > logs/v1.8/m2-independent.log 2>&1`. Replay: replace m1 with m2 in M1's report command; runtime replay adds `--ghost-lines runtime` and writes bertie-m2-runtime outputs. Checks: same M1 commands with m2 log names. Exact per-unit line evidence and changed-size records: target/v18/annotations.json (M4 will publish every changed size). No new proofs or independent acceptance.

- 2026-11-21T20:12:06.186091-05:00 M3 decisions: globs resolve within workspace root, unmatched paths are errors even without receipts; duplicates within each input class deduplicate. Models override file/patch proof classification. Strict module eligibility uses accepted receipt success for the implementation, hashed sibling source without hazard/admission/lax/unsupported pragma, matching module declaration, and unambiguous basename. No fresh-byte requirement for patch cost (a strictly checked handwritten edit may still be trusted for Rust credit under the unchanged v1.7 rules). Handwritten file cost additionally requires bytes matching a strictly checked file and excludes every fresh-extraction basename, even patch-altered extraction. Configured patch measurement depends on target verification, as specified; no additional patch-hash prerequisite is imposed. External proof/model contributions map exact lowercase module paths to Rust scope; unmapped new lemmas/models use the root crate's unattributed row and conservatively security-relevant scope, so they do not disappear from totals. Patch hunk line numbers identify each exclusion. Context lines are used only to track comments and never counted. Accepted receipt grammar, definitions, tiers and thresholds are untouched.

- 2026-11-21T20:14:10.251148-05:00 M3 accepted locally: independent count finds 1,322 raw added nonblank/noncomment patch lines over 8 exact module names, 105 hunks. All 105 target legacy Bertie.* modules absent from accepted receipt (Bertie_tls.*); eligible count is exactly 0 for every target module. No module renaming or tier inference. Models = 18 SLoC trusted assumptions, handwritten files = 0 (config lists none), ratio unchanged from M2 at 350/696. All M2 units identical in M3; same receipt accepted. Optional proof config is also supported in schema 2 and preserved by migrate-config. Full tests, clippy all targets -D warnings, fmt --check, release build, diff --check pass; no new proofs or independent acceptance. Rerun: `target/v18/m3 report target/v18/bertie --config target/v18/bertie-proof.toml --fstar-log target/v18/bertie/target/ci-logs/fstar/fstar.log --json target/v18/bertie-m3.json --markdown target/v18/bertie-m3.md > logs/v1.8/bertie-m3.log 2>&1`; `python3 dev/v18/patches.py target/v18/bertie target/v18/bertie-m3.json target/v18/patches.json > logs/v1.8/m3-independent.log 2>&1`. Config copied from Bertie into target/v18/bertie-proof.toml, appending exactly the plan's [fstar.proof] example; range remains 5–15. Checks: M1 commands with m3 log names. Schema-2 support/migration added after the measurement; final M4 replays will use the final binary.

- 2026-11-21T20:19:01.470211-05:00 M4: report schema 4 chosen because default hax runtime sizes and ratio denominator change; config remains schema 2/3, existing cross-schema gate acknowledgement preserved. First paired audit passes: every old scratch-server/Vest field identical except schema, both ghost modes; Bertie 469 statuses identical, all changes exactly 350 hax lines over 101 units; six static fixtures retain all statuses, only hax fixture round_trip loses its one annotation line. Final review also added a negative payload test: unrecognized attributes/macros (including ProVerif/SSProve) retain runtime ownership even when their payload contains whitelisted-looking helper tokens. This follows Verus's existing unknown-macro policy and closes a measurement false-positive; no tier/evidence code changes. Rebuilding and repeating final replays on this exact source before marking ready.

- 2026-11-21T20:20:27.613882-05:00 Final-review check initially failed `mixed_verus_and_hax_lines_are_owned_once`: treating every unrecognized macro as opaque also hid hax annotations within the known verus! grammar. Fixed the guard to retain explicit verus! traversal; arbitrary/ProVerif/SSProve payloads stay runtime. This is a corrected implementation regression, not a tier/receipt-policy change. Re-running full checks and paired reports before acceptance; no failed result will be marked ready.

- 2026-11-21T20:23:15.704873-05:00 Exact Bertie preparation (read-only source checkout): `mkdir -p target/v18/bertie logs/v1.8`; `rsync -a --exclude .git --exclude target ~/src/bertie-deps/ target/v18/bertie/ > logs/v1.8/copy.log 2>&1`; `mkdir -p target/v18/bertie/target/ci-logs`; `cp -R ~/src/bertie-deps/target/ci-logs/fstar target/v18/bertie/target/ci-logs/`. HEAD was f646099cee002c1d998b0e8c160886ef838f4f69. Final `GIT_OPTIONAL_LOCKS=0 git -C ~/src/bertie-deps status --short` returns empty; no external checkout modified. Reproduction drivers: `python3 dev/v18/replay.py bertie > logs/v1.8/m4-bertie.log 2>&1`; `python3 dev/v18/replay.py verus > logs/v1.8/m4-verus.log 2>&1`; `python3 dev/v18/replay.py fixtures > logs/v1.8/m4-fixtures.log 2>&1`. All raw report/build logs stay under target/v18 or logs/v1.8. Baseline/candidate binary hashes and exact independent-scanner rerun commands are emitted in dev/v18/compare.md. No host installs or fresh verifier runs.

- 2026-11-21T20:24:07.820793-05:00 M4 final acceptance PASS on final binary: Bertie same 469 tiers and accepted credit membership; exactly 350 annotation SLoC over 101 changed unit sizes, security runtime 5,818 -> 5,468, extracted denominator 824 -> 696, ratio n/a -> 0.5028735632183908. Runtime mode preserves baseline sizes/statuses; ratio 0 with extracted denominator 824. Patches: 105 excluded hunks, 1,322 independently counted raw added code lines over 8 absent legacy modules, eligible count 0 per module. Models 18, files 0. Scratch-server and Vest: every old report field identical except schema in both modes, including all unit sizes, tiers, ratios, trusted/escape figures and receipt scope. Scratch ratios separate/runtime 11.053811659192824 / 7.3478260869565215; Vest 14.755847119224187 / 8.192039106145252. Six static fixture replays retain every tier; hax round_trip moves exactly one annotation line, other five fixtures' old fields are identical except schema. No HONEST-FINDING.

- 2026-11-21T20:24:07.820807-05:00 Final checks: cargo test 139 passed, 0 failed, 1 existing ignored release-performance test; cargo clippy --all-targets -- -D warnings, cargo fmt --check, release build, --version (1.8.0), Python syntax and git diff --check all pass. The temporary mixed-dialect regression documented above is fixed; no outstanding failure. Final independent commands: `python3 dev/v18/annotations.py target/v18/bertie target/v18/bertie-before.json target/v18/bertie-after.json target/v18/annotations-final.json > logs/v1.8/m4-annotations.log 2>&1`; `python3 dev/v18/patches.py target/v18/bertie target/v18/bertie-after.json target/v18/patches-final.json > logs/v1.8/m4-patches.log 2>&1`; `python3 dev/v18/compare.py > logs/v1.8/m4-compare.log 2>&1`. Exact build/test/replay commands, source pins, artifact hashes, status census and every size change are in dev/v18/compare.md. Local validation only: independent acceptance remains Dudley's; fresh F*/Verus runs and ignored performance acceptance were not run. No external checkout writes, host installs, push, tag, release bundle or messages. V1.8-READY recorded; committing M4 on main with accurate Codex (GPT-6) assistance trailer, then stopping.

## v1.8.1 — 2026-11-21

- 2026-11-21 M1 start: clean main at e74b116. Authoritative v1.8.1 and v1.8 plans and required sources read. Memory search/diary tools unavailable in this session; tool discovery returned no matches. Preserve existing function-only inventory: const/struct/use do not introduce units; cfg on enclosing items changes descendant function categories. Out-of-line module attributes propagate too. Scope rule: existing src/fstar.rs::inventory_rust_trust identifies hax Rust sources with `source.contains("hax_lib")`; apply that existing marker at first-party crate scope (any inventoried source file belonging to that crate), so unannotated cfg(hax) sibling modules qualify and non-hax crates remain unchanged. No new manifest/config/evidence heuristic. Shared cfg implication implementation parameterized by atom, retaining existing test algebra exactly. Credited extraction-only units become verified; uncredited keep status, including tested; validator permits existing runtime statuses only for these flagged proof units. Schema remains 4; additive component fields planned. Baseline archive e74b116 under target/v181; retained v1.8 inputs under target/v18 remain read-only. No fresh verifier execution.

- 2026-11-21T20:53:11.121873-05:00 M1 review: independent source scan also finds four helpers inside Bertie's `#[cfg(all(test, hax))] mod tests`. Rule 1 explicitly covers any enclosing item and both ghost modes, so they become proof-code with their unchanged original unverified status and size; 18 runtime functions also move. This applies rule 1 to existing test units, rather than silently excluding them. Initial replay exposed a local implementation bug (the tested-name heuristic reclassified these four as tested); fixed it to preserve preexisting test-category status in compiled-files mode. Added a regression. Initial scanner launch before replay finished reported missing output; rerun after completion. These corrected development failures are not accepted results. No hazard observed.

- 2026-11-21T20:55:54.103940-05:00 M1 implementation review: crate marker is recorded while inventory reads each Cargo package, including marker-only root files with no functions; test covers a sibling module. A separate internal flag carries out-of-line cfg scope so bare inventory + evidence APIs cannot accidentally emit verified runtime units. No Verus cfg scope changes. A redundant concurrent replay was killed (exit 137); serialize remaining reports and use only successful final outputs for acceptance. Final M1 report command: `target/v181/m1 report target/v18/bertie --config target/v181/bertie-proof.toml --fstar-log target/v18/bertie/target/ci-logs/fstar/fstar.log --json target/v181/bertie-m1-accepted.json --markdown target/v181/bertie-m1-accepted.md > logs/v1.8.1/m1-bertie-accepted.log 2>&1`. Independent rerun: `python3 dev/v181/cfghax.py target/v18/bertie target/v18/bertie-after.json target/v181/bertie-m1-accepted.json target/v181/m1-scan.json > logs/v1.8.1/m1-independent.log 2>&1`. Baseline rebuilt from `git archive e74b116` at target/v181/Cargo.toml using `cargo build --release --frozen --manifest-path target/v181/Cargo.toml --target-dir target/v181/baseline-build > logs/v1.8.1/baseline-build.log 2>&1`; binary target/v181/baseline.

- 2026-11-21T20:56:40.762036-05:00 M1 accepted locally: final binary replay and independent scanner match all 22 units, 254 standalone SLoC (197 in 18 formerly runtime units, 57 in four test units). 16 credited become verified; two runtime units and four test helpers retain unverified. All other statuses/sizes unchanged. Zero proof-code hazards, same accepted receipt credit set. Exact unit list dev/v181/m1.md. Final checks pass: 146 tests, zero failed, one existing ignored performance test; clippy all targets -D warnings, fmt --check, release build, diff --check. Check reruns: `cargo test > logs/v1.8.1/m1-test-final.log 2>&1`; `cargo clippy --all-targets -- -D warnings > logs/v1.8.1/m1-clippy-final.log 2>&1`; `cargo fmt --check > logs/v1.8.1/m1-fmt-final.log 2>&1`. Build: `cargo build --release > logs/v1.8.1/m1-build-final.log 2>&1`, copy release tool to target/v181/m1, then the report/scanner commands above. Local validation only; independent acceptance and verifier execution not run. M1 commit on main, local only.

- 2026-11-21T21:00:38.917591-05:00 M2 design: cfg implication reuses M1 exact token algebra. Inline ownership parses one attributed Rust statement with syn's statement grammar; syn 3.0.9 was already locked transitively, now a direct dependency with full grammar enabled (no new package/version). This handles if/else, while with block conditions, closures, let-else, struct expressions and statement macros without guessing boundaries. Unsupported non-Rust statement grammar conservatively retains runtime ownership; existing Verus/hax annotation parsing remains intact. Two ownership passes preserve the closed annotation whitelist and union cfg/annotation proof lines before subtracting real runtime ownership. cfg(hax) inline and annotation components may overlap, but total inline is a set union. ProofCode units bypass all inline/annotation counting. New ratio fields appear at overall/crate/module/both-mode scopes; standalone remains in both modes, inline component is zero in runtime mode. Unit raw inline component retains potential separate-mode cost, like ghost_sloc. Development test expectation initially counted a four-line let statement as five; corrected the hand count to 10 inline / 15 total. No accepted failure.

- 2026-11-21T21:01:59.901426-05:00 M2 accepted locally: independent scanner matches 22 standalone units / 254 SLoC and 57 inline cfg(hax) lines exactly, including per-unit source lines. 13 cfg lines overlap existing annotations; 44 additional runtime lines move. Annotations in runtime units = 268 (82 are now standalone proof), total inline = 312, proof = 566, extracted runtime = 549, runtime security = 5,309, ratio = 1.0309653916211294. No new status/size discrepancy or proof hazard. Tests pass (149 passed, zero failed, one existing ignored performance test), clippy all targets -D warnings, fmt --check, release build, Python syntax and diff --check pass. Rerun: `cargo test > logs/v1.8.1/m2-test.log 2>&1`; `cargo clippy --all-targets -- -D warnings > logs/v1.8.1/m2-clippy.log 2>&1`; `cargo fmt --check > logs/v1.8.1/m2-fmt.log 2>&1`; `cargo build --release > logs/v1.8.1/m2-build.log 2>&1`; copy release tool to target/v181/m2; same M1 report command with m2 output names; `python3 dev/v181/cfghax.py target/v18/bertie target/v18/bertie-after.json target/v181/bertie-m2.json target/v181/m2-scan.json --inline > logs/v1.8.1/m2-independent.log 2>&1`. Both-mode arithmetic, unchanged runtime sizes and rule-3 annotation exclusion covered by Rust tests; paired runtime project replay is M3. Exact inline row list dev/v181/m2.md. Local validation only, no independent acceptance or new verifier execution.

- 2026-11-21T21:03:58.653373-05:00 M3 start: read-only Bertie HEAD confirmed f646099cee002c1d998b0e8c160886ef838f4f69, status clean; copied anew to target/v181/bertie using `mkdir -p target/v181/bertie; rsync -a --exclude .git --exclude target ~/src/bertie-deps/ target/v181/bertie/ > logs/v1.8.1/m3-copy.log 2>&1; mkdir -p target/v181/bertie/target/ci-logs; cp -R ~/src/bertie-deps/target/ci-logs/fstar target/v181/bertie/target/ci-logs/`. Temp configs append the exact v1.8 proof section; second config differs only by patches=[]. Both baseline/candidate use proof config (v1.8.0 supports it), identical sources and receipt, compiled-files mode, 5–15 range. Driver dev/v181/replay.py mirrors v1.8 M4 and additionally runs both ghost modes for every fixture and no-patches Bertie. v1.8.0 baseline rebuilt from e74b116; candidate metadata 1.8.1. Schema stays 4: two requested additive ratio component fields; every preexisting control field must be identical and the two new fields zero. Patches=[] removes exclusion metadata; numeric/unit/evidence figures must be identical. No changes to Bertie, external checkouts, evidence/receipt rules, tiers outside rule 5 or thresholds.

- 2026-11-21T21:10:31.591203-05:00 M3 review: a runtime parent unit can span a nested cfg(hax) proof function. Added a regression and excluded annotations owned by those nested standalone units from the parent's fstar_annotation_sloc (rule 3); existing overlapping unit-span SLoC convention is retained. This is limited to the new cfg(hax) proof units, preserving existing Verus figures. Rebuild and rerun every candidate report on final source; baseline reports remain unchanged inputs/e74b116 binary. Driver supports --candidate-only for that exact rerun. First audit draft forgot dependency SLoC in the root combined counter and reported a false mismatch; corrected against classify.rs's existing combined definition, and all Bertie root/summary/unit checks pass. Actual gates are unchanged failures: below 5–15 ratio and unattributed file-scope hazard; neither is newly tripped, proof-code hazard count stays zero. gate audit uses the repository lockfile and checks baseline/no-new-escape comparisons too.

- 2026-11-21T21:14:02.570825-05:00 Final status review narrowed promotion to units that were runtime before cfg(hax) classification. Record original category in an internal, nonserialized flag instead of reconstructing it from test_code/size-mode; the same flag guards tested-name and F* promotion. This also prevents an already-proof Verus/Kani unit in a mixed hax crate from acquiring tested status or new F* credit. Added regression for a cfg(hax) Verus proof fn referenced by a test; no Bertie/control figure changes expected. Rebuild, required checks, and repeat candidate reports on the final binary before readiness.

- 2026-11-21T21:16:04.134474-05:00 Extended the original-category guard through Verus evidence as well: cfg reclassification must neither make an uncontracted Verus runtime fn eligible nor turn its original proven status into verified. A synthetic mixed hax/Verus receipt test asserts contracted runtime → proven, uncontracted runtime → unverified, preexisting proof fn → verified, all with unchanged eligibility. Only accepted F* credit on formerly runtime cfg(hax) units uses rule-5 verified promotion. No receipt grammar/acceptance or non-hax Verus policy change.

- 2026-11-21T21:22:47.934547-05:00 M3 FINAL accepted locally on final binary. Paired audit PASS: 22 cfg(hax) units / 254 standalone SLoC (18 formerly runtime functions / 197 full-source SLoC plus four test helpers / 57 SLoC); 16 credited become verified, six retain unverified. Every other status/size is unchanged except the five rule-2 runtime functions. Independent source count: 57 cfg inline lines, 13 annotation overlaps, 44 additional runtime lines separated; annotations 268, inline 312, total proof 566. Separate extracted/runtime: 549/5309, ratio 1.0309653916211294. Runtime mode: 647/5621, proof 254, ratio 0.39258114374034003; every unit size identical to baseline. Zero proof-code hazards. patches=[] preserves every unit, evidence and numeric figure in both modes; only zero-eligible patch inputs/exclusions disappear. Independent patch audit matches 105 excluded hunks, 1322 raw code additions, 8 modules, zero eligible proof lines. Models 18, files/patch proof 0. Every preexisting scratch-server, Vest and six fixture JSON field is identical in both modes, including schema 4; added ratio fields zero. Control Markdown differs only by requested zero-component columns. Full moved-unit/size/component tables and hashes: dev/v181/compare.md. No HONEST-FINDING.

- 2026-11-21T21:22:47.934547-05:00 Final checks PASS: cargo test 152 passed / zero failed / one existing ignored performance test; clippy all targets -D warnings, fmt --check, release build/version 1.8.1, Python/shell syntax and diff checks. Gate audit PASS means unchanged failure reasons: Bertie still fails below the unchanged 5-15 range and for its existing unattributed file-scope hazard. No new gate, baseline-drop or escape failure. No outstanding development failure. No fresh F*/Verus execution, ignored release performance run or independent acceptance. Original bertie-deps remains clean (logs/v1.8.1/m3-original-status.log). No external checkout writes, host installs, push, tag, bundle or messages.

- 2026-11-21T21:22:47.934547-05:00 Exact final reruns (same e74b116 baseline reports and copied inputs):
  python3 dev/v181/replay.py bertie --candidate-only > logs/v1.8.1/m3-final-bertie.log 2>&1
  python3 dev/v181/replay.py verus --candidate-only > logs/v1.8.1/m3-final-verus.log 2>&1
  python3 dev/v181/replay.py fixtures --candidate-only > logs/v1.8.1/m3-final-fixtures.log 2>&1
  bash dev/v181/gates.sh > logs/v1.8.1/m3-final-gates.log 2>&1
  python3 dev/v18/patches.py target/v181/bertie target/v181/bertie-separate-after.json target/v181/patches.json > logs/v1.8.1/m3-patches.log 2>&1
  python3 dev/v181/compare.py > logs/v1.8.1/m3-compare.log 2>&1
  cargo test > logs/v1.8.1/m3-test.log 2>&1
  cargo clippy --all-targets -- -D warnings > logs/v1.8.1/m3-clippy.log 2>&1
  cargo fmt --check > logs/v1.8.1/m3-fmt.log 2>&1
  cargo build --release --frozen > logs/v1.8.1/m3-build.log 2>&1
  cp target/release/formal-coverage target/v181/candidate
  Baseline setup: mkdir -p target/v181 logs/v1.8.1; git archive e74b116 | tar -x -C target/v181; cargo build --release --frozen --manifest-path target/v181/Cargo.toml --target-dir target/v181/baseline-build > logs/v1.8.1/baseline-build.log 2>&1; cp target/v181/baseline-build/release/formal-coverage target/v181/baseline. Initial paired runs use the same three replay.py commands without --candidate-only. Bertie replay regenerates both exact temporary configs. compare.py calls the independent scanner in both modes, retaining target/v181/independent-separate.json and independent-runtime.json. Required source-copy commands are in M3 start above. V1.8.1-READY recorded; committing M3 on main locally, then stopping. Independent acceptance remains with Dudley.

## v1.8.1 acceptance fix — 2026-11-21T21:25:09.605719-05:00

- Andrew/Dudley's acceptance correction supersedes the M1–M3 interpretation above: existing test classification takes precedence over cfg(hax). One category guard in src/hax.rs preserves test units before standalone reclassification; the existing runtime-only inline loop then excludes them. Whole-crate's existing classification policy is unchanged. Regression covers combined test/hax cfg, nested cfg(test) + cfg(hax), and cfg(hax) inside a test fn in both ghost modes. Initial regression asserted enclosing module lines as unit SLoC; corrected the explicit expected counts to function spans (1, 1, 4). Independent scanner now discovers test scopes with cfg algebra and test attributes and excludes them. Memory tools unavailable (no matching tools); no external diary write because this task forbids writes outside the repository. Reuse retained copies/baseline under target/v181; no external checkout access needed. Final replay/check results and exact commands follow.

- 2026-11-21T21:29:45.748117-05:00 Acceptance fix verified locally: independent scanner and paired comparison PASS in both ghost modes: 18 standalone proof units / 197 SLoC; 16 verified, two unverified, zero proof-code hazards. Four bertie_tls::der::tests helpers remain test/unverified at their v1.8.0 sizes 6, 13, 29, 9 (57 total); comparison now asserts exact equality for every preexisting test unit. Separate: 312 inline / 509 total proof, 549 extracted / 5309 runtime SLoC, ratio 0.9271402550091075. Runtime: 197 proof / 647 extracted / 5621 runtime SLoC, ratio 0.3044822256568779. Independent inline count remains 57 with 13 annotation overlaps. patches=[] preserves every numeric/unit/evidence figure. Scratch-server, Vest and all six fixtures preserve every preexisting report field and Markdown figure in both modes. Gate audit PASS means unchanged existing failures (below 5–15 range and unattributed file-scope hazard), no new failure or proof-code hazard. docs/v1.8.md and regenerated dev/v181/compare.md reflect corrected figures; M1–M3 notes/tables are historical and their test-as-proof interpretation is superseded by this fix. No HONEST-FINDING.

- Required checks PASS: cargo test (152 passed, zero failed, one existing ignored performance test), cargo clippy --all-targets -- -D warnings, cargo fmt --check, frozen release build, Python syntax/scanner regression shapes, git diff --check. No fresh verifier run or independent acceptance performed; ignored performance test remains unrun. No writes outside this repository, push, tag, release or external messages. Exact successful reruns:

```sh
cargo test > logs/v1.8.1/fix-test.log 2>&1
cargo clippy --all-targets -- -D warnings > logs/v1.8.1/fix-clippy.log 2>&1
cargo fmt --check > logs/v1.8.1/fix-fmt.log 2>&1
cargo build --release --frozen > logs/v1.8.1/fix-build.log 2>&1
cp target/release/formal-coverage target/v181/candidate
python3 dev/v181/replay.py bertie --candidate-only > logs/v1.8.1/fix-replay-bertie.log 2>&1
python3 dev/v181/replay.py verus --candidate-only > logs/v1.8.1/fix-replay-verus.log 2>&1
python3 dev/v181/replay.py fixtures --candidate-only > logs/v1.8.1/fix-replay-fixtures.log 2>&1
bash dev/v181/gates.sh > logs/v1.8.1/fix-gates.log 2>&1
python3 dev/v18/patches.py target/v181/bertie target/v181/bertie-separate-after.json target/v181/patches.json > logs/v1.8.1/fix-patches.log 2>&1
python3 dev/v181/compare.py > logs/v1.8.1/fix-compare.log 2>&1
python3 -m py_compile dev/v181/cfghax.py dev/v181/compare.py > logs/v1.8.1/fix-python.log 2>&1
git diff --check > logs/v1.8.1/fix-diff.log 2>&1
```

Retained v1.8.0 baseline and source copies reused without changes; compare.md records final artifact hashes. V1.8.1-FIX-READY recorded; one local commit on main with Assisted-by: Codex (GPT-6), then stop. Independent acceptance remains Dudley's.

## v1.8.2

- 2026-11-22T22:14:11.598584-05:00 Start: main clean, one existing local commit ahead of origin. Plan read fully. Baseline 7a60142 archived to target/v182/baseline-src; Bertie 9212e97 archived to target/v182/bertie. No external checkout mutation. Memory search/diary tools unavailable (discovery found no matching tools). Use separate non_fstar_trust collection so existing trusted_items meaning is preserved. Baseline first, before code changes. Exact setup: `git archive 7a60142 | tar -x -C target/v182/baseline-src`; `git -C ~/src/bertie-der/bertie archive 9212e97 | tar -x -C target/v182/bertie`; `cargo build --release --frozen --manifest-path target/v182/baseline-src/Cargo.toml --target-dir target/v182/baseline-build > logs/v1.8.2/baseline-build.log 2>&1`.

- 2026-11-22T22:16:09.000332-05:00 Baseline preparation: CI artifact contains only logs/receipt, not receipt-hashed fresh/ and libs/ inputs. Preliminary report rejects it (missing files), so this is not a valid replay comparison. Running required fresh verifier now, before classifier edits, to supply complete inputs. Archive has no Git index: initialized only target/v182/bertie with `git init -b main; git add .` (no commit) for verify-fstar.py git ls-files. Correct invocation from that copy: `BERTIE_DOCKER_TOOLS=~/src/bertie-toolchain python3 scripts/verify-fstar.py > ~/src/formal-coverage/logs/v1.8.2/verify-fstar.log 2>&1`. Two preliminary shell setup commands used root-relative paths from the copy and failed; corrected cwd-relative commands. No external files mutated. Baseline report rerun command from copy: `~/src/formal-coverage/target/v182/baseline report . --fstar-log target/ci-logs/fstar/fstar.log --json ~/src/formal-coverage/target/v182/baseline-ci-replay.json --markdown ~/src/formal-coverage/target/v182/baseline-ci-replay.md > ~/src/formal-coverage/logs/v1.8.2/baseline-ci-replay.log 2>&1`; comparison: `python3 dev/v182/baseline.py > logs/v1.8.2/baseline-comparison.log 2>&1`.

- 2026-11-22T22:20:43.330946-05:00 Baseline PASS before classifier edits: 465/465 CI unit statuses identical, receipt accepted. Reconstructed missing artifact inputs by copying verifier's fresh extraction and libraries into target/v182/baseline-evidence beside original CI logs/receipt; the unmodified CI receipt validated all their hashes. Setup (repo cwd): `mkdir -p target/v182/baseline-evidence`; `cp -R target/v182/ci-9212e97/fstar/. target/v182/baseline-evidence/`; `cp -R target/v182/bertie/target/ci-logs/fstar/fresh target/v182/bertie/target/ci-logs/fstar/libs target/v182/baseline-evidence/`. Report command above now uses absolute --fstar-log ~/src/formal-coverage/target/v182/baseline-evidence/fstar.log; `python3 dev/v182/baseline.py > logs/v1.8.2/baseline-comparison.log 2>&1`. Initial comparison was launched before report completed and read the preliminary rejected result; only final completed accepted result is authoritative.

- 2026-11-22T22:20:43.330961-05:00 M1 decisions: R1 recognizes the explicitly named backends proverif/coq/ssprove; unknown paths retain trust per non-negotiable 1. Backend identity takes precedence over inactive-feature category when both qualify, keeping ProverIf sites easy to audit. R2 accepts only syn-parsed plain feature name/value predicates, nonempty reason required; malformed/complex predicates retain trust unless R1 independently qualifies. Existing broad token inventory retained; exceptions are keyed by source token positions. Scope membership uses actual inherited attribute sites, replacing substring matching that could conflate different annotations. Shared attribute-site collection adds hax trust token positions, without changing escape discovery. Separate optional non_fstar_trust and fstar_extraction report fields preserve existing trusted_items semantics; omitted when empty so control report fields remain identical. Config migration retains extraction declarations. Marker-only proverif/coq/ssprove sources qualify for inventory as well as hax_lib sources. First compile failed due helper shadowing; fixed. Full tests, clippy and fmt rerun on final M1 source.

- 2026-11-22T22:21:12.104915-05:00 M1 local verification PASS: `cargo test > logs/v1.8.2/m1-test-final.log 2>&1`; `cargo clippy --all-targets -- -D warnings > logs/v1.8.2/m1-clippy-final.log 2>&1`; `cargo fmt --check > logs/v1.8.2/m1-fmt-final.log 2>&1`; `git diff --check > logs/v1.8.2/m1-diff-final.log 2>&1`. Zero test failures; existing ignored release performance test not run. Fresh verifier still running; project/control paired replay is M3. Independent acceptance not performed. Committing M1 on main locally.

- 2026-11-22T22:22:30.220226-05:00 M2: direct IDs retain precedence; fallback only on no direct match, split first __ after impl_, then require exactly one Rust unit. Empty type/method, missing/ambiguous matches and trait impl names stay unmapped. Unit tests cover crate::m::Foo::bar, duplicate/direct precedence/ambiguity; integration receipt test checks method credit, ProverIf visibility and unconditional opaque trust. Required checks PASS: `cargo test > logs/v1.8.2/m2-test.log 2>&1`; `cargo clippy --all-targets -- -D warnings > logs/v1.8.2/m2-clippy.log 2>&1`; `cargo fmt --check > logs/v1.8.2/m2-fmt.log 2>&1`; `git diff --check > logs/v1.8.2/m2-diff.log 2>&1`. Zero test failures; one existing ignored performance test. Independent acceptance not run. Committing M2 on main locally.

- 2026-11-22T22:24:00.531638-05:00 M3 start: candidate metadata bumped to 1.8.2 (Cargo.toml + Cargo.lock), README extraction config and evidence policy updated. `cargo build --release > logs/v1.8.2/m3-build.log 2>&1`; `cp target/release/formal-coverage target/v182/candidate`. Adapted paired replay driver under dev/v182, retaining existing control case inputs from repository bundles and target copies. No external checkouts are written. `python3 dev/v182/replay.py fixtures > logs/v1.8.2/m3-fixtures.log 2>&1` completed all 24 reports. `python3 dev/v182/replay.py verus > logs/v1.8.2/m3-verus.log 2>&1` running both modes and binaries for scratch-spec-lemmas/Vest. Preliminary controls.py invocation before Verus reports existed failed on missing output, no data discrepancy; rerun only after replay completes. Fresh verifier now seven checks exited zero; no failed module reported yet. Original Bertie config saved at target/v182/baseline-bertie.toml; driver writes extraction declaration to copied config for after runs only.

- 2026-11-22T22:27:18.763180-05:00 M3 fresh verifier PASS, exit 0: all 12 requested checks (11 implementation modules + one interface-only check) exit 0. Full output retained at logs/v1.8.2/verify-fstar.log and copied Bertie target/ci-logs/fstar; original CI artifact unchanged. Paired control audit PASS after replay completion: exact JSON and Markdown equality for scratch-spec-lemmas, Vest and all six static fixtures in both ghost modes (16 paired cases). `python3 dev/v182/controls.py > logs/v1.8.2/m3-controls.log 2>&1`. Final checks PASS so far: `cargo test > logs/v1.8.2/m3-test.log 2>&1` (zero failures, one existing ignored performance test); `cargo clippy --all-targets -- -D warnings > logs/v1.8.2/m3-clippy.log 2>&1`; `cargo fmt --check > logs/v1.8.2/m3-fmt.log 2>&1`; `python3 -m py_compile dev/v182/baseline.py dev/v182/replay.py dev/v182/controls.py dev/v182/compare.py > logs/v1.8.2/m3-python.log 2>&1`; `git diff --check > logs/v1.8.2/m3-diff.log 2>&1`; `target/v182/candidate --version > logs/v1.8.2/m3-version.log` (1.8.2). Bertie paired reports now running: `python3 dev/v182/replay.py bertie > logs/v1.8.2/m3-bertie.log 2>&1`. Independent acceptance and fresh Verus execution not performed.

- 2026-11-22T22:31:33.900842-05:00 **HONEST-FINDING — STOP.** Bertie gate tripped. After all four paired Bertie reports completed successfully, `python3 dev/v182/compare.py > logs/v1.8.2/m3-compare.log 2>&1` passed: fresh-log v1.8.1 baseline matches all 465 CI unit statuses in both modes; every changed status is explained by R1/R2/R4; no unit category/size or control figure changed. Full review table is dev/v182/compare.md. Then ran the ordinary public gate with explicit zero coverage threshold on the saved candidate report (no ratio or hazard bypass): `target/v182/gate-build/debug/v182-gate-audit target/v182/bertie-separate-after.json target/v182/bertie-runtime-after.json > logs/v1.8.2/m3-gates.log 2>&1`. Gate returned two failures for separate mode: `first-party security proof ratio 0.47 is below the acceptance range`; `unattributed file-scope hazard can invalidate runtime proofs`. The audit asserted failures.is_empty() and panicked with HONEST-FINDING; runtime gate was not reached. Outer diagnostic shell ended with tail and returned zero, but the harness failure is explicit in the saved log; this is NOT a passing gate. The baseline artifact already records a below-range ratio and file-scope hazard; the current user stop rule has no exception for preexisting failures, so no bypass or reinterpretation was applied.

  Gate audit source: dev/v182/gate-audit.rs. Build setup under target/v182/gate-audit with a standalone workspace, local formal-coverage path ../../.. and serde_json=1; copied repository Cargo.lock, then `cargo build --offline --manifest-path target/v182/gate-audit/Cargo.toml --target-dir target/v182/gate-build > logs/v1.8.2/m3-gate-build.log 2>&1`. This gate audit deliberately fails on any returned failure, unlike the previous release's unchanged-failure audit.

  Stopping per instruction: M1 commit 62fd3cc and M2 commit 39782f8 are local on main with Assisted-by trailers. M3 remains uncommitted and unchecked in PROGRESS; no V1.8.2-READY marker. Required cargo test, clippy all targets -D warnings, fmt --check and release build passed; fresh F* checks all passed; paired controls and Bertie scope audit passed. Independent acceptance, ignored performance test, fresh Verus execution and runtime-mode gate were not run. No push, tag, release bundle, host install, email or external-checkout mutation. No further implementation or acceptance work after this finding.

- 2026-11-22T22:34:57-05:00 **Dudley: HONEST-FINDING resolved, not a regression.** The same gate audit on the v1.8.1 "before" reports returns the same two failures: separate ratio 0.64 + unattributed file-scope hazard; runtime ratio 0.22 + same hazard. v1.8.2 lowers the informational ratio (0.64→0.47, 0.22→0.17) only because proven runtime grows; the hazard is unchanged. The plan's stop rule should have said "a new gate failure"; the spec wording was the cause. Real CI path on the bertie copy with the candidate release binary: `formal-coverage report . --config formal-coverage.toml --fstar-log target/ci-logs/fstar/fstar.log` exits 0 (no ratio bypass needed); `write-coverage.py` regenerates COVERAGE.md/baseline.json (proven=1079, proven_share 20.3278%) and `scripts/check-coverage` against main's 9212e97 baseline as floor: ratchet PASS. Reran cargo test (159 passed, 0 failed), clippy -D warnings, fmt --check: all pass. Reviewed M1/M2 diffs.

## v1.8.3

- 2026-11-24T10:30:16.470613-05:00 Start on clean main, one preexisting local commit ahead of origin; plan read fully. Memory search/diary tools unavailable (no matching tools discovered); all notes remain in repo. Authoritative spec: dev/PLAN-FSTAR-VPREFIX-v1.8.3.md. Baseline v1.8.2 and Bertie c66a986 archived under target/v183, no external checkout changes. No CHANGELOG tracked.
- 2026-11-24T10:30:16.470613-05:00 Before implementation, confirmed hax naming from pinned upstream source https://github.com/cryspen/hax/blob/5ccf89dd2e996c9f88f2267eaa2a64739c4ca41a/engine/lib/concrete_ident/concrete_ident.ml (apply_policy ~449, global values ~624, locals ~645): value prefix v with SameCase suppression; uppercase names get v_. Reserved words can also force the prefix even when lowercase; locals use this policy too. Those cases are outside R1 and will not be stripped. Prefix escaping can further change names; no general demangling in this release. Downloaded source to target/v183/hax from pinned GitHub tarball.
- 2026-11-24T10:30:16.470613-05:00 CI artifact contains log/receipt but none of 37 hashed fresh extraction files. Archived Bertie also has none. Existing v182 library inputs match all 138 CI library hashes, but cannot supply fresh inputs. Thus cannot directly replay CI log yet; authorized fallback runs unchanged scripts/verify-fstar.py in the copied tree using fc-verify-fstar-amd64:v17. Will reconstruct missing inputs beside a copy of original CI receipt and validate every hash before baseline comparison. Initial relative-path setup from copy cwd failed, verifier failed before extraction (no indexed inputs); corrected by git init/add solely in target/v183/bertie and reran. No claim of successful verification yet.

Exact setup/rerun commands (repository cwd except stated):
```sh
mkdir -p target/v183/baseline-src target/v183/bertie logs/v1.8.3
git archive v1.8.2 | tar -x -C target/v183/baseline-src
git -C ~/src/bertie-tls-flake-check archive c66a986 | tar -x -C target/v183/bertie
cargo build --release --frozen --manifest-path target/v183/baseline-src/Cargo.toml --target-dir target/v183/baseline-build > logs/v1.8.3/baseline-build.log 2>&1
git -C target/v183/bertie init -b main > logs/v1.8.3/bertie-init.log 2>&1
git -C target/v183/bertie add .
(cd target/v183/bertie && BERTIE_DOCKER_TOOLS=~/src/bertie-toolchain python3 scripts/verify-fstar.py > ~/src/formal-coverage/logs/v1.8.3/verify-fstar.log 2>&1)
```

- 2026-11-24T10:33:50.538554-05:00 M1: direct lookup and v1.8.2 inherent lookup keep precedence, including ambiguity returning unmapped without fallback. R1 strips one v_ only when next byte is ASCII uppercase, including method part. Unit regressions cover empty/lower/digit/underscore/non-ASCII names, duplicates, direct precedence and existing impl precedence/ambiguity. Integration regression covers success, failed module, lax hazard, stale body, missing body, unclassified contract and Rust opaque trust. Existing impl_Foo__bar regression retained. No classification/report/evidence policy changes.
- 2026-11-24T10:33:50.538554-05:00 Baseline prerequisite PASS: reconstructed all 37 fresh and 138 library files against unchanged CI receipt, report accepts it. All 510 CI unit entries (506 distinct IDs) exactly match v1.8.2, first-party summary identical: 3635 proven-extracted / 5402 runtime security SLoC (67.29%), tested 452, unverified 1197, trusted 118. Preliminary whole-crate run used wrong size mode (structural test behavior differs); discarded in favor of CI's compiled-files mode and target. Metadata and dependency sizing remain local; paired candidate will use identical settings.
- 2026-11-24T10:33:50.538554-05:00 Validation: default cargo 1.100 full suite failed the preexisting size_modes dep-info path assumption at tests/size_modes.rs:141; isolated rerun reproduced it. New mapper/evidence tests passed. Already-installed Rust 1.97.1 uses the supported layout; full cargo test then passed (one existing ignored performance test), clippy all targets -D warnings and fmt --check passed. No host install or test/code weakening. Use RUSTUP_TOOLCHAIN=1.97.1 for release checks and hooks. Fresh F* execution still running; original CI receipt is already accepted. Independent acceptance and performance test not run. Correct hax references: function-like v policy at lines 644–645, apply_policy at 449–461; inherent item rendering at 575–578 concatenates original method, and remains unchanged.

```sh
# CI evidence reconstruction (all copied inputs were hash-checked against original receipt):
cp -R target/v183/bertie/target/ci-logs/fstar/fresh target/v183/ci-evidence/
cp -R target/v183/bertie/target/ci-logs/fstar/libs target/v183/ci-evidence/
cp target/v183/ci-c66a986/fstar/* target/v183/ci-evidence/
cp target/v183/baseline-build/release/formal-coverage target/v183/baseline
(cd target/v183/bertie && ~/src/formal-coverage/target/v183/baseline report . --target x86_64-unknown-linux-gnu --fstar-log ~/src/formal-coverage/target/v183/ci-evidence/fstar.log --json ~/src/formal-coverage/target/v183/baseline-ci-replay.json --markdown ~/src/formal-coverage/target/v183/baseline-ci-replay.md > ~/src/formal-coverage/logs/v1.8.3/baseline-ci-replay.log 2>&1)
RUSTUP_TOOLCHAIN=1.97.1 cargo test > logs/v1.8.3/m1-test-197.log 2>&1
RUSTUP_TOOLCHAIN=1.97.1 cargo clippy --all-targets -- -D warnings > logs/v1.8.3/m1-clippy-197.log 2>&1
RUSTUP_TOOLCHAIN=1.97.1 cargo fmt --check > logs/v1.8.3/m1-fmt-197.log 2>&1
git diff --check > logs/v1.8.3/m1-diff.log 2>&1
```

- 2026-11-24T10:35:01.959913-05:00 M2 start after M1 commit f94ee92. Version 1.8.3 in Cargo.toml/lock; README and evidence mapping policy updated (no tracked CHANGELOG). Replays adapted under dev/v183: same copied Bertie config/evidence for before and after, both ghost modes, compiled-files size mode and CI target; controls use existing bundled scratch-server/Vest and six copied fixtures with whole-crate settings from v182. Both binaries invoke the same installed Rust 1.97.1 environment. M1 baseline evidence check automated in dev/v183/baseline.py. The host lacks Linux std, so Bertie dependency sizes can fall back; all first-party statuses/totals match CI, and paired dependency figures must be identical. No claim of full CI third-party size reproduction. Initial fixture driver launched before candidate build completed and failed with missing binary; rerun after successful build.

```sh
RUSTUP_TOOLCHAIN=1.97.1 cargo build --release --frozen > logs/v1.8.3/m2-build.log 2>&1
cp target/release/formal-coverage target/v183/candidate
python3 dev/v183/replay.py bertie > logs/v1.8.3/m2-bertie.log 2>&1
python3 dev/v183/replay.py fixtures > logs/v1.8.3/m2-fixtures.log 2>&1
python3 dev/v183/replay.py verus > logs/v1.8.3/m2-verus.log 2>&1
python3 dev/v183/baseline.py > logs/v1.8.3/m2-baseline.log 2>&1
python3 dev/v183/controls.py > logs/v1.8.3/m2-controls.log 2>&1
```

- 2026-11-24T10:38:19.383146-05:00 Paired scope audit PASS: all 510 entries (506 distinct IDs) match CI baseline, including duplicate-ID entries via Counter comparison. Earlier commentary counted distinct IDs as units; this corrects the count. Five status changes in both modes: XPD 69, XTR 57, U8/U16/U32 5 each, total +141. Separate 3635/5402 (67.29%) → 3776/5402 (69.90%); runtime 3950/5772 (68.43%) → 4091/5772 (70.88%). Tested drops 10 and unverified drops 131 in each mode. Every unit field except those five statuses/proof scopes stays equal. Mapping/classification changes are constrained to unique R1 names; summary deltas are recomputed from units; every ratio denominator delta and ratio is checked against the changed units in each mode/crate/module. F* credited lists gain only those IDs. All remaining report fields, non-F* evidence, proof numerator, inventories, sizes, categories, trust and hazards are equal.
- 2026-11-24T10:38:19.383146-05:00 Controls PASS: scratch-spec-lemmas, Vest and six static fixtures, both ghost modes (16 pairs), exact JSON and Markdown equality. dev/v183/compare.md inventories all 62 remaining unmapped .fst definitions in both modes: apparent trait impl 54, no Rust unit 1, generated/escaped helper names 4, other (ambiguous IDs) 3. No other name mapping fix. Required M2 full cargo test PASS (161 passed, 0 failed, 1 existing ignored performance test), clippy all targets -D warnings, fmt --check, release build/version, Python syntax and git diff --check PASS. Fresh F* verification has completed seven modules successfully so far; still running. Not yet ready/committed M2.

```sh
RUSTUP_TOOLCHAIN=1.97.1 cargo test > logs/v1.8.3/m2-test.log 2>&1
RUSTUP_TOOLCHAIN=1.97.1 cargo clippy --all-targets -- -D warnings > logs/v1.8.3/m2-clippy.log 2>&1
RUSTUP_TOOLCHAIN=1.97.1 cargo fmt --check > logs/v1.8.3/m2-fmt.log 2>&1
python3 -m py_compile dev/v183/*.py > logs/v1.8.3/m2-python.log 2>&1
target/v183/candidate --version > logs/v1.8.3/m2-version.log 2>&1
git diff --check > logs/v1.8.3/m2-diff.log 2>&1
```

- 2026-11-24T10:41:19.186946-05:00 Sequence disclosure: the baseline was built from immutable v1.8.2 before R1 source edits; the successful CI replay check completed after those edits and before M1 commit. This departs from the requested baseline-before-edits order. The replay used only the tagged baseline binary and original hash-validated CI evidence, so the candidate edits could not affect its outcome. No baseline discrepancy was found.

- 2026-11-24T10:45:21.383279-05:00 Final M2 verification: unchanged copied scripts/verify-fstar.py exited 0; all 18 strict implementation modules passed under fc-verify-fstar-amd64:v17. Fresh receipt files/fresh/checked maps exactly equal original CI receipt maps; no patched model or weakened proof. Paired reports continue using the original CI log and receipt. No HONEST-FINDING. All required Rust checks passed before this commit on installed 1.97.1 (161 tests passed, 0 failed, 1 existing ignored), paired controls/full report scope/CI baseline and syntax/diff checks passed. Initial default 1.100 size-mode test failure and preliminary setup failures are recorded above; final runs are passing. No fresh Verus execution, ignored performance acceptance, or independent acceptance run. No push, tag, release bundle, host install, email or external-checkout mutation. M1 f94ee92 and final M2 commit are local on main with Assisted-by: Codex (GPT-6). Record V1.8.3-READY, commit M2 including readiness, then stop.

## 2026-11-25 — formal-coverage v1.12.0 M0

Receipt schema 1: one JSON record at receipts/<main-sha>/<module>.json, with
schema, module, main_commit, file, toolchain (fstar, z3, hax identities), command
(exact strict argv), dependencies (logical path -> SHA-256, including the root
and its interface), and log (the complete strict invocation's log slice).
Publication is append-only, main-push-only and GITHUB_TOKEN-only; no signatures
or execution attestations are claimed. New trust: the data branch is controlled
so these historical receipts were written by main's full strict job. PRs cannot
publish receipts. Extraction and dependency analysis must run freshly on PRs;
caller-supplied context, tool identities and execution remain trusted just as
caller-supplied run evidence was trusted before.

A current schema-1 context records toolchain identities and, for each requested
root, its exact command and full dependency closure. Generate it from F* --dep
full's make rules: recursively follow every .checked rule to its source files,
including interfaces, project files, hax libraries and F* standard libraries.
Unknown rules, cycles, missing files and ambiguous paths fail closed. Normalize
external paths with explicit prefix mappings to copied files under the log
folder; the report hashes the actual current files, never trusts current hash
claims. No .checked file is copied or used as evidence. Compare the exact set
of dependency paths as well as every hash: a missing dependency entry fails.
The context is a fresh dependency-analysis input, not evidence of verification.

The selector invokes the Rust verifier, emits only roots needing fresh checks,
and writes a reuse manifest containing only matching receipts from the exact
merge-base directory on the data branch. The report independently revalidates
that manifest against the fresh context and extraction, merges verified module
outcomes in memory, and runs all pre-existing source/extraction, strict argv,
hazard, mapping and proof-cost checks. Rejected reuse is a nonzero error naming
the module and field. Default invocation is unchanged.

Equality/provenance: keep coverage report JSON unchanged (including evidence-run
shape) to permit mandatory byte equality; put per-module fresh/reused labels and
historical main commit in Markdown/stdout. Fresh receipt + context remain bound
to current Rust sources, even when zero modules need a fresh check. Historical
Rust hashes are deliberately not substituted for current extraction evidence.
No new runtime dependencies. Read-only consumer worktree; acceptance-only
adapter lives under target/v1120. No publishing or remote APIs executed.

### M3 review hardening

Historical hash equality alone cannot authenticate a supplied receipt as main's
receipt: a PR could rewrite hashes/log bytes. Reuse manifests therefore also
name data_branch, and report checks each supplied record against the exact
receipts/<main_commit>/<module>.json read from the local fetched data-branch
refs in the reported workspace. This origin check is in addition to independent
hash/options/log validation and happens before any credit. No network calls.
Local synthetic and M3 Git object fixtures stand in for that protected ref;
production still trusts workflow provenance and protection of those refs.
Malformed individual receipt deserialization names the module and missing field.

### M3 equality outcome

The leaf canary adds a harmless public Rust constant. hax places it only in
Der.fsti; Der.fst stays identical. This deliberately exercises own-interface
hash binding and its consumer's transitive closure, not a superficial file touch.
Exactly Der and Tls13formats require fresh strict checks. Restore then extract
freshly again before equality: a changed run's source-bound receipt is never
relabelled as evidence for restored Rust. Literal JSON equality and default
v1.11.0 JSON/Markdown equality pass. See dev/v1120/results.md for timings/hash.
Tamper fails closed. Debug report overhead is recorded separately from prover
phase timings. Independent rerun/hosted CI/publication remain outside this run.

Ratchet depth (2026-11-26). Schema 1 gains one optional proof_depth sibling
alongside the snapshot fields. Both writers use the same baseline projection.
This keeps snapshot() comparable and legacy records readable without migration.
A present block must partition the baseline's proven count before use.

Ratchet opt-in (2026-11-26). The composite action defaults to advisory mode.
Direct callers of ci/run.py retain their previous enforcing default. Both modes
use the same comparison and exception table. In advisory committed mode the
writer stages the measured baseline separately so stale numbers cannot appear
as current values in the summary or badges. Recorded files use the existing writer.

2026-11-26 M2: The offline auth regression reads ordered values from real Git
in a temporary repository, with and without a local checkout header. Git config
reports the empty reset literally. The test captures output and compares it
without including header values in assertion failures. Both cases passed.

## 2026-11-26 — formal-coverage v1.12.1 (dirty-tree guard)

M1. `require_committed(workspace, base)` runs first in `run()`, before the output directory
is created and before the tool runs, so nothing the kit writes during the run can trip it.
Both diff sites are only reachable through `run()`, so one call guards both. Advisory mode
refuses too: an advisory verdict on an uncommitted tree would be just as wrong. The paths
come from `git status`, which reports them relative to the repository root and lists the
whole repository, matching the scope of `git diff base HEAD`. `--untracked-files=all` lists
individual files instead of collapsed directories, so the exemption can match exact paths.
`--no-optional-locks` avoids taking the index lock. Rename/copy entries consume their source
path. Ignored files are not listed (no `--ignored`). Not a repository → git error → exit 1.

M2. Every write into the workspace by the kit or its callers, before or during run.py:

| Writer | Path | When | Handling |
| --- | --- | --- | --- |
| action `source` step | `$GITHUB_OUTPUT` | before | outside the workspace |
| `actions/cache` | `runner.temp/formal-coverage-build` | before | outside |
| action build step | `logs/ci-kit/build.log` (checkout root) | before | **exact-path exemption** (untracked only) |
| cargo (kit build) | `--target-dir $RUNNER_TEMP/...`; kit sources in `github.action_path` | before | outside; `--locked`, no lockfile write |
| `fetch_data_branch.py` | `.git` refs/objects only | before | not working-tree state |
| action measure step | `logs/ci-kit/coverage.log` (stdout redirect, opened before run.py) | before | **exact-path exemption** (untracked only) |
| run.py | `--output` (`$GITHUB_WORKSPACE/target/coverage-ci`) | after the check | created after it; not exempt |
| formal-coverage `report` | `--json/--markdown` in output; cargo `target/.rustc_info.json` | after the check | not relevant |
| write-coverage `--check` / write-badges | output dir | after the check | not relevant |
| badge staging, uploads | `target/coverage-ci/badges`, reads | after run.py | not relevant |
| publish-* actions | `runner.temp/*-in` in separate jobs | n/a | outside, other job |

No kit step modifies a tracked file. Exemption rule (documented in ci/README.md): an
**untracked** entry whose repository-relative path is exactly `logs/ci-kit/build.log` or
`logs/ci-kit/coverage.log`. Not a directory or glob; a tracked file at those paths, staged or
modified, is still refused. These paths are the action's fixed log locations at the checkout
root, and the coverage log is open for writing while run.py runs. Moving them out of the
workspace would change the `-report` artifact layout (a behaviour change), so they stay.
The output directory gets no exemption: an arbitrary `--output` could otherwise hide sources.
In CI it does not exist when the check runs, and locally it is normally under ignored `target/`.

Caller-owned writes (prover setup, receipts, dependency checkouts) are the caller's
responsibility: they must be git-ignored or outside the checkout. Consumer finding
(read-only inspection of bertie-tls coverage.yml at 790b6c2): it checks out cryspen/hax with
`path: hax-src` inside the workspace, and `.gitignore` ignores only `/target`. Its receipts
go to `target/ci-logs/fstar` (ignored). The kit's logs go to `logs/ci-kit` (now exempt).
So with 1.12.1, bertie's coverage job would refuse with `hax-src/...` listed until bertie
ignores `/hax-src/` or checks hax out under `target/` or `runner.temp`. That is a consumer
change, not a kit step, so it gets no exemption and no opt-out flag. The pinned v1.11.0 is
unaffected until the pin moves. Not edited here: consumer repos are out of scope.

Offline replay (dev/v1121/consumer_flow.py, results in dev/v1121/results.md): a clean clone
of a local bare origin seeded from fixtures/inventory, with the action's `run:` blocks in
order and GitHub's env, for both committed and recorded floors (recorded fetches
coverage-data from the local origin). Clean → `ratchet PASS`, and the only pre-measure
workspace entries are the two exempt logs. A tracked edit to src/lib.rs and an untracked
src/new_parser.rs each refuse, naming the file. False PASS reproduced with the v1.12.0 kit
(`git archive v1.12.0`): an uncommitted security edit with base == HEAD gives `ratchet PASS`;
v1.12.1 refuses. Pre-existing, unchanged: in recorded mode, badge staging after any measure
failure exits 1 because there is no committed baseline to colour (same in 1.12.0).

M3. The false-PASS test runs run.py's own entry point with `require_committed` replaced by a
no-op (an in-process stand-in for 1.12.0) to prove the scenario really was a PASS before
asserting the refusal; the consumer replay also reproduces it with the real v1.12.0 kit.
Refusal tests assert exit 1, the exact first line, the exact listed paths, no ratchet
verdict on stdout and that the output directory was never created (refused before measuring).

M4. Docs describe the exemption exactly as implemented. No opt-out flag was added: M2
found no kit write that needs one. The only consumer friction found is a caller-owned
untracked checkout (bertie `hax-src/`), fixed by one consumer `.gitignore` line.

## 2026-11-26 — formal-coverage v1.12.2 (tests isolated from a hook's git environment)

Bug: a pre-push hook ran `cargo test` with `GIT_DIR` exported. `GIT_DIR` (and the other
repository-locating variables) override `git -C <dir>`, so the F* reuse fixture's
`git -C <tempdir> add/commit` committed onto the real branch. Reproduced offline against the
v1.12.1 test code with a decoy repo and `GIT_DIR=<decoy>/.git` only: the decoy gained
`Test <test@local> main receipt fixture`, deleting its tracked `keep.txt`, and the test failed
(`data-record does not appear to be a git repository`). Fixture roots live under the ignored
`logs/v1.7/fixtures/` inside the checkout, so they are inside a real repo regardless.

M1. Every place a test spawns git, directly or through code it runs:

| Where | How git runs | Writes? |
| --- | --- | --- |
| `tests/fstar_evidence.rs` `reused_checks_preserve_json_and_source_bound_rules` (local `git` closure) | `git -C data init/add/commit`, `git -C root init/fetch` | yes (the bug) |
| same test → `formal_coverage::apply_fstar_reuse` → `src/fstar/reuse.rs::verify_origin` (in-process) | `git -C root show <ref>:receipts/...` | read |
| `src/` `#[cfg(test)]` modules | none spawn git (reuse.rs unit tests never reach `verify_origin`) | — |
| other Rust tests spawning `CARGO_BIN_EXE_formal-coverage` / `cargo` | binary reaches git only via `--fstar-reuse` (no test passes it); cargo on path-only fixtures does not run git | — |
| `ci/tests/test_recorded.py` `git()` + `RecordedRepo` (init, add, commit, checkout, orphan, rm, update-ref, branch -D, rev-parse) — also used by test_dirty_tree and test_record | direct | yes |
| `ci/tests/test_recorded.py` `RecordedRepo.run` → `ci/run.py` subprocess | run.py: rev-parse/show/diff/rev-list/status | read |
| `ci/tests/test_dirty_tree.py` fixture (init/add/commit via test_recorded.git); `run` → `ci/run.py` or `-c` unguarded run.main | direct + subprocess | yes |
| `ci/tests/test_kit.py` local `git()` (init/add/commit) in the run.py test; `run.py` subprocesses; in-process `run.floor_and_diff` | direct + subprocess + in-process | yes |
| `ci/tests/test_record.py` `git init --bare`, `git --git-dir remote ...`; in-process `record.record` (init/remote/ls-remote/fetch/checkout/add/commit/push in a tempdir), `fetch_data_branch.fetch`; `RecordedRepo.run` → run.py | direct + in-process + subprocess | yes |
| `ci/tests/test_receipts.py` `git()` (add/commit/push in clones), `git init --bare`, `git clone`; in-process `publish_receipts.record` | direct + in-process | yes |
| `ci/tests/test_gitauth.py` `git init`, `git config --local`, `git config --get-all` with `github_env` | direct | yes (config) |
| `ci/tests/test_kit.py` in-process `publish.publish` | raises before git (event check) | — |
| `ci/tests/test_receipts.py` in-process `receipts.select` and the `receipts.py select` CLI subprocess | `git show` via run.show; the real kit binary (`report --fstar-reuse` only in `prepare`, with zero receipts, so no git) | read |
| test_write_coverage / test_badges / test_ratchet | no git | — |

M2. One helper per language. Rust: `tests/common/mod.rs` (`mod common;` in each test crate
that needs it). Python: `ci/tests/gitenv.py`. Both read git's own list once with `git
rev-parse --local-env-vars` (16 names on git 2.54, including GIT_DIR, GIT_WORK_TREE,
GIT_INDEX_FILE, GIT_OBJECT_DIRECTORY, GIT_COMMON_DIR, GIT_CONFIG_PARAMETERS/COUNT), remove
them, set `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, and commit as
`Test <test@example.invalid>` (author and committer env), so the per-call `-c user.*` flags
are gone. The list command works with GIT_DIR set, even to a missing path.
- Rust `git(dir)` returns the scrubbed `git -C dir` Command; `run_git` asserts success.
  The reuse test calls in-process `apply_fstar_reuse`, which spawns git with the process
  environment, so it first calls `scrub_process_env()` (same removal + isolation on the
  process env; edition 2021, other tests in that binary spawn no git).
- Python `git(path, *args)` and `run(command, ...)` pass `env=clean_env(...)` explicitly
  (fixtures, run.py and receipts.py subprocesses). Kit code called in-process (record,
  publish_receipts, fetch_data_branch, receipts.select, run.floor_and_diff) inherits
  os.environ, so importing gitenv cleans os.environ once; every module that reaches git
  imports it, and discovery imports all modules before running any test.
  `scrubbed_environ()` lets test_gitauth build `github_env()` from a clean environment
  while keeping its own GIT_CONFIG_COUNT/KEY/VALUE header settings.
- Not routed: test_kit's `bash -ec` action-output script and `write-coverage.py`
  subprocesses (neither runs git).

M3. Regression tests, one per language, each against a decoy repository created by the test:
`tests/hook_env.rs` (its own test binary, one test, because it sets the variables
process-wide) and `ci/tests/test_hook_env.py`. Two hook environments, each with a fresh
decoy: `GIT_DIR` only (the incident) and `GIT_DIR`+`GIT_WORK_TREE`+`GIT_INDEX_FILE`. The
shared fixtures run with that environment set in the test process (Rust: the F* data-branch
fixture, now `common::seed_data_branch`, shared with fstar_evidence; Python: RecordedRepo
with record() and a run.py measurement, CommittedRepo with run.py, bare init and clone).
Then every file under the decoy (HEAD, index, refs, objects, logs, worktree) must be
byte-identical. The decoy is checked before any fixture failure is reported. A control then
runs the v1.12.1-style unscrubbed `git -C` in the same environment and asserts the decoy
did change (with `GIT_DIR` only, `refs/heads/main` moves), so the test cannot pass vacuously.
Python also checks that importing gitenv cleans os.environ and that clean_env drops exactly
git's list.
- Against v1.12.1 behaviour (helper scrubbing disabled, temporarily): Rust fails with
  `["GIT_DIR"]: helper fixture changed the decoy: [.git/COMMIT_EDITMSG, .git/FETCH_HEAD,
  .git/index, .git/logs/HEAD, .git/logs/refs/heads/main, 4 objects, .git/refs/heads/main]`;
  Python fails in both environments (24 changed decoy files with GIT_DIR only;
  `.git/COMMIT_EDITMSG` when GIT_WORK_TREE and GIT_INDEX_FILE also point at the decoy,
  because `add .` then sees the clean decoy tree and the commit is refused). Restored: pass.
  The real v1.12.1 test code itself mutated the decoy the same way (bug reproduction above).
- Whole suites via `dev/v1122/decoy_suite.sh` (builds a decoy, runs `cargo test --locked`
  and `python3 -m unittest discover -s ci/tests` with the hook variables, fingerprints every
  decoy file before and after): `GIT_DIR=<decoy>/.git GIT_WORK_TREE=<decoy>` → Rust 201
  passed, 0 failed, 1 ignored (existing); Python 109 OK; decoy unchanged. `GIT_DIR` only →
  same counts, decoy unchanged.

M4. Production git call sites (unchanged; they inherit the caller's environment):

| Call site | Git use | Inheriting GIT_DIR: judgement |
| --- | --- | --- |
| `src/fstar/reuse.rs::verify_origin` | `git -C root show <ref>:receipts/...` | Correct: read-only; inside a hook GIT_DIR names the repo being measured. A mismatched GIT_DIR can only make the check fail closed or compare against another repo's data branch; no writes. |
| `ci/run.py` `git()`, `uncommitted_paths`, `show` | rev-parse, show, diff, rev-list, `status --no-optional-locks` | Correct: read-only, same repo in practice. A pre-commit hook's temporary GIT_INDEX_FILE makes the dirty-tree guard see the index being committed, which is the right view. |
| `ci/receipts.py` `select` (via run.show) | `git show` | Correct: read-only, as run.py. |
| `ci/fetch_data_branch.py` | `git -C workspace ls-remote/fetch origin` into `refs/remotes/origin/<branch>` | Correct: writes only the data-branch tracking ref and objects of the repository being measured, which is what it is for. |
| `ci/record.py::record_once`, `ci/publish_receipts.py::record_once`, `ci/publish.py::publish` | `git -C <new tempdir> init`, `remote add origin`, fetch, `checkout --orphan`/`-b`, (`rm -rf .`), add, commit, push | **Risk** (same pattern as the test bug). Offline probe with GIT_DIR at a decoy without an `origin`: `record.record` re-initialised the decoy, added `origin`, switched its HEAD to an orphan `coverage-data`, committed there and pushed that branch to the target remote (publish_receipts.py and publish.py by code reading: same sequence, publish.py also `rm -rf .`); the decoy's worktree then showed the data files as deleted. With an existing `origin`, `remote add` fails (exit 3) before anything else and the decoy is byte-unchanged. Mitigated by the CLI gates (push on main, GITHUB_SHA/REPOSITORY, token) and by hosted runners not exporting GIT_DIR; triggered only by running them inside a hook or with GIT_DIR exported (e.g. a workflow-level `env: GIT_DIR`), in a repo with no `origin`. Reported, not fixed (product behaviour). |

Note: git resolves a relative GIT_DIR after `-C` (checked: `GIT_DIR=.git git -C ../b` names
b's git dir), so a hook's relative `GIT_DIR=.git` would follow `-C` into the target directory.
The incident therefore implies an absolute GIT_DIR; why it was absolute (for example a linked
worktree's git dir) was not verified here. The helpers handle both forms.

## 2026-11-26 — v1.12.2 publisher isolation (part 2)

M1 call-site audit. Each row lists every command issued by its nested git wrapper.
All target the publisher-created directory and use its scrubbed environment.

| Caller | Temporary repository operations and purpose |
| --- | --- |
| record.record_once | init, remote add origin, ls-remote, fetch, checkout -b or --orphan, add, commit, push — append a baseline and refresh the measured page. |
| publish_receipts.record_once | init, remote add origin, ls-remote, fetch, checkout -b or --orphan, add, commit, push — append validated receipts. |
| publish.publish | init, remote add origin, ls-remote, fetch, checkout -b or --orphan, rm, add, commit, push — replace the badges tree under the existing lease. |

None of these three scripts issues a workspace git command. The shared helper's
read-only rev-parse --local-env-vars queries Git's variable names. GIT_CONFIG_COUNT
is on that list but activates the numbered config entries used by github_env, so
it is retained. The helper copies the environment and leaves the auth code intact.

M2. test_publish_hook exercises all three public publish functions. Git's URL-specific
insteadOf config maps the hard-coded fixture repository URL to its local bare repo.
GIT_ALLOW_PROTOCOL=file confines transport. Each case fingerprints the decoy,
including its worktree, config, objects, refs, index and logs, and checks the sole
remote ref, one root commit, subject, exact tree paths and blob IDs. In a separate
run, replacing each publisher's imported temp_repo_env with an identity function
made all three decoy assertions fail. All three passed with the scrub enabled.

Verification uses an untracked PATH wrapper under target/hook-env2/bin. It runs
ordinary git commands unchanged and substitutes a fetch from the fixture checkout
into the local bare remote for each push request. This verifies commit transfer and
ref contents without executing git push; push transport and lease enforcement are
outside the coverage of this run. No worktree hook or milestone commit was run.

M3 and local verification. Updated CHANGELOG and ci/README.md. Offline cargo test
--locked passed (201 passed, one ignored), clippy --locked --all-targets -- -D warnings
and fmt --check passed. Python discovery passed all 113 on rerun after one fixture
init error during the first run. Both decoy_suite.sh modes passed and reported the
outer decoy unchanged. ci/lint-actions.py passed. Logs and the local verification
wrapper are in target/hook-env2. Independent acceptance remains pending.

2026-11-26 (1.12.3): Match the report's qualified function id within its file. This survives edits above or inside a function, unlike a span or body hash. Spans locate diff evidence. Ambiguous ids cannot establish continuity. Record the same unit SLoC as the summary and the separately excluded inline proof count.

2026-11-26 (1.12.3): A missing unit needs a zero-context deletion covering its complete old span. A same-key unit must still be proven security runtime. A size loss needs at least that many removed source lines in its old span and cannot coincide with increased inline-proof exclusions. Ambiguous replacements, including changed Rust files outside the report, fail closed. The depth comparison uses both functional categories and applies to every accepted deletion.

### 1.12.3 fix 2 — Bertie acceptance (2026-11-26)

Replayed the full zero-context diff from 1625f31 to 8068b9f with
`check(baseline(M1), baseline(M2), M2, diff)`. Proven/total went from
4065/5032 to 4063/5030. Tested stayed at 253 and unverified at 714.
The encoder's old span is 337–350. The diff removes 345–346 and replaces
348–349, so four old lines count toward a runtime loss of two. The four
added contract lines do not contribute deletion evidence.

Full check result:

```text
RatchetFailure: proven share decreased (unmatched replacement unit ('src/tls13utils.rs', 'bertie_tls::tls13utils::tests::u16_encoder_matches_to_be_bytes')); security code changed without increasing proven share or deepening proofs at equal share (functional security lines: 369 -> 381)
```

The new test function intersects a separate addition hunk and is absent
from the floor's security runtime inventory. The existing replacement
check rejects a new unit outside proven security runtime in an added
span even when the shorter encoder retains its identity. Changing that
identity check is outside the requested fix.

### 1.12.3 fix 3 — verified counterexample (2026-11-26)

The report categories are runtime, test and proof-code. Bench attributes
fall under test. In src/lib.rs, test_attribute accepts any attribute path
ending in test. A local proc-macro crate can export an identity attribute
named test. Applied to `fn authorize() -> bool { true }` as
`#[attrs::test]`, the attribute leaves the function callable. A release
binary calling it printed `authorize returned true`. The default CLI report
classified example::authorize as first-party, test, unverified.

Used that actual unit in a synthetic shorter-proven-unit check with an
addition hunk for the new function and a functional gain of 12. The current
guard refused the unmatched replacement. Applying M1 in memory made check
return []. Thus extracting production logic from a proven unit into this
unverified helper can pass as a deletion. The totals also omit the helper.
Retained the guard. A genuine #[cfg(test)] move leaves production, so I agree
it should qualify with a depth gain. An in-place conversion retains its key
and currently hits the separate surviving-unit scope guard.

Full Bertie replay on the unchanged gate, using baseline(M1), baseline(M2),
the M2 report and git diff -U0 1625f31 8068b9f:

```text
RatchetFailure: proven share decreased (unmatched replacement unit ('src/tls13utils.rs', 'bertie_tls::tls13utils::tests::u16_encoder_matches_to_be_bytes')); security code changed without increasing proven share or deepening proofs at equal share (functional security lines: 369 -> 381)
```

### 1.12.3 fix 4 — classification impact, Bertie replay, open shadowing gap (2026-11-26)

M1 impact check: compiled-files reports from the pre-change and M1 builds,
on the six Cargo fixtures, the fix-3 counterexample, bertie-tls origin/main
(1a46d03, read-only worktree <temporary-path>) and
scratch-server (read-only). Consumer tested/unverified/total did not change:
bertie-tls 1578/3454/5032, scratch-server 824/886/1710. Proven is 0 for both
because no prover evidence ran locally. Only the counterexample's
`example::authorize` (2 security lines) moved from test to runtime. Reports
are in target/share4/*-{base,after}.json.

M4 full Bertie check: inputs as in fix 2 (baseline(M1), baseline(M2), the M2
report with test_evidence from the current build, git diff -U0 1625f31
8068b9f). Output:

```text
M1 {'proven': 4065, 'tested': 253, 'unverified': 714, 'total': 5032} functional 369
M2 {'proven': 4063, 'tested': 253, 'unverified': 714, 'total': 5030} functional 381
check(baseline(M1), baseline(M2), M2, full_diff) = []
```

The added `tests::u16_encoder_matches_to_be_bytes` has cfg-test evidence,
so the unmatched-replacement check ignores it. The shorter proven encoder
meets the deletion allowance.

Open gap, held for Andrew (not merged): a bare `#[test]` is accepted as
built-in even when the module imports a macro named `test`
(`use attrs::test;`, or a glob that may bind it). That function stays in the
release binary but is still counted as test. Codex had started a fix. I
finished it so it also inherits imports into fn and impl bodies; a `mod`
starts a fresh scope. All 201 cargo tests pass with it. It is committed on
branch `v1123/shadowed-test-attribute` (fae5a14) only, because it fails the
impact check. bertie-tls is unchanged (25 units go from builtin-attribute to
cfg-test evidence, still test). scratch-server goes from tested/total
824/1710 to 917/1803. These five security units move from test (unverified)
to runtime (tested):

- scratch_server::record_tests::stage15_unpad_equivalence_100000 (17)
- scratch_server::record_tests::stage15_aad_equivalence_80001 (11)
- scratch_server::record_tests::stage15_inner_plaintext_exact_capacity (8)
- scratch_server::record_tests::stage15_inner_and_length_equivalence (34)
- scratch_server::record_tests::stage15_key_shape_and_offers_equivalence (23)

They are real tests. src/tls_test_provider.rs declares the module as
`#[cfg(test)] #[path = "record_tests.rs"] mod record_tests;`, and the file
starts with `use super::*;`. The kit derives the module from the file path
(`record_tests`). The declared path is `tls::test_provider::record_tests`:
src/tls.rs declares `#[cfg(test)] #[path = "tls_test_provider.rs"] mod
test_provider;`. So the kit misses both enclosing cfg(test) attributes. The glob then makes
`#[test]` look shadowable. The same pre-existing gap already counts
cfg(test)-only code as runtime on main. In src/tls_test_provider.rs,
src/record_tests.rs and src/binary_handshake_tests.rs, 48 units (344 lines)
outside the test functions are runtime with evidence `none`. Examples are
`random`, `compare_unpad` and `provider`. This error overcounts runtime,
which is the conservative direction. Resolving `#[path]` declarations would
make the shadowing fix count-neutral for scratch-server. It would also drop
those 344 lines from scratch-server's runtime totals. Both are measurement changes, so both need Andrew's
decision first.

## 2026-11-26 — formal-coverage v1.12.4 (`#[path]` modules, shadowed `#[test]`)

Claude Code took over after Codex's usage-limit stop. Codex had left no
v1.12.4 work: the tree was clean at cb3d236.

### M1 — shadowed bare `#[test]` (cherry-pick of fae5a14, reviewed)

Checked fae5a14 against the rules. It already handled direct imports, imports
renamed to `test`, order independence (a `use` after the fn still binds),
inheritance into fn and impl bodies, and a fresh scope for every `mod`. The
`std`/`core` prelude paths stay built-in. I changed four things:

- Globs. fae5a14 treated every glob as shadowing, including `use std::fmt::*`.
  Now a glob whose path starts with `std`, `core` or `alloc` is known not to
  shadow: their only `test`/`bench` exports are the built-ins in the preludes.
  Every other glob counts as shadowing, because we can't see what it exports.
  That includes `use super::*`, `use crate::*` and `use self::*`: a glob also
  imports the parent's private imports, so a parent's `use attrs::test;` can
  arrive through `use super::*`. This is the conservative choice. Its cost is
  that the usual `#[cfg(test)] mod tests { use super::*; #[test] ... }` loses
  `builtin-attribute` evidence. Those units still count as test through
  `cfg-test` evidence.
- `use a::test::{self};` binds `test`. It is now caught.
- `#[macro_use] extern crate x;` (rustc only allows it at the crate root,
  E0468) puts every macro of `x` in the macro_use prelude. Name resolution
  searches that prelude before the standard prelude, in every module of the
  crate. It now acts as a glob of `x` that a new `mod` does not reset. It is
  read from each target root of the package. `std`, `core` and `alloc` are
  exempt, as with globs.
- A bare `#[test]`/`#[bench]` that may be shadowed now also sets the
  "unrecognized test attribute" warning, as `#[attrs::test]` does. Before
  this, a shadowed `#[bench]` was silently runtime.
- `use` items inside item-macro bodies (`verus! { use ...; }`) belong to the
  enclosing module, so they now count for its scope.

A `use` disabled by cfg still counts, which is conservative. tests/test_shadowing.rs
covers each case, including the `#[macro_use] extern crate std;` exemption.
cargo test --locked: 203 passed, 1 ignored. clippy -D warnings and fmt clean.

### M2 — follow `#[path]` module declarations

New src/module_files.rs walks out-of-line `mod` declarations from every
target root of each workspace package, following rustc_expand/src/module.rs:

- Default files: `name.rs` or `name/mod.rs` under the module directory.
  A non-mod-rs file `foo.rs` adds `foo/` (rustc's `DirOwnership::Owned {
  relative }`). Exactly one must exist.
- `#[path = "p"] mod x;` joins `p` to the enclosing module directory. At file
  level that is the declaring file's directory, whether or not it is a mod.rs.
  Inside inline modules it is that directory plus the inline module names,
  with the `foo/` prefix in a non-mod-rs file. A `#[path]` file then acts as
  a mod.rs: its own `mod y;` is a sibling (rustc: `relative: None`).
- `#[path = "d"] mod x { ... }` on an inline module names a directory.
- rustc reads the first `path` attribute. The path is not normalized
  lexically, so `..` resolves through the file system (canonicalize).
- Item-macro bodies (`verus! { ... }`) are transparent, as in module_decls.

The fixture in tests/path_modules.rs was cross-checked against rustc 1.100.0
(`rustc --test --emit=dep-info`). It loads exactly the 15 files the walk
predicts, including `src/nm/inl/y.rs` and `src/sub/child.rs`.

Each file reached through a `#[path]` declaration, or below one, gets the
attributes of every declaration that loads it: the enclosing `mod` items'
attributes and the files' inner attributes. Then:

- Its units get `cfg-test` evidence when every declaration implies
  cfg(test). If every declaration comes from a test or bench target root, the
  evidence is `test-target` instead.
- `cfg_hax_scope` is set when any declaration implies cfg(hax).
- Files reached without `#[path]` keep the existing module-path mechanism,
  so nothing else can move. As with default module files, only the test and
  hax implications of the `mod` item's attributes reach the units. Other
  attributes (`#[cfg(feature)]`, `#[verifier::external]`) were not applied to
  default module files before either.
- Unit ids keep their file-path module names, e.g.
  `scratch_server::record_tests::stage15_*` and not
  `scratch_server::tls::test_provider::record_tests::stage15_*`. Renaming
  ids would break ratchet continuity for every unit in a `#[path]` file, and
  that identity change was not part of the approval.

Report hazards. Each is a first-party `<file-scope>` escape in the declaring
file, at the `mod` line, with kind `#[path] module: <reason>`. It blocks the
gate ("unattributed file-scope hazard"), and the units of the target file,
if inventoried, are its affected units. How rustc treats each case, checked
with `rustc --emit=metadata` with and without `--test`:

| Case | rustc | Report |
| --- | --- | --- |
| `#[path]` outside the package, or into an uninventoried dir (`target/`, a nested package) | compiles it | hazard: its code is unmeasured |
| missing or unreadable file | `couldn't find file` error, but only when the module is cfg-enabled (a `#[cfg(test)]` one compiles in a normal build) | hazard |
| file already loaded by another declaration in the same crate | compiles it twice as separate modules | hazard, and the file is test only if every declaration is |
| circular (`#[path = "lib.rs"]` in lib.rs) | `circular modules` error | hazard |
| `#[cfg_attr(.., path = ..)]` | applies the path when the cfg holds | hazard, not followed |
| non-string `path` value | malformed-attribute error | hazard |

Hazards apply only inside a `#[path]` chain. A missing default module file
outside one stays silent, as before.
cargo test --locked: 206 passed, 1 ignored (with the M4 test file present but
uncommitted). clippy and fmt clean.

### M3 — measured impact

Before: the v1.12.3 release binary, built from `git archive cb3d236`. After:
the candidate. Both ran the compiled-files CLI report with a scratch
`--check-target-dir` on the six Cargo fixtures, the fix-3 counterexample,
bertie-tls origin/main (1a46d03, the existing read-only worktree) and
scratch-server (8e663e9; its checkout, read-only). Neither external tree's
`git status` changed. The per-unit record is dev/v1124/impact.md.

Workspace-wide resolution (code change made during M3). The first after-run
had one change beyond the expected ones: a new hazard on scratch-server
`crates/transport-core/src/lib.rs:12`,
`#[path = "../../http-subset/src/lib.rs"] pub mod http;`. That file belongs
to the http-subset workspace member and is measured there. The M2 resolver
only counted the declaring package's own files as measured, so it called the
file "outside the crate". Nothing escapes measurement here. rustc compiles the
file into both crates, and the inventory measures it once, as http-subset's
units. I made the measured set and the declarations workspace-wide. A
`#[path]` into another member's sources is now followed. Its units are test
only if every declaration that loads the file, from any crate, is test (here
http-subset's own lib root is not). The "escape" hazard now means
"outside the measured workspace sources", i.e. code no report measures.
**Judgment call for Andrew:** a strict reading of "escapes the crate" would
make this declaration a hazard, which fails scratch-server's gate with an
unattributed file-scope hazard. I did not do that, because no code goes
unmeasured. It is a one-line change in module_files::locate if wanted.

Results (first-party security SLoC, proven/tested/unverified/total):

- Six fixtures and the fix-3 counterexample: no unit changes. Escapes and
  warnings are identical.
- bertie-tls: 0/1578/3454/5032 before and after. 25 test units (439 SLoC)
  change evidence only, from builtin-attribute to cfg-test. They are
  `#[cfg(test)] mod tests { use super::*; #[test] ... }`, whose `use super::*`
  glob may now shadow `test`. Same 25 as fae5a14 alone in fix 4.
- scratch-server: 0/824/886/1710 → 0/666/700/1366 (hazard 83 unchanged).
  Test code 2633 → 2977. Exactly the approved 48 units / 344 SLoC
  (158 tested, 186 unverified) move from runtime to test: 46 in
  src/tls_test_provider.rs and 2 in src/record_tests.rs (`random`,
  `compare_unpad`). The fix-4 note named src/binary_handshake_tests.rs as a
  third file. It holds only one `#[test]` (no glob), which was already test
  and stays builtin-attribute. The five `record_tests::stage15_*` units stay
  test, now with cfg-test evidence through the `#[path]` chain
  (src/tls.rs → tls_test_provider.rs → record_tests.rs). The other 33 changes
  are evidence only: 29 test units go from builtin-attribute to cfg-test
  (`use super::*` globs) and 4 in tests/differential.rs go from
  builtin-attribute to test-target.

No unit changes beyond the two approved gaps. Unit ids and SLoC are
unchanged.

### M4 — tests, CHANGELOG, final verification

tests/path_modules.rs covers: the scratch-server shape (cfg(test) `#[path]`
chain from a non-mod-rs file, `use super::*` in the leaf); a subdirectory
`#[path]` whose `mod child;` is a sibling; a mod.rs file; a non-mod-rs file
at top level and inside an inline module; an inline module in lib.rs; an
inline module with a `#[path]` directory; a plain `#[path]` runtime module;
hazards for outside the workspace, an uninventoried `target/` file, a missing
file, a duplicate declaration, a circular one and `cfg_attr`; the duplicate
staying runtime; and a `#[path]` into another workspace member. With the
resolver disabled, the main fixture test fails. tests/test_shadowing.rs (M1)
and tests/test_detection.rs cover the shadowing cases.
CHANGELOG `## 1.12.4 — unreleased` calls both items measurement changes and
gives the measured impact. docs/evidence.md describes both rules. Cargo
version left at 1.12.3, as in earlier unreleased entries.

Final verification (offline): cargo test --locked 207 passed, 0 failed,
1 ignored. cargo clippy --locked --all-targets -- -D warnings passed.
cargo fmt --check passed. `python3 -m unittest discover -s ci/tests` ran 125
tests, OK. dev/v1122/decoy_suite.sh passed in both modes (207 Rust, 125
Python, decoy unchanged). ci/lint-actions.py passed. git diff --check passed.
No local paths in the committed diff. No push, tag, release, gh/GitHub API
calls, network or consumer edits. The bertie and scratch-server trees were
only read. Shared-memory diary not filed (tools unavailable here).

## v1.13.0 part 1 (nix-totals)

2026-11-26 M0: nix config on this Mac: `sandbox = false` by default (sandbox-fallback true), user is trusted, no remote builders (`/etc/nix/machines` missing), 12 cores, 32 GiB. M3 builds must pass `--option sandbox true` explicitly to get a network-free sandbox. The cherry-picked flake failed its check phase on `git rev-parse --local-env-vars` (git not in the build env); added `nativeCheckInputs = [ pkgs.git ]`. x86_64-linux is evaluated only, never built here.

2026-11-26 M1 decisions:
- Features are expanded from the package's own `[features]` table, not taken from `cargo metadata`'s resolve graph. In bertie's own workspace the resolve unifies bertie-tls's features with its dev-dependency on itself (`test_utils`, `client`) and with the example members: requesting the 11 scratch-server features still reports all 16. Expanding the table gives exactly what Cargo resolves for a consumer: scratch-server's resolve node for bertie-tls lists the same 11 features that expanding its 11 requested features yields.
- "Dirty or unmatched config" guards: the dirty-tree guard is ci/run.py's `require_committed` (Python); the receipt applies the same rule in Rust (`git status --porcelain --untracked-files=all` on the workspace, plus HEAD = claimed rev), with git's repository-locating variables removed (the v1.12.2 hook lesson). Outside a git checkout (a Nix source has no .git) the pinned fetch vouches for the source, which is the M3 trust point. Config: gate's TODO-reason refusal, schema-2 inputs without reasons, and an unconfirmed `[ship]` (any `ship:` fallback warning means the scope was not proven by the build, so the receipt could claim lines that do not ship).
- The receipt has no paths, but the full report does (`dependencies[].source`, dependency escape-hatch files are absolute Cargo-home paths), so `report_sha256` is reproducible only at the same paths, e.g. in a Nix build (vendored store paths).
- Finding for M2/M4: bertie-tls at scratch-server's pinned rev 9b55643 (2026-11-21) predates formal-coverage adoption (config added in 8a0b176): no formal-coverage.toml, no scripts/verify-fstar.py. A receipt at that rev needs a config supplied from outside the tree.

2026-11-26 M2 gap measurement (bertie-tls 9b55643, scratch-server's features api, std, defensive, sha256, sha384, sha512, chacha20poly1305, ecdsa-p256, x25519, p256, mlkem768, aarch64-apple-darwin). The rev has no formal-coverage.toml, so bertie main's config (d726e9a) was supplied with `--config` and `--ship-features`, run in a clean temporary clone. Receipt: proven 0, tested 1151, trusted 25, unverified 3655, total 4831. scratch-server's report (v1.12.4, compiled-files) records bertie-tls `sloc` 6588 (whole crate 8313). The receipt's 16 shipped source files sum to exactly 6588 SLoC: both sides count the same files. Gap 1757, by line ownership:
- 1076 lines outside any function unit (use, struct/enum/trait/type/const items, impl headers, macro_rules, mod declarations)
- 312 inline proof/hax annotation lines inside runtime units (separate ghost mode)
- 197 proof-code unit lines (cfg(hax)-only items)
- 172 test unit lines (cfg(test) modules and #[test] functions)
4831 + 312 + 1076 + 197 + 172 = 6588. Unit scope is therefore always a subset of the compiled-files scope for the same rev/features/target; the difference is lines the kit never credits in any package. Comparison: the consumer counts dep.sloc − total as unverified "outside receipt" (these lines were unverified before, so the receipt can only move the 4831 measured lines), fails when total > dep.sloc, and requires the receipt's `shipped_files_sloc` (sum of SLoC of its shipped files, an addition to the spec's field list) to equal dep.sloc, so a receipt of different files fails rather than being trusted. Linked-lines or whole-crate dependency sizes, and configured `sloc` overrides, are refused: they are not this measurement. Never generous: the share can only rise by lines the package itself measured in the same files.
2026-11-26 M2 real consumer run (scratch-server 90decaf clone, no prover logs supplied): rule checks pass (source `git+https://github.com/gumshoe2020/bertie-tls?rev=9b55…#9b55…`, the 11 features from the resolve node, target). Shipped tree first-party 0/666/0/700 = 1366, third-party 0/1151/25/300139 = 301315, tree 0/1817/25/300839 = 302681; 1757 lines outside the receipt. Rule 3 compares the kit version only; the receipt's binary sha256 is copied into `dependencies[].receipt` for audit, since a Nix-built and a cargo-built binary of the same version differ.

2026-11-26 M3 (`lib.<system>.coverageTotals`, nix/coverage-totals.nix):
- Vendoring: `importCargoLock` fails on bertie's lock, which holds libcrux-platform 0.0.4 twice (crates.io and the libcrux git rev); its flat vendor dir collides. `fetchCargoVendor` keeps sources apart (source-registry-0, source-git-0), so the function takes a `cargoHash` (fixed-output, bertie 380c23f: sha256-a1xBSkY5iNzsWEbWjqyz6AVjXeRivbHKQvShzcP2zzo=). The vendored config goes into CARGO_HOME (bertie's verify script copies only tracked files), with CARGO_NET_OFFLINE.
- bertie's verify-fstar.py lists files with `git ls-files`: the build makes a throwaway index and deletes `.git` before `report`, so the receipt's checkout guard does not apply and the claimed rev is the one Nix fetched (`rev` defaults to `src.rev`).
- A failing proof does not fail the build: verify's exit code goes to `verify.exit` and the kit credits only verified modules. The verify log stays in the Nix build log; in the output its parallel completion order would make the output differ between runs.
- `allowSubstitutes = false`, `preferLocalBuild = true`: receipts are never taken from a binary cache.
- **Sandbox not verified on this Mac.** This user is not a trusted Nix user (`trusted-users = root`; I misread `nix config show` at M0), so `--option sandbox true` was ignored ("ignoring the client-specified setting 'sandbox'") and every M3 build ran with the machine default `sandbox = false`. Enabling it needs root (/etc/nix/nix.custom.conf), not changed. Substitute evidence for "no network": the derivation's own build phase, run from `nix develop` under macOS `sandbox-exec` with `(deny network-outbound (remote ip))` (a curl to github.com under the same profile exits 7), completed with identical buckets 4063/253/161/553.
- M3 (a): bertie-tls main 380c23fbd2f96e22c73727538fa14b20c89b9a89 (from `git ls-remote`), features ["default"], aarch64-apple-darwin, FSTAR_JOBS = 12 (no OOM; 18/18 modules exit 0, about 7 min wall for the whole derivation). Receipt proven 4063, tested 253, trusted 161, unverified 553, total 5030; report statuses proven-extracted 4063, tested 253, trusted 161, unverified 553, hazard 0, identical to coverage-data `baselines/380c23f….json` (recorded by CI with kit v1.12.4 on x86_64-linux). Evidence: "hax-fstar receipt accepted, 175 verified files, 310 credited units". shipped_files_sloc 7435.
- Cache: an unchanged second `nix build` returned the same store path in 4 s without running F*. A kit source change (README) changed the formal-coverage binary and so rebuilt the receipt: same buckets, different `kit.binary_sha256`.
- M3 (b): harness patch swaps the bytes in `u16_as_be_bytes`'s `hax_lib::ensures` (src/tls13utils.rs) in an `applyPatches` source, url example.invalid so no consumer can match it. Fresh build (F* ran, 6 min): Tls13utils.fst exit 1, verify.exit 1; receipt proven 3660 (−403), tested 256, trusted 557, unverified 557, total 5030; 249 credited units (was 310).

## v1.14.0 (std-count)

2026-12-03T00:00-05:00 takeover: Claude Code took over after Codex's usage-limit stop. Codex had left no 1.14.0 work (tree clean at v1.13.3, 2803d7d; no PROGRESS/NOTES entries for it).

2026-12-03 design decisions (Claude Code):
- **Separate bucket, not third-party.** Std lives in `report.standard_library` (one `crates[]` entry per std-workspace crate, `origin: "rust-std"`, status `unverified`) and in a new `shipped_tree.standard_library` bucket that `shipped_tree.total` includes. It is never pushed into `report.dependencies`: `summarize()` iterates dependencies, so putting std there would change `summary.third_party`/`summary.all`, the ratchet's and badges' inputs. scratch-server's total badge reads `shipped_tree.total`, so it picks std up; its guard on `summary.all.*.unknown_dependency_sizes` would not see an unknown std size, so an unknown std size also increments `shipped_tree.unknown_dependency_sizes`.
- **Shipped tree always present when std is counted** (CLI), with or without `--dependency-totals`. With std opted out and no receipts, the report has no Shipped tree, exactly as before.
- **Not an `InputRecord`.** The `[standard_library] count = false, reason` opt-out is recorded in `standard_library.reason`, not in `inputs[]`, so `inputs`, the Inputs section and `summary_default_rules` stay byte-identical on vs off. Empty reason: config error; TODO reason: gate failure (same rule as other inputs). Schema-2 configs cannot opt out (std counted).
- **Probe crate, not the project.** build-std runs on an empty binary crate `fc-std-probe` under `<check-target-dir>/standard-library/probe-<panic>` with `--manifest-path`, cwd = the project root (so a rustup toolchain override and the project's `.cargo/config.toml` select the same toolchain/flags as its own check), `--offline`, `RUSTC_BOOTSTRAP=1`, `__CARGO_TESTS_ONLY_SRC_ROOT=<library>` (cargo's rust-src override; honoured by cargo 1.95 and 1.100, verified) and `--config source.crates-io.replace-with` pointing at rust-src's vendored crates (`library/vendor` in the rustup component, `../vendor` in the Nix rust-src). The project's own build and target dir are untouched. Std's compiled files depend only on target, panic strategy, toolchain and flags, not on the project's code.
- **Panic strategy** = root manifest `[profile.release] panic` ("abort" → `panic_abort`, else `panic_unwind`): the shipped binary is a release build. The probe's dev profile sets that panic, and only that runtime is counted (rustc links exactly one). `proc_macro` (built by build-std, never linked into a runtime binary) and the probe itself are excluded. A target whose spec defaults to panic=abort with no profile setting is counted as unwind (logged limitation).
- **SLoC rule:** `crate::sloc` per dep-info `.rs` file (tests/benches/cfg-disabled modules drop out because rustc never reads them; inline cfg-disabled items in read files count, as for dependencies). The dependency `runtime_sloc` spec/proof-function rule is not applied ("ghost/proof rules don't apply"); this can only count more.
- **Toolchain identity:** `toolchain.rustc` (`rustc -vV` first line), `commit_hash`, `rust_src_path_sha256` (sha256 of the canonical library path string, the literal "rust-src path hash"), and `files_sha256` (sha256 over sorted `relative path \0 sha256(content)` lines of every measured file), which identifies the measured sources independently of where they live.
- **Commit check:** a rust-src with `git-commit-hash` beside `library/` (rustc source tarball, the Nix rust-src) must match `rustc -vV` commit-hash; else it is refused (explicit `--rust-src` → unknown size; packaged default → skipped). The rustup component has no such file, so it is trusted as the sysroot's own.
- **rust-src lookup order:** `--rust-src`, `FORMAL_COVERAGE_RUST_SRC`, the sysroot component, then `FORMAL_COVERAGE_DEFAULT_RUST_SRC` (set by the Nix wrapper; commit must match). The path is canonicalized: through a symlink, cargo looks for std's workspace above the link (found this repo's Cargo.toml: "member of the wrong workspace").
- **Whole-crate (mode and fallback):** crates in std's `library/Cargo.lock` closure from `std` and the panic runtime (dev and all-target edges included: fail toward counting), each crate's directory `.rs` files plus files its lib root reaches through `#[path]` (`module_files::resolve`, which pulls in core's `stdarch` and `portable-simd`). A vendored crate that cannot be found has unknown size, so std is unknown.
- **linked-lines:** rows under `/rustc/<commit>/library/` (prebuilt std) or the local rust-src, plus `/rust/deps/NAME-VERSION/` (std's vendored crates). A `/rust/deps/` crate with the same name and version as a runtime dependency is skipped: v1.5 dependency sizing already credits `/<name>-<version>/` paths to that dependency, so counting it again would double count (existing dependency attribution left unchanged). Non-`.rs` rows → `non_rust_linked_lines`, informational line only. When the binary has no first-party rows, dependencies still fall back as before but the line table is passed to std (a prebuilt std carries line tables).
- **Library API:** `Options::count_standard_library` (default false), `rust_src`, `default_rust_src`, `standard_library_target_dir`; the CLI sets counting on and reads the two env vars. Existing library-level tests are unaffected; all CLI tests now count std (they pass unchanged; they share `FORMAL_COVERAGE_STD_TARGET_DIR=$CARGO_TARGET_TMPDIR/standard-library`).
- **SLoC cache + dev opt-level:** std is ~400k SLoC (aarch64 core alone 227k, mostly stdarch's generated NEON intrinsics). Release: 31 s cold for this repo's report, 6 s warm with a per-file SLoC cache keyed by content sha256 (`sloc-cache-<kit version>.json` in the std target dir). A debug build took 3 min 13 s even with optimized deps; `[profile.dev] opt-level = 1` brings it to 37 s at about +11 s build time. Both logged as forced by test time, not by results.

2026-12-03 M1 container attempt 1 (rust:1.98.0-bookworm arm64, `docker run --rm`, --cpus 6 --memory 4g, after the resource wait cleared at 00:43): rustup 1.95.0 + rust-src installed in a bind-mounted RUSTUP_HOME under target/m1. **rustup's rust-src for 1.95.0 has no `library/vendor`**, so the offline build-std failed for all four target/panic cases ("failed to get `cfg-if`"). Locally, rustup rust-src 1.97.1 and 1.100.1 do ship `library/vendor`. Consequence: a rustup toolchain older than that gets the labelled whole-crate fallback (the kit never fetches std's crates from the network). scratch-server's measured toolchain is nixpkgs rustc 1.95.0 (commit 59807616e, the same commit as rustup 1.95.0), whose Nix rust-src (nix/rust-src.nix) carries the vendored crates from the rustc source tarball. Attempt 2 uses that rust-src in the container.

2026-12-03 M3 Nix:
- nix/rust-src.nix extracts `library/`, `git-commit-hash`, `version` and the 33 crates.io packages pinned by library/Cargo.lock from `rustc.unwrapped.src` (rustc-1.95.0-src.tar.gz, whose top-level vendor/ holds compiler and library crates), 31 s. nixpkgs' `rustPlatform.rustLibSrc` has no vendor dir, so it cannot be used offline.
- The package's check phase sets FORMAL_COVERAGE_RUST_SRC to it; postInstall wraps the binary with `--set-default FORMAL_COVERAGE_DEFAULT_RUST_SRC`, used only when the sysroot has no rust-src and the consumer's rustc commit matches. `nix build .#formal-coverage`: check phase (release, `--include-ignored`) 231 passed, 0 failed, std tests sized with the Nix rust-src. The installed binary on a test crate: nixpkgs rustc 1.95.0 → compiled-files 336,168 SLoC; rustup rustc 1.100.1 → its own sysroot rust-src, compiled-files 401,313 SLoC; neither needed any setup. `nix flake check --all-systems --no-build` evaluates all four systems. `coverageTotals` gets std through the same wrapped package (std does not enter receipts).
- Cargo's `__CARGO_TESTS_ONLY_SRC_ROOT` is honoured by nixpkgs cargo 1.95.0 (verified: the error paths named the overridden library).

2026-12-03 M3 scratch-server (read-only): clone of ~/src/scratch-shipped 51702bd at target/m3/scratch; nothing in scratch-shipped touched.
- `nix build .#coverage` with its own pin (formal-coverage d440e29, v1.13.0) **failed** after 45 min: the bertie-tls 1362c09 receipt derivation's F* run on aarch64-darwin (source-built F*, fstarJobs 1) fails `Bertie_tls.Tls13formats.Rfc8446_spec.fst` (exit 1), so scratch's `test "$(cat ${receipt}/verify.exit)" = 0` aborts the coverage build. The same module failed identically in the concurrent build against this branch (stopped there). bertie and scratch-server's darwin F* path are out of scope; CI (x86_64-linux, Bertie CI's F* release binary) is where 5,173 / 232,470 came from.
- Substitute harness, target/m3/wrap/flake.nix: scratch's own `coverage` derivation via `.override { withReceipt = false; }` (an existing parameter of nix/coverage.nix), once with scratch's pinned kit (old) and once with `inputs.scratchNew.inputs.formal-coverage.follows` = this branch at 4f0fcaf (new). Both use nixpkgs rustc 1.95.0, aarch64-apple-darwin, compiled-files, panic = abort (scratch's release profile).
  - old: no Shipped tree without receipts; whole tree = summary.all.security_relevant = 226,927 SLoC, proven 887 (0.39%).
  - new: Standard library counted with no setup (packaged rust-src, commit match), compiled-files, 20 crates, 336,168 SLoC; Shipped tree 887 / 213 / 0 / 561,995 = 563,095, proven 0.16%. summary, summary_default_rules and units byte-identical old vs new (same summary.all 226,927).
  - std crates: core 169,112 (304 files); std 41,836 (229); gimli 28,080; object 25,432; alloc 23,834; compiler_builtins 17,062 (174); libc 8,764; hashbrown 8,630; memchr 5,270; miniz_oxide 2,014; rustc_demangle 1,954; addr2line 1,864; std_detect 1,019; rustc_literal_escaper 454; unwind 436; adler2 216; cfg_if 142; panic_abort 41; rustc_std_workspace_core/alloc 4 each.

2026-12-03T03:01-05:00 M1 Linux spike, attempt 3 (attempt 2 was a spike-script bug: it looked for vendor/ inside library/ and did not set `__CARGO_TESTS_ONLY_SRC_ROOT`, so cargo read rustup's vendor-less rust-src; fixed to what the kit does). Container from the local rust:1.98.0-bookworm arm64 image, `docker run --rm --name fc-std-spike --cpus 6 --memory 4g --memory-swap 4g`, started only after the resource wait loop (2-minute polls) showed no fc-verify / release-nix / accept-bertie container: queued 23:51 → 03:01 behind another agent's back-to-back fc-verify-fstar containers. Toolchain: rustup 1.95.0 aarch64-unknown-linux-gnu (`rustc 1.95.0 (59807616e 2026-04-14)`, commit 59807616e1fa2540724bfbac14d7976d7e4a3860 = scratch-server's nixpkgs rustc), rust-src = the Nix rust-src (nix/rust-src.nix output, same commit), probe crate per panic strategy, `RUSTC_BOOTSTRAP=1 __CARGO_TESTS_ONLY_SRC_ROOT=<library> cargo check --offline -Zbuild-std=std,panic_<p>` with the vendor source replacement. Logs and dep-info under target/m1 (git-ignored); SLoC from each library artifact's dep-info `.rs` files with the kit's `formal_coverage::sloc` (target/m1/sloc-tool), excluding proc_macro, the probe and the unused panic runtime.

| target | panic | build-std check | crates | files | SLoC |
| --- | --- | ---: | ---: | ---: | ---: |
| x86_64-unknown-linux-gnu | abort | 9.8 s | 20 | 1,048 | 385,789 |
| x86_64-unknown-linux-gnu | unwind | 9.6 s | 20 | 1,049 | 385,872 |
| aarch64-unknown-linux-gnu | abort | 9.0 s | 20 | 990 | 342,764 |
| aarch64-unknown-linux-gnu | unwind | 9.1 s | 20 | 991 | 342,847 |

scratch-server's shipped binary: x86_64-unknown-linux-gnu (CI's ubuntu-latest Nix build), release profile panic = "abort" → 385,789 SLoC. Crates (x86_64, abort): core 211,490 (358 files, incl. stdarch x86 intrinsics), std 43,299 (239), gimli 28,080, object 25,432, alloc 23,834, compiler_builtins 17,180 (176), libc 13,443, hashbrown 8,646, memchr 6,177, miniz_oxide 2,014, rustc_demangle 1,954, addr2line 1,864, std_detect 1,079, rustc_literal_escaper 454, unwind 436, adler2 216, cfg_if 142, panic_abort 41, rustc_std_workspace_core 4, rustc_std_workspace_alloc 4. Unwind adds panic_unwind's 124 SLoC for panic_abort's 41.

Faithfulness check: the kit itself (Nix package built from this branch, nixpkgs rustc 1.95.0, on the Mac) with `--target x86_64-unknown-linux-gnu` reports compiled-files 385,789 SLoC in 1,048 files, identical to the Linux container: std's compiled files depend on the target, not the host, and build-std needs no prebuilt target std. dep-info gives faithful compiled-files sizes; no escalation.

M3 projection for scratch-server's CI configuration (x86_64-linux Nix build, bertie receipt as before): std adds exactly 385,789 unverified lines and changes nothing else, so the Shipped tree goes from 5,173 proven / 232,470 = 2.23% to 5,173 / 618,259 = 0.84%. Not measured end to end on x86_64-linux (no Linux Nix builder here; the darwin full build fails in bertie's F*, see M3).
