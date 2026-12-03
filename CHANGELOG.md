# Changelog

## 1.14.1 — 2026-12-03

The Nix package build no longer runs the timing test that requires a
7,000-unit report to finish in under two seconds. Projects that build
formal-coverage with Nix on busy shared CI runners saw it fail (about five
seconds while Nix compiled other packages alongside it), which failed the whole
build. That measured the machine's load, not formal-coverage. Every other test
still runs in the Nix build, and the timing test is still there to run by hand
as the release performance check
(`cargo test --release --test performance -- --ignored`).

## 1.14.0 — 2026-12-03

The Rust standard library is now counted. It is linked into every binary but
appeared nowhere, so the Shipped tree's "total" overclaimed. Every report now
measures `core`, `alloc`, `std`, the crates std depends on and the shipped
panic runtime, one entry per crate with `origin: "rust-std"`, all
`unverified`, in a new `standard_library` section and a `standard_library`
row of the Shipped tree that its total includes. With std counted, every
report has a Shipped tree, receipts or not. In compiled-files mode the files
come from the dep-info of a `cargo check -Zbuild-std` of an empty probe crate
for the report's target (measurement only); linked-lines mode reads std's
DWARF rows and lists non-Rust linked lines on a separate informational line.
If build-std fails, std is sized whole-crate from rust-src with a warning;
without rust-src its size is unknown and security gates fail. JSON records
the toolchain commit, a rust-src path hash and a digest of the measured
files. `[standard_library] count = false` with a reason turns it off.

First-party totals, `summary`, `summary_default_rules`, proof ratios, units,
dependencies and inputs are byte-identical with std counted or not; only
the Shipped tree changes. New flag `--rust-src DIR`. The Nix package carries
rust-src for its own rustc, so `nix build` consumers count std with no setup.
Debug builds now use `opt-level = 1` (std sizing tokenizes about 400k lines).

## 1.13.3 — 2026-11-29

The coverage ratchet now reads maintainer exceptions only from a line that is
exactly `## Exceptions`. Before, a mention of that text anywhere in COVERAGE.md,
even inline in prose, was taken as the table, so a valid row below it was never
seen. Two such heading lines are now an error, and the measured-coverage markers
likewise count only at the start of a line outside code blocks. When the ratchet
fails and no exception applies, the failure now says why: no heading, an empty
table, no row for this range's commits, or an incomplete row.

## 1.13.2 — 2026-11-28

A function with a long hax proof attribute (for example an `fstar::before` raw
string) could get a huge line count: blank lines inside the string counted as
proof lines but not as code lines, and taking more proof lines out than there
were code lines wrapped the count around. Proof lines now count only lines
that also count as code, so a function's count can no longer go below zero; if
it ever would, the run stops with an error naming the function. The coverage
ratchet now rejects a recorded baseline or a measurement whose line count for a
function is larger than the function itself, says which record is invalid,
and asks for it to be re-recorded.

## 1.13.1 — 2026-11-28

The coverage action now shows the failure reason on the GitHub run page and in
the job summary. It shortens long lines in the displayed log and keeps the full
build and coverage logs in the artifact.

## 1.13.0 — 2026-11-26

New features; existing numbers and ratchet inputs do not change.

- **`report --totals-json FILE --totals-source SOURCE`** writes a line-total
  receipt for the single `[ship]` package: its first-party security runtime
  lines in four buckets (proven = proven, proven-bounded, proven-extracted,
  proven-upstream; tested; trusted; unverified = unverified and hazard), the
  bucket map, the kit version and binary sha256, the package id (name,
  version, `git+URL#FULL-REV` or `checksum:SHA256`, resolved features,
  target), the evidence used and the sha256 of the full JSON report. The
  bytes are deterministic and contain no paths. It is refused when `[ship]`
  is missing, names more than one package or is not confirmed by the build,
  when an input has a TODO reason or no reason (schema 2), when files are
  unparseable, and, inside a git checkout, when the measured files have
  uncommitted changes or HEAD is not the claimed rev.
