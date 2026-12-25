#!/bin/bash
set -euo pipefail

references=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

neutral_tones() {
    printf 'use crate::tone::Tone;\n\npub const TONES: [Tone; 22] = [Tone::NEUTRAL; 22];\n' > "$1/src/species/tones.rs"
}

mkdir "$work/probe"
cp -R "$root/src" "$root/Cargo.toml" "$root/Cargo.lock" "$work/probe/"
neutral_tones "$work/probe"
python3 "$root/tools/patch_probe.py" "$work/probe"
cargo build --release --quiet --manifest-path "$work/probe/Cargo.toml"
python3 "$root/tools/fit_palette.py" "$work/probe/target/release/ladybug-gen" "$references"

neutral_tones "$root"
cargo build --release --quiet --manifest-path "$root/Cargo.toml"
"$root/target/release/ladybug-gen" stills "$work/stills"
python3 "$root/tools/fit_tones.py" "$references" "$work/stills"
cargo build --release --quiet --manifest-path "$root/Cargo.toml"
