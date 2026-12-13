#!/usr/bin/env bash
# Consumers may keep their 0.4 requirement, but every timestamp must come from 0.5.
set -euo pipefail
cd "$(dirname "$0")/.."
manifest=ci/downstream/Cargo.toml
cargo metadata --format-version 1 --manifest-path "$manifest" |
    jq -e --arg root "$(pwd -P)" '
        [.packages[] | select(.name == "chrono")] as $chrono |
        ($chrono | sort_by(.manifest_path)) as [$core, $bridge] |
        if ($chrono | length) == 2 and
            $core.version == "0.5.0" and $bridge.version == "0.4.47+bridge.2" and
            $core.manifest_path == ($root + "/Cargo.toml") and
            $bridge.manifest_path == ($root + "/compat/chrono-04/Cargo.toml") and
            [.resolve.nodes[] | select(.id == $bridge.id) | .dependencies[]] == [$core.id] and
            all(.packages[]; .name != "rkyv")
        then true else error("Expected the local 0.4 bridge, only the local 0.5 core and no rkyv") end
    ' >/dev/null
cargo run --locked --manifest-path "$manifest"