- **`report --dependency-totals RECEIPT...`** counts dependency receipts in
  a new informational **Shipped tree** section (JSON `shipped_tree`,
  Markdown table) and adds `receipt` to each matched `dependencies[]` entry.
  It enforces: one receipt per package id; source, resolved features and
  target equal to this build's (`cargo metadata`, `Cargo.lock`); the same kit
  version; a compiled-files dependency size equal to the receipt's
  `shipped_files_sloc`; and no more claimed lines than that size. Compiled
  lines outside the receipt count as unverified. Without receipts the report
  is unchanged; with them, only the two additions differ.
- **`--ship-features a,b`** replaces `[ship] features` for one run, so a
  package can be measured with the feature set a consumer builds.
- **Nix flake.** `nix build`, `nix run` and the pinned `hax-fstar` shell;
  the flake takes its version from `Cargo.toml`.
- **`lib.<system>.coverageTotals`** builds a receipt in Nix: vendored
  `Cargo.lock` dependencies (`cargoHash`), the package's own verification
  script offline with the pinned hax/F*/Z3, then `report --totals-json`.
  Receipt derivations are never substituted from a binary cache. On
  bertie-tls main (380c23f, default features) its buckets equal the numbers
  CI recorded: proven 4063, tested 253, trusted 161, unverified 553.

## 1.12.4 — 2026-11-26

Both changes below are **measurement changes**. They move lines between
runtime and test code; neither changes proofs.

- **Measurement change: `#[path]` modules are followed.** Out-of-line module
  files are now located from every target root as rustc locates them,
  including `#[path = "..."]` on `mod` items and inline modules and the
  mod.rs vs non-mod-rs directory rules. A `#[path]` file takes the
  attributes of the declarations that load it, so the units of
  `#[cfg(test)] #[path = "x.rs"] mod x;` are test code (`test_evidence:
  cfg-test`). Before, they counted as runtime. A file loaded by several
  declarations is test only if every one is. A `#[path]` that points outside
  the measured workspace sources, at a missing or unreadable file, back at an
  enclosing file, or at a file another declaration already loads is now a
  first-party file-scope hazard and fails the gate, as is a
  `#[cfg_attr(.., path = ..)]`, which is not followed. A `#[path]` into
  another workspace member's sources is followed. Unit ids keep their
  file-path module names.
- **Measurement change: a possibly shadowed bare `#[test]` is not trusted.**
  A bare `#[test]`/`#[bench]` counts as the built-in only when no `use` in
  its module, or in an enclosing fn or impl body, can bind the name: no
  `use x::test;`, no `use x::y as test;`, no `use x::test::{self};`, and no
  glob except from `std`, `core` or `alloc`. Globs such as `use super::*`
  count, because they import the parent's imports. A new `mod` starts clean,
  except for `#[macro_use] extern crate x;` at the crate root, which applies
  everywhere. Without built-in evidence the function needs `#[cfg(test)]` or a
  test target to count as test code. Otherwise it is runtime and the report
  warns `<unit>: unrecognized test attribute; measured as runtime`.
- Measured impact against 1.12.3 (first-party security SLoC,
  proven/tested/unverified/total, compiled-files, no prover logs):
  bertie-tls main is unchanged at 0/1578/3454/5032. Its 25 `use super::*` test
  modules switch from `builtin-attribute` to `cfg-test` evidence and stay test.
  scratch-server goes from 0/824/886/1710 to 0/666/700/1366: 48 units
  (344 lines) of its `#[cfg(test)] #[path]` test provider
  (`src/tls_test_provider.rs`, `src/record_tests.rs`) leave runtime, and its
  test code grows from 2633 to 2977 lines. The five
  `record_tests::stage15_*` tests stay test. The six kit fixtures are
  unchanged. Per-unit list: `dev/v1124/impact.md`.

## 1.12.3 — 2026-11-26

- The coverage ratchet treats a proven-share drop explained by deleted proven
  code as equal share when tested and unverified lines do not increase and no
  proven unit is demoted or excluded. Touched security code still requires a
  gain in functional lines. The allowance starts with a schema-2 merge-base
  baseline containing unit identities, statuses and sizes.
