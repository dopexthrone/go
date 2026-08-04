#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
trusted_tag=${1:-blueprint-m8-v0.9.0}
proof_root=$(mktemp -d)
trap 'rm -rf "$proof_root"' EXIT

trusted_root="$proof_root/trusted"
candidate_root="$proof_root/candidate"
mkdir "$trusted_root" "$candidate_root"
git -C "$root" archive "$trusted_tag" | tar -x -C "$trusted_root"
git -C "$root" archive HEAD | tar -x -C "$candidate_root"

cargo build --manifest-path "$trusted_root/Cargo.toml" --bin blueprint --quiet
cargo build --manifest-path "$candidate_root/Cargo.toml" --bin blueprint --quiet
trusted_bin="$trusted_root/target/debug/blueprint"
candidate_bin="$candidate_root/target/debug/blueprint"

compare_pair() {
    local label=$1
    local subcommand=$2
    "$trusted_bin" --root "$trusted_root" $subcommand > "$proof_root/${label}-trusted.json"
    "$candidate_bin" --root "$trusted_root" $subcommand > "$proof_root/${label}-candidate.json"
    cmp "$proof_root/${label}-trusted.json" "$proof_root/${label}-candidate.json"
    shasum -a 256 "$proof_root/${label}-trusted.json"
}

compare_pair historical-m0 "compile"
compare_pair historical-m1 "graph compile"

compare_current() {
    local label=$1
    local subcommand=$2
    "$trusted_bin" --root "$root" $subcommand > "$proof_root/${label}-trusted.json"
    "$candidate_bin" --root "$root" $subcommand > "$proof_root/${label}-candidate.json"
    cmp "$proof_root/${label}-trusted.json" "$proof_root/${label}-candidate.json"
    shasum -a 256 "$proof_root/${label}-trusted.json"
}

compare_current current-m0 "compile"
compare_current current-m1 "graph compile"

perl -0pi -e 's/const M0_COMPILER_VERSION: &str = "0.1.0";/const M0_COMPILER_VERSION: \&str = "0.1.1";/' \
    "$candidate_root/crates/blueprint-cli/src/main.rs"
cargo build --manifest-path "$candidate_root/Cargo.toml" --bin blueprint --quiet
"$candidate_bin" --root "$trusted_root" compile > "$proof_root/changed-candidate.json"
if cmp -s "$proof_root/historical-m0-trusted.json" "$proof_root/changed-candidate.json"; then
    echo "negative differential path failed: changed candidate was byte-identical" >&2
    exit 1
fi
shasum -a 256 "$proof_root/changed-candidate.json"
echo "M9 bootstrap proof passed"
