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
}

compare_pair m0 "compile"
compare_pair m1 "graph compile"

for tree in "$trusted_root" "$candidate_root"; do
    mkdir -p "$tree/fixture"
    printf '{"fixture":"trusted bridge"}\n' > "$tree/fixture/bridge.json"
done
fixture_hash=$(shasum -a 256 "$trusted_root/fixture/bridge.json" | awk '{print $1}')
manifest_base=$(jq -cn \
    --arg trusted "blueprint-m8-v0.9.0" \
    --arg source "fixture/bridge.json" \
    --arg sha "$fixture_hash" \
    '{schema_version:1,trusted_compiler:$trusted,entries:[{artifact:{id:"blueprint.artifact.bridge",version:1},source:$source,sha256:$sha}],manifest_hash:""}')
manifest_hash=$(printf '%s' "$manifest_base" | shasum -a 256 | awk '{print $1}')
manifest=$(printf '%s' "$manifest_base" | jq -c --arg hash "$manifest_hash" '.manifest_hash=$hash')
mkdir -p "$trusted_root/.blueprint/corpus"
printf '%s\n' "$manifest" > "$trusted_root/.blueprint/corpus/manifest-v1.json"

"$candidate_bin" --root "$trusted_root" self-host verify \
    --candidate-root "$candidate_root" \
    --candidate-compiler "blueprint-m9-candidate" \
    --bridge --persist > "$proof_root/bridge.json"
bridge="$trusted_root/.blueprint/self-hosting/validator-v1.json"
test "$(jq -r '.schema_version' "$bridge")" = "1"
test "$(jq -r '.eligible_for_review' "$bridge")" = "true"
bridge_hash=$(jq -r '.artifact_hash' "$bridge")
computed_hash=$(printf '%s' "$(jq -c '.artifact_hash=""' "$bridge")" | shasum -a 256 | awk '{print $1}')
test "$bridge_hash" = "$computed_hash"

printf '{"fixture":"changed bridge"}\n' > "$candidate_root/fixture/bridge.json"
"$candidate_bin" --root "$trusted_root" self-host verify \
    --candidate-root "$candidate_root" \
    --candidate-compiler "blueprint-m9-candidate-changed" \
    --bridge > "$proof_root/changed-bridge.json"
test "$(jq -r '.eligible_for_review' "$proof_root/changed-bridge.json")" = "false"
test "$(jq '.differences | length' "$proof_root/changed-bridge.json")" = "1"

printf 'trusted_m8_m0_m1=byte-identical\n'
printf 'bridge_schema=1\n'
printf 'bridge_hash=%s\n' "$bridge_hash"
printf 'changed_candidate=review-required\n'
echo 'M9 trusted bridge proof passed'