- **Measurement change: test-code classification.** Before, any attribute
  whose path ended in `test` marked a function as test code and left it out of
  runtime totals. That included a pass-through `#[attrs::test]`, which leaves
  the function in the release binary. A function now counts as test code only
  with structural evidence that it cannot be in a non-test build: the built-in
  `#[test]`/`#[bench]` (including the `core`/`std::prelude::*::test` paths), an
  enclosing `#[cfg(test)]` at any depth, or an integration-test/bench target.
  Other `…::test` attributes (`tokio::test`, `attrs::test`) count only when
  one of those also holds. Otherwise the unit is measured as runtime and the
  report warns `<unit>: unrecognized test attribute; measured as runtime`.
  Each unit's JSON now records `test_evidence` (`builtin-attribute`,
  `cfg-test`, `test-target` or `none`). Measured impact: none on bertie-tls
  main (tested/unverified/total 1578/3454/5032) or scratch-server
  (824/886/1710), and none on the six kit fixtures. Only the fix-3
  counterexample changed: `example::authorize` (2 lines) is now runtime.
- The deletion allowance ignores an unmatched new unit only when its
  `test_evidence` is `builtin-attribute`, `cfg-test` or `test-target`. A real
  bertie-tls change that shortens a proven encoder and adds a `#[cfg(test)]`
  test now passes. Functional security lines go from 369 to 381. A proven
  function renamed, or moved into an unverified helper, still fails. A proven
  function moved into a `#[cfg(test)]` module passes only with a gain in
  functional proof depth.
- A failing coverage action now shows why. `ci/run.py` flushes the buffered
  report before writing `coverage FAIL: …` to stderr, so the verdict is the
  last line of `logs/ci-kit/coverage.log`. The action also prints the verdict
  line again after the `tail -n 40`. Before, the verdict could land above a
  long report and fall outside the tail, as it did in a bertie-tls PR #96 job.

## 1.12.2 — 2026-11-26

- Run from a git hook (for example a pre-push `cargo test`), the
  test suites inherited the hook's `GIT_DIR`, which overrides `git -C`. A
  fixture's `git add`/`commit` then committed onto the real branch, deleting
  every tracked file. Every test git command now goes through one helper per
  language (`tests/common/mod.rs`, `ci/tests/gitenv.py`). The helper removes the
  variables `git rev-parse --local-env-vars` lists, ignores global and system
  git config and commits as a fixed test identity. Kit scripts and kit code the
  tests run get the same cleaned environment. New regression tests point
  `GIT_DIR` (alone, and with `GIT_WORK_TREE` and `GIT_INDEX_FILE`) at a decoy
  repository and check that the decoy stays byte-identical.
- The baseline, receipt and badge publishers now clear inherited repository
  variables before running git in their temporary directories. A hook's
  `GIT_DIR` can no longer redirect a publisher's checkout or commit into the
  caller's repository. The publishers retain their configured HTTP auth headers.

## 1.12.1 — 2026-11-26

- `ci/run.py` (and so the coverage action) now refuses to compute a ratchet
  verdict when the checkout has uncommitted changes: tracked files modified,
  staged or deleted, or untracked files that are not git-ignored. It exits 1
  naming the workspace, the fix (commit first) and up to ten paths. Before, a
  local run on uncommitted edits measured them but took the change set from
  `base..HEAD`, so with HEAD at the base it saw no touched security code and
  printed `ratchet PASS`. This applies in both enforcement modes and both
  floor modes. The action's own `logs/ci-kit/build.log` and `coverage.log`
  are the only exemption. Anything a workflow writes into the checkout before
  the coverage action (prover outputs, receipts, dependency checkouts) must be
  git-ignored or written outside the checkout.

## 1.12.0 — 2026-11-26

- Recorded-floor fetches and publish actions now reset inherited GitHub HTTP
  headers before setting the job token, preventing duplicate Authorization
  headers when checkout persists credentials.

- The coverage action now defaults to reporting the ratchet without enforcing it.
  Existing projects that rely on the ratchet must add `enforce-ratchet: 'true'`
  when they adopt 1.12.0.

- At equal proven share, touched security code can now pass the ratchet by
  increasing proven security runtime lines in the two functional contract
  categories combined. Unverified lines still cannot increase. Recorded-mode
  PRs can use this rule once their main merge base has a depth-bearing record
  written by this version.

- Opt-in reuse of main's strict per-module F* checks for identical extracted
  inputs. Receipts bind the module/interface and full transitive project/library
  closure, tool identities, exact options, main commit and strict log slice.
  Fresh extraction/dependency analysis remain mandatory; `.checked` files never
  provide evidence. Main still checks every root strictly and uncached.
