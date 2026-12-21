#!/usr/bin/env bash
# Copies a checkout's Cargo build cache to start another one, so that dependencies don't compile again. Every checkout
# sits at the same path in its container, so the compiled dependencies stay valid. The app crate's own artifacts go,
# like `cargo clean --workspace` would: they could look up to date for the other code. Runs on the host or in the web
# container, where ~/.cache/omnia is at the same path.
# Usage: .ddev/seed-build-cache.sh <source build dir> <new build dir>

set -euo pipefail

from=$1
to=$2
[[ -d "$from" && ! -d "$to" ]] || exit 0

echo "Copying the build cache of $(basename "$from"), so that dependencies don't compile again"
cp -a "$from" "$to"
rm -rf "$to"/*/build/omnia "$to"/*/incremental/omnia-*
