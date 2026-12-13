#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for width in rkyv-16 rkyv-32 rkyv-64; do
    run=(cargo run --manifest-path ci/archives/Cargo.toml --features "$width")
    "${run[@]}" -- "$tmp/release"
    "${run[@]}" --config "patch.crates-io.chrono.path='$PWD'" -- "$tmp/candidate" "$tmp/release"
    "${run[@]}" -- "$tmp/release" "$tmp/candidate"
done