- Add the PR selector, dependency-context builder and main-only
  `publish-receipts` action. Data-branch records are append-only: identical bytes
  are a no-op, conflicting bytes fail. Publication uses GITHUB_TOKEN only.
- `report --fstar-reuse` independently verifies every reused record against
  current inputs and main's fetched data-branch record before granting credit.
  Mismatches fail closed with module/field diagnostics. Markdown labels fresh
  and reused module evidence and its main commit; equal coverage JSON stays
  identical. Added trust: main's protected receipt publisher and artifact chain.
  Default evidence rules, coverage schema and runtime dependencies are unchanged.

## 1.11.0 — 2026-11-25

- Honest contract depth. `safety-only` now covers every F* postcondition that only
  states lengths or integer ranges (about two thirds of what 1.10.0 called
  `functional` on bertie-tls), not just a missing one; `functional` needs a value fact.
  New `contract_reason` per definition (`no-postcondition`, `trivial`, `size-only`,
  `value`, `unparsed`); unreadable postconditions stay `safety-only` and are listed in
  a new report section.
- The self-consistency flag now works with current hax namespaces and is decided by
  resolving the functions a contract calls: first-party runtime callee and no proof-code
  callee. `contract_unresolved` lists names that did not resolve.
- New "Proof depth" table (Markdown, `summary.proof_depth`, kit COVERAGE.md section,
  `coverage_metrics.proof_depth`). No unit changes tier, status or SLoC; the proven share,
  proof ratio, badges and ratchet are unchanged. Recorded baselines stay valid.

## 1.10.0 — 2026-11-25

- Coverage CI: opt-in `floor: "recorded"` mode. A PR's ratchet compares its
  measurement with the one recorded for its merge-base commit on main, read from a
  data branch (`coverage-data`, file `baselines/<sha>.json`), so PRs no longer
  commit `coverage/baseline.json` or the measured section of `COVERAGE.md` and two
  PRs stop conflicting there. A missing recorded file fails closed, naming the
  commit; `bootstrap_baseline` covers the first adoption only.
- New `publish-baseline` action records each main push append-only (existing
  files are never overwritten) and refreshes `COVERAGE-MEASURED.md` on the data
  branch. Only that job needs `contents: write`; main is never written.
- Ratchet rules, arithmetic and the exceptions table are unchanged. The default
  `floor: "committed"` mode is byte-identical to 1.9.1 (checked by replay in
  [dev/v1100](dev/v1100/PROGRESS.md)).

## 1.9.1 — 2026-11-25

- Map five more hax naming forms back to Rust, each only when exactly one Rust
  candidate fits and the F* module is strictly verified: trailing numeric escapes
  (`name_2_`), typed trait instance records with explicit method bodies, interface
  instance records (kept trusted, guarded by a canary showing F* checks the body),
  and empty-segment inherent impl names (`impl__new`).
- Cfg twins stay unmapped with a visible reason when the receipt lacks the
  extraction cfg set. Ambiguity, unsupported generics or a failed type guard
  leave a definition unmapped with the reason in JSON and Markdown.
- Existing mappings retain precedence; new mappings cannot share a Rust unit
  with another definition. Interface records require the F* version checked by
  the [M0 canary](dev/v191/NOTES.md).
- On bertie-tls: 79.30% to 80.96% proven. See the
  [paired replay](dev/v191/compare.md).

## 1.9.0 — 2026-11-24

- Add a reusable, Python standard-library coverage CI kit extracted from bertie-tls:
  baseline/document checks, exact-rational git ratchet, configurable honest badge
  thresholds and informational proof-cost ranges.
- Add SHA-pinned composite coverage and main-only badge publication actions;
  the action pin also selects the measurement tool. Git state is the floor;
  missing base baselines fail closed. Only the publish job needs contents: write.
