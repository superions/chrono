# Phase 1 — Chrono 0.4 maintenance candidate

This is an independent working plan for [superions/chrono](https://github.com/superions/chrono).
The goal is a reviewable, unpublished 0.4 maintenance candidate built from
[Chrono 0.4.46](https://github.com/chronotope/chrono/commit/99a1d562396591b6b6785c976a902596aa1a0d27).
Upstream's [maintenance notice](https://github.com/chronotope/chrono/issues/1768)
still applies. This fork has no delegated authority over the upstream repository
or the crate on crates.io.

Keep the 0.4 public API, supported platforms, declared Rust 1.62 minimum,
feature names, default features and serialized representations compatible.
Document intentional corrections to observable behavior. Keep the 0.5 branch,
companion crates, new APIs and unrelated tooling outside this phase.

## Working in the fork

Keep branches, reviews and CI in **superions/chrono**. Target the fork's
`main` branch in every pull request. Upstream discussions stay read-only.
Phase 1 ends at a reviewed commit. Upstream submissions, release tags,
GitHub Releases and registry publication are outside its scope.

After P1-01, backlog review, CI repair and dependency review can run in
parallel. The CI owner integrates all workflow and manifest edits, including
those supplied by the dependency reviewer. After triage, the correctness
and time zone reviewers can work independently. The integrator owns the
combined candidate. A later regression reopens the affected item.

## Work packages

The [fork review](https://github.com/superions/chrono/pull/1) contains the
baseline and [item-by-item triage](https://github.com/superions/chrono/pull/1#issuecomment-7674851256).
Standalone validation and archive interchange pass for all three widths.
The rkyv 0.7 advisory still blocks P1-04 and final qualification. Independent
human review of the final candidate is outstanding.

The unpublished 0.4.47 candidate also corrects division and conversion of
signed durations. As of 2026-12-13 the newest 0.7 release (0.7.46) remains
affected. No patched 0.7 release is available. The [patched rkyv 0.8.17](https://docs.rs/crate/rkyv/0.8.17/source/Cargo.toml)
requires Rust 1.81 and uses a different archive API. Switching in a patch
would also break the Rust 1.62 commitment. Keep existing archive consumers on trusted input only
and plan an explicit data conversion. The independent 0.5 line omits this
optional integration. Neither line publishes or replaces the registry crate.

- [x] **P1-01 — Establish the baseline.**

  The integrator verifies the
  [0.4.46 package](https://crates.io/crates/chrono/0.4.46) against its registry
  checksum and compares its sources with the commit recorded in the archive.
  Account for fixes shipped since 0.4.45 and newer upstream changes before
  selecting patches. Separate failures in [tests](https://github.com/chronotope/chrono/actions/runs/48594940555),
  [lint](https://github.com/chronotope/chrono/actions/runs/48594940581) and
  [coverage](https://github.com/chronotope/chrono/actions/runs/48594940378)
  by cause. Confirm each failure against the baseline or record why it no
  longer reproduces. Distinguish cancelled jobs from executed tests. Record
  toolchains, dependency resolution and affected targets in the fork review.
  Reuse verified results for unchanged inputs.

- [x] **P1-02 — Triage upstream work and existing forks (after P1-01).**

  The backlog reviewer takes a dated snapshot of open upstream
  [issues](https://github.com/chronotope/chrono/issues?q=is%3Aissue+is%3Aopen)
  and [pull requests](https://github.com/chronotope/chrono/pulls?q=is%3Apr+is%3Aopen).
  The initial inventory on 2026-12-13 was 157 issues and 34 pull requests.
  Reconcile the current counts and link duplicates. For each item record
  its disposition and a short reason in the fork's review discussion.
  Prioritize demonstrated correctness, security and build failures. Separate
  already integrated work, reports awaiting reproduction and later proposals.
  Include the closed reports referenced below. Compare candidate patches
  from [Sad Chrono](https://github.com/sadco-io/sad-chrono),
  [IronChrono](https://github.com/nervosys/IronChrono) and the
  [Kaeru backports](https://github.com/kaeruglobal/chrono/tree/c4eeff68975541085bd3a0aae93112991a9d9af0)
  with the baseline. For each accepted fix, identify its owner in P1-03
  through P1-06, affected versions, original authors, source revision,
  applicable license and expected behavior. Reopen any completed item that
  gains an accepted fix. Keep sensitive security details out of public
  discussions.

- [x] **P1-03 — Restore reliable CI (after P1-01).**

  The CI owner repairs
  [tests](.github/workflows/test.yml), [lint](.github/workflows/lint.yml)
  and [coverage](.github/workflows/codecov.yml) at their failure points.
  Start with three uses of a deprecated constant in doctests
  ([upstream PR 1825](https://github.com/chronotope/chrono/pull/1825)).
  Reproduce the Serde resolution failure on Rust 1.62. Use compatible versions
  in the minimum-version job and exercise current dependencies separately
  on stable. Keep warning checks and the existing target matrix intact.
  Require successful doctests, formatting, Clippy, documentation and coverage
  generation in the fork. Keep coverage generation mandatory even when
  the external upload lacks credentials. Verify the checks on a fork pull
  request and distinguish a skipped upload from a failed report. Track
  advisory failures separately in P1-04.

- [ ] **P1-04 — Resolve feature and advisory failures (after P1-01).**

  The dependency reviewer checks the public features in [Cargo.toml](Cargo.toml)
  against the feature matrix. Cover `rkyv-validation` on its own
  ([upstream issue 1835](https://github.com/chronotope/chrono/issues/1835))
  and with each supported archive width separately. With validation alone,
  the library must compile without enabling an archive backend. With both
  enabled, test rejection of malformed data for each supported width.
  Check archived data in both directions against 0.4.46 for matching features.

  **Known blocker for qualification.** Trace [RUSTSEC-2026-0235](https://rustsec.org/advisories/RUSTSEC-2026-0235.html)
  through the optional rkyv 0.7 integration. Distinguish dependency presence
  from exposure through a particular archive type. The advisory lists a fix
  in 0.8.17 and identifies 0.7 as unsupported. Check for a compatible fix
  before changing dependencies. Adding 0.8 alongside 0.7 leaves the original
  finding open. Require a passing advisory check without broadening the
  exceptions in [deny.toml](deny.toml). If no compatible fix exists, keep
  P1-04 open and present the impact on existing archives, users and compiler
  support for a separate decision.

- [x] **P1-05 — Correct bounded arithmetic and parsing defects (after P1-02).**

  The correctness reviewer starts with [TimeDelta](src/time_delta.rs).
  Verify that `TimeDelta::MAX.checked_mul(2)` returns `None` and that valid
  products at both boundaries retain their nanoseconds. Compare the
  [focused fix](https://github.com/portlandhodl/chrono/commit/a10f69c109e262cbf5010064c769a1a41edfce98)
  with [Sad Chrono's implementation](https://github.com/sadco-io/sad-chrono/blob/v0.4.48/src/time_delta.rs).
  Evaluate [offset parsing](https://github.com/chronotope/chrono/pull/1801)
  in [src/format](src/format) with second-precision offsets, malformed input
  and a following seconds field. Preserve existing valid field boundaries.
  Keep fixes separate. Each accepted correction needs a regression case
  that fails on the baseline and passes with the fix.

- [x] **P1-06 — Align local time behavior across platforms (after P1-02).**

  The time zone reviewer compares [Unix](src/offset/local/tz_info),
  [Windows](src/offset/local/windows.rs) and the [shared local time tests](src/offset/local/mod.rs).
  Reconcile [PR 1626](https://github.com/chronotope/chrono/pull/1626),
  [issue 1828](https://github.com/chronotope/chrono/issues/1828),
  [Sad Chrono's transition logic](https://github.com/sadco-io/sad-chrono/pull/18)
  and [IronChrono's boundary cases](https://github.com/nervosys/IronChrono/commit/2a977ac1b7e4862d87eedd7da32f8b1d39d60b51).
  Derive expected results from known UTC transitions and offsets using
  [TZif transition semantics](https://www.rfc-editor.org/rfc/rfc9636.html#section-3.2).
  Check one nanosecond before, at and one nanosecond after each boundary.
  For a one-hour jump from 02:00 to 03:00, 02:00 is absent and 03:00 is
  unique. For a repeated 02:00 hour, 02:00 has two instants in chronological
  order and 03:00 has one. Every returned instant must map back to the input.
  Include a non-hour shift and a fixed-offset control. Cover both explicit
  TZif transitions and future rules. Evaluate the remaining
  [TZif length checks](https://github.com/chronotope/chrono/pull/1812)
  on 32-bit and 64-bit targets. Malformed input must fail without a panic.

- [ ] **P1-07 — Qualify the integrated candidate.**

  Begin integration after P1-03, P1-05 and P1-06. Run independent
  comparisons while P1-04 is open. Close only after all six preceding items
  pass on compatible inputs.

  The integrator compares the candidate with 0.4.46 for public API, feature
  availability and downstream source compatibility. Verify Serde text and
  timestamp representations, archive compatibility and representative
  PostgreSQL/SQLx and GraphQL timestamp round trips with public fixtures.
  Check UTC, offsets, negative timestamps and fractional precision. Account
  for each consumer's documented precision. Keep consumer dependencies out
  of the published library.

  Require passing GitHub Actions on the candidate commit for Linux, macOS,
  Windows, WebAssembly, `no_std`, cross-target builds, 32-bit tests, the
  existing Rust toolchain matrix, lint, dependency policy and coverage.
  Distinguish compile-only targets from executed tests. Inspect the package
  contents and verify the unpacked candidate in isolation under the existing
  crate name. Confirm all required sources, licenses and notices are included.
  Keep all registry operations read-only. Summarize the exact commit,
  fixes, behavior changes, attribution, compatibility results, CI links
  and deferred work in the final fork pull request. Require an independent
  human review of that commit, with all blocking feedback resolved.

## Review standard

Review small diffs before running expensive jobs. Preserve original authorship,
license terms and attribution when adapting contributions. Reuse existing
regression suites and add focused cases for confirmed gaps. Update affected
API documentation and examples with each fix. Review the corrected diff again
and repeat checks whose inputs changed. Record corrections alongside the
relevant review. Check an item only when its acceptance criteria are met.
