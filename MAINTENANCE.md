# Maintaining Chrono 0.5

The current 0.5.x line of [superions/chrono](https://github.com/superions/chrono)
receives fixes. Releases are Git tags and GitHub Releases. Keep both manifests
non-publishable. The old 0.4 development branch is historical.

## Compatibility commitments

- Keep Rust 1.85, the default features and the dependency-free core. Preserve
  public APIs, accepted feature combinations and documented wire formats in
  0.5.x. Breaking changes require a new minor line and migration notes.
  `unstable-locales` is experimental and `__internal_bench` is private.
- Retain deprecated APIs used by 0.4 callers for this line. When proposing
  removal, provide a replacement and test downstream use first. The deliberate
  0.4 breaks and unsupported archive formats are listed in [MIGRATION.md](MIGRATION.md).
- Maintain one implementation. The optional bridge only forwards supported
  features and re-exports types. Keep its 0.4.47 compatibility selector and
  increment the bridge build suffix when its contract changes. Cargo ignores
  build metadata in version requirements. Pin both packages to the same Git
  revision and verify their identities with `ci/check-downstream.sh`.
- Exercise Linux, macOS and Windows, timezone transitions, WebAssembly and
  no_std with [the test matrix](.github/workflows/test.yml). Cross-compilation
  alone does not establish runtime support on a device.

## Regular review

[Maintenance](.github/workflows/maintenance.yml) checks the API on pull requests
and main. Each Tuesday at 04:27 UTC it also checks advisories against fresh
dependency resolution. The workflow can be started manually. Review failures
and weekly Dependabot proposals. Keep historical versions in `ci/compat`
fixed so a dependency refresh cannot silently replace a migration baseline.

Check [upstream issues](https://github.com/chronotope/chrono/issues), changes
and advisories for inherited defects before each release. Reproduce relevant
cases on the fork, including negative timestamps, leap seconds, local time
ambiguities and platform clock limits. Add regression cases for confirmed
defects. Follow [SECURITY.md](SECURITY.md) for private reports.

## Releasing a patch

1. Update the version, citation, examples, fixtures and changelog together.
   Compare with the last stable tag using `bash ci/check-api.sh` in a full
   clone with cargo-semver-checks installed. Review trait bounds, feature
   forwarding and behavior separately. Semver checks cannot establish these.
2. Run the wire fixture and database job. One tests independent 0.4
   readers and writers. The other exercises shared 0.5 types in real consumers.
   For changes on hot paths compare the relevant Criterion cases in
   `bench/Cargo.toml` with the previous release on the same host and toolchain.
3. Require passing tests, lint, packaging, API and documentation checks.
   Integrate the reviewed commit into main and verify the Pages deployment.
   Tag the tested commit with an annotated `v0.5.N` tag and push the tag
   to this fork. Verify a fresh Git consumer resolves the tagged packages
   before creating the GitHub Release with migration and security notes.
4. Never move a released tag. If a regression escapes, flag the affected
   release, advise consumers to restore the previous Git pin and lockfile
   where safe, and ship a corrected patch with a regression test.