- Add kit tests, CI build/test workflow and documented consumer workflow.
- Measurement behavior and report format are unchanged from 1.8.5. Proof cost
  stays informational in the [CI kit](ci/README.md). See [Use in CI](README.md#use-in-ci).

## 1.8.5 — 2026-11-24

- Map numbered `impl_<N>__method` definitions only when the module's whole method
  group selects exactly one inherent Rust impl and the F* text mentions its
  `t_Type` token. Different numbered groups cannot select the same block; hax
  numbers do not encode source order. Trait impls are excluded.
- Keep ambiguous groups and missing type tokens unmapped, with reasons in JSON
  and Markdown. Preserve direct, named-type and uppercase value mappings.
- Apply existing evidence rules: strictly checked bodies can earn
  proven-extracted credit; interface-only methods remain trusted. See the
  [paired replay](dev/v185/compare.md).

## 1.8.4 — 2026-11-24

- Add optional `[ship]` scope for selected packages, normal workspace runtime
  dependencies and Cargo features. Exclude unrelated members and cfg-disabled
  files from all coverage and proof-cost totals; keep the full workspace scope
  when `[ship]` is absent.
- Retain tests and evidence from the full first-party inventory when assigning
  shipped units' tiers. Missing dep-info or a failed `cargo check` keeps uncertain
  code in scope with a warning.
- List excluded files, whole-file SLoC and would-be unit tiers under **Not
  shipped**. Scope is file-level; inline cfg-disabled code can still count.
  See the [paired replay](dev/v184/compare.md).

## 1.8.1 — 2026-11-21

- Classify first-party hax items whose own or enclosing cfg implies hax as
  standalone proof code in both ghost modes. Accepted F* credit marks them
  `verified`; uncredited units retain their status.
- Move cfg(hax) statements and blocks inside runtime functions to inline proof
  in `separate` mode; keep them runtime in `runtime` mode. Keep shared runtime
  lines runtime and count overlapping annotations once.
- Add `fstar_cfg_hax_sloc` and `fstar_cfg_hax_inline_sloc` to proof ratios and
  both-mode figures. Receipt grammar, evidence acceptance and thresholds are
  unchanged. See the [paired replay](dev/v181/compare.md).

## 1.8 — 2026-11-21

- Include proven-extracted runtime in the proof-ratio denominator and whitelisted
  hax/F* annotations in inline proof. Report annotations, strictly verified
  patch additions and hand-written F* proof files separately; report models as
  trusted assumptions outside the ratio.
- Use JSON report schema 4; configuration remains schema 2/3. Add
  `fstar_annotation_sloc`, `fstar_patch_sloc`, `fstar_file_sloc`, `fstar_model_sloc`,
  `proven_extracted_runtime_sloc` and `excluded_patch_hunks` to proof ratios and
  crate/module rows, with distinct `unknown_hax_paths` for review.
- Tier rules, receipt grammar and thresholds are unchanged. See the
  [release notes](docs/v1.8.md) and [paired replay](dev/v18/compare.md).

## 1.7.3 — 2026-11-21

- Exclude lines containing only Rust doc comments or explicit `doc` attributes
  from SLoC, including inline Verus ghost sizing. Other attributes and lines
  with real code still count.
- Correct measured sizes and coverage denominators; status-weighted totals and
  percentages can change. Tier rules, receipt grammar and thresholds are
  unchanged. See the [release notes](docs/v1.7.3.md) and
  [Bertie comparison](dev/v173/compare.md).

## 1.7 — 2026-11-02

- Add repeatable `--fstar-log LOG` for source-bound hax/F* receipts and a separate
  proven-extracted column that trusts hax extraction and never enters Verus
  proven coverage or its gates.
- Keep patched models and interface-only contracts trusted, without Rust proof
  credit. Report checked postconditions and a labelled self-consistency
  heuristic; agreement with one's own parser does not establish external format
  conformance. See the [receipt contract](docs/evidence.md#haxf-receipts-v17)
  and [Bertie survey](docs/survey.md).

## 1.6 — 2026-10-31

- Add the proof cost ratio and default `--ghost-lines separate` mode for supported
  Verus ghost constructs; keep mixed lines runtime and offer `runtime` mode.
  Show both-mode proven runtime figures, standalone/inline proof, security and
  all-first-party headlines, crate/module rows and separate bounded runtime.
  Unattributed root proof contributes to crate and overall totals.
- Add the default inclusive 1.0–10.0 range, schema-3 `[proof_ratio]` configuration,
  `--proof-ratio-range MIN:MAX` overrides and `--no-proof-ratio-gate`. Report the
  range, source, reason and status; a zero denominator is `n/a`.
- Fail the first-party security ratio gate outside the range; module exceptions
  are warnings. Retain coverage, completeness, hazard and input-reason checks.
  The ratio measures syntactic cost, not specification quality or difficulty.
