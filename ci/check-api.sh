#!/usr/bin/env bash
# Compare the public library with the latest stable release on this line.
set -euo pipefail
cd "$(dirname "$0")/.."
baseline=$(git tag --merged HEAD --sort=-version:refname --list 'v0.5.*' |
    awk '/^v0\.5\.[0-9]+$/ && !found {print; found=1}')
# Before the first tag, protect the API already exercised by alpha consumers.
baseline=${baseline:-28d12d185ae64cc04739494e9b6feaf7f814e057}
echo "Chrono public API baseline: $baseline"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch"/{baseline,current}
# Both manifests are named chrono. Give cargo-semver-checks only the core
# in each tree so it cannot mistake the migration bridge for the library.
files=(Cargo.toml src README.md MIGRATION.md LICENSE.txt CITATION.cff)
git archive "$baseline" -- "${files[@]}" | tar -xf - -C "$scratch/baseline"
cp -R "${files[@]}" "$scratch/current/"
cd "$scratch/current"
compare() {
    cargo semver-checks --baseline-root "$scratch/baseline" --release-type patch "$@"
}
compare --only-explicit-features
compare --default-features
compare --only-explicit-features --features clock,wasmbind,serde,num-traits,defmt,arbitrary
