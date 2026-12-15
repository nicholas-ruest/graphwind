#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
count_lines() { local pattern=$1; shift; rg --files "$@" -g "$pattern" -g '!**/generated/**' | xargs wc -l | tail -1 | awk '{print $1}'; }
rust=$(count_lines '*.rs' "$root/crates")
typescript=$(count_lines '*.ts' "$root/frontend/src")
css=$(count_lines '*.css' "$root/frontend/src")
runtime_js=$({ rg --files "$root/frontend/src" -g '*.js' -g '!**/generated/**' || true; } | wc -l | tr -d ' ')
printf '{"rust":%s,"typescript_presentation":%s,"css":%s,"handwritten_runtime_javascript_files":%s}\n' "$rust" "$typescript" "$css" "$runtime_js"
