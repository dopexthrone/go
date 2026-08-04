#!/usr/bin/env bash
set -euo pipefail

proof_root=$(mktemp -d)
trap 'rm -rf "$proof_root"' EXIT
repo="$proof_root/repository"
mkdir -p "$repo"
git -C "$repo" init -q
git -C "$repo" config user.name "M9 rollback proof"
git -C "$repo" config user.email "m9-rollback-proof@example.invalid"
git -C "$repo" config commit.gpgsign false

printf 'trusted compiler\n' > "$repo/compiler.txt"
git -C "$repo" add compiler.txt
git -C "$repo" commit -q -m "trusted compiler"
trusted_commit=$(git -C "$repo" rev-parse HEAD)
git -C "$repo" tag blueprint-m8-trusted

printf 'candidate compiler\n' > "$repo/compiler.txt"
printf 'candidate pass\n' > "$repo/m9-pass.txt"
git -C "$repo" add compiler.txt m9-pass.txt
git -C "$repo" commit -q -m "candidate compiler"
candidate_commit=$(git -C "$repo" rev-parse HEAD)
git -C "$repo" tag blueprint-m9-candidate

git -C "$repo" checkout -q "$candidate_commit"
test "$(git -C "$repo" rev-parse HEAD)" = "$candidate_commit"
test -f "$repo/m9-pass.txt"

git -C "$repo" checkout -q "$trusted_commit"
test "$(git -C "$repo" rev-parse HEAD)" = "$trusted_commit"
test ! -e "$repo/m9-pass.txt"
test "$(git -C "$repo" diff --cached --name-only)" = ""
test "$(git -C "$repo" status --porcelain)" = ""

printf 'trusted_commit=%s\n' "$trusted_commit"
printf 'candidate_commit=%s\n' "$candidate_commit"
printf 'rollback_reference=%s\n' "$trusted_commit"
echo 'M9 rollback proof passed'
