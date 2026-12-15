#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
count=0
for file in "$root"/assets/explainer-*.svg; do
  xmllint --noout "$file"
  rg -q '<title' "$file"
  rg -q '<desc' "$file"
  rg -q '<animate(Motion|Transform)?\b' "$file"
  count=$((count + 1))
done
test "$count" -eq 4
echo "animated SVG explainers: $count"
