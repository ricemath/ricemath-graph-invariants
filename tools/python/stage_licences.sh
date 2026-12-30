#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$licence" ]; then
    echo "missing root licence file: $licence" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
