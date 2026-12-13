# Security policy

Security fixes for this fork target the current 0.5.x line on GitHub.
Use the latest patch and check the commit recorded in your Cargo lockfile.
The experimental 0.4 branch and upstream registry packages are outside
this fork's support window.

## Report a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/superions/chrono/security/advisories/new).
Include the commit or tag, target, enabled features and a minimal example
using synthetic data. Omit credentials and private application data.
Keep details private until a coordinated disclosure is ready.

Maintainers reproduce the report on the affected release, identify affected
versions and features, prepare a fix and regression test, and coordinate
disclosure through the advisory. If upstream code is affected, coordinate
privately with its maintainers as well.

## Legacy archives

The 0.5 library and its optional compatibility bridge do not read rkyv archives.
See [legacy migration](MIGRATION.md#legacy-archives) before moving existing
data. Review advisories affecting the code inherited from upstream even
when a registry scanner does not identify a Git dependency.
