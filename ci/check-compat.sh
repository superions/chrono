#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# A version mismatch can silently leave a Cargo patch unused. Verify the only
# Chrono package in the consumer graph before exercising each side of the swap.
probe() {
    local source=$1 fixture=$2 width=$3
    shift 3
    local args=(--manifest-path "ci/$fixture/Cargo.toml")
    if [[ -n $width ]]; then
        args+=(--features "$width")
    fi
    if [[ $source == candidate ]]; then
        args+=(--config "patch.crates-io.chrono.path='$PWD'")
    fi
    cargo metadata --format-version 1 "${args[@]}" |
        jq -e --arg source "$source" --arg manifest "$PWD/Cargo.toml" '
            [.packages[] | select(.name == "chrono")] |
            length == 1 and (.[0] |
                if $source == "candidate" then
                    .source == null and .manifest_path == $manifest
                else
                    .version == "0.4.46" and .source == "registry+https://github.com/rust-lang/crates.io-index"
                end)' >/dev/null
    cargo run --locked "${args[@]}" -- "$@"
}

case ${1:-} in
    archives)
        for width in rkyv-16 rkyv-32 rkyv-64; do
            probe release archives "$width" "$tmp/release"
            probe candidate archives "$width" "$tmp/candidate" "$tmp/release"
            probe release archives "$width" "$tmp/release" "$tmp/candidate"
        done
        ;;
    consumers)
        probe release compat ""
        probe candidate compat ""
        ;;
    *) echo "Usage: $0 archives|consumers" >&2; exit 2 ;;
esac
