#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$root"

echo '== inventory and license =='
test "$(find crates -mindepth 2 -maxdepth 2 -name Cargo.toml | wc -l | tr -d ' ')" -ge 20
test "$(find docs/adr -maxdepth 1 -name 'ADR-*.md' | wc -l | tr -d ' ')" -eq 25
jq -e '(.rust_crates | length) >= .minimums.rust_crates and (.adrs | length) == .minimums.adrs and (.bounded_contexts | length) >= .minimums.bounded_contexts' evidence/inventory.json >/dev/null
jq -e '.count == 10 and (.contexts | length) == 10 and all(.contexts[]; (.aggregate | length) > 2 and (.invariant | length) > 10 and (.events | length) > 0 and (.port | length) > 2)' docs/inventories/contexts.json >/dev/null
test "$(cargo metadata --no-deps --format-version 1 | jq '[.packages[] | select(.name | startswith("gw-")) | select(.license_file | endswith("/LICENSE"))] | length')" -eq 25
rg -q '^MIT License$' LICENSE
rg -q '^Permission is hereby granted, free of charge' LICENSE
rg -q '^THE SOFTWARE IS PROVIDED "AS IS"' LICENSE

echo '== Rust gates =='
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --release --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
cargo package --list --workspace --allow-dirty > "$tmp/package-list.txt"
test "$(rg -c '^Cargo.toml.orig$' "$tmp/package-list.txt")" -eq 25
if rg -n 'unsafe[[:space:]]*\{' crates --glob '*.rs'; then
  echo 'forbidden unsafe block found' >&2
  exit 1
fi
cargo audit -D warnings

echo '== generated contract and WASM =='
cargo run --quiet -p gw-contract --bin emit > "$tmp/contract.ts"
cmp "$tmp/contract.ts" frontend/src/contract.ts
wasm-pack build crates/gw-wasm --target web --out-dir ../../frontend/src/generated --release --no-opt

echo '== benchmark and evidence =='
cargo run --quiet -p gw-benchmark --bin benchmark > "$tmp/frontier-result.json"
jq -e '.passed == true and .fixtures == 36 and .candidate_correct == 36 and .duplicate_effects == 0 and .wrong_principal_effects == 0 and .false_safe_joins == 0 and .replay_mismatches == 0' "$tmp/frontier-result.json" >/dev/null
jq -S . "$tmp/frontier-result.json" > "$tmp/frontier-result.sorted.json"
jq -S . evidence/frontier-result.json > "$tmp/frontier-result.expected.json"
cmp "$tmp/frontier-result.sorted.json" "$tmp/frontier-result.expected.json"

echo '== presentation gates =='
(
  cd frontend
  npm ci
  npm run typecheck
  npm run lint
  npm test
  npm run build
  npm audit --omit=dev --audit-level=high
  npm run test:e2e
)
scripts/check-svg.sh
scripts/language-inventory.sh > "$tmp/language-inventory.json"
jq -e '.rust > .typescript_presentation and .handwritten_runtime_javascript_files == 0' "$tmp/language-inventory.json" >/dev/null
jq -S . "$tmp/language-inventory.json" > "$tmp/language-inventory.sorted.json"
jq -S . evidence/language-inventory.json > "$tmp/language-inventory.expected.json"
cmp "$tmp/language-inventory.sorted.json" "$tmp/language-inventory.expected.json"
test "$(rg -o 'assets/explainer-[a-z-]+\.svg' README.md | sort -u | wc -l | tr -d ' ')" -eq 4

echo 'Graphwind fixed validation passed.'
