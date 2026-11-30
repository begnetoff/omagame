#!/usr/bin/env bash
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
if [[ ! -x "$project_dir/target/release/absence" ]]; then
  "$project_dir/scripts/cargo" build --release
fi
exec "$project_dir/target/release/absence" "$@"
