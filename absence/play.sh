#!/usr/bin/env bash
set -euo pipefail
project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
binary_path="$project_dir/target/release/absence"
rebuild=false
if [[ ! -x "$binary_path" ]]; then
  rebuild=true
elif [[ "$project_dir/Cargo.toml" -nt "$binary_path" || "$project_dir/Cargo.lock" -nt "$binary_path" ]]; then
  rebuild=true
elif [[ -n "$(find "$project_dir/src" "$project_dir/content" "$project_dir/assets" "$project_dir/vendor" -type f -newer "$binary_path" -print -quit)" ]]; then
  rebuild=true
fi
if [[ "$rebuild" == true ]]; then
  "$project_dir/scripts/cargo" build --release --locked
fi
exec "$binary_path" "$@"
