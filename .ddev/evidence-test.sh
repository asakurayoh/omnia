#!/usr/bin/env bash
# evidence-kit's test command (see docs/pull-request-evidence.md): runs each tests/<name>.rs given with
# `cargo test --test <name>` in DDEV. evidence-kit runs it in this checkout, and in the git worktrees it creates under
# .evidence/worktrees/ to test the base commit. Those have no DDEV project of their own: they run in their checkout's
# container, with a build cache of their own, so they never invalidate the checkout's.

set -euo pipefail

tests=()
for file in "$@"; do
    [[ "$file" =~ ^tests/([a-z0-9_]+)\.rs$ ]] || {
        echo "Not an integration test file (tests/<name>.rs): $file" >&2
        exit 1
    }
    tests+=(--test "${BASH_REMATCH[1]}")
done
[[ ${#tests[@]} -gt 0 ]] || {
    echo 'Usage: .ddev/evidence-test.sh tests/<name>.rs...' >&2
    exit 1
}

here=$(git rev-parse --show-toplevel)
case "$here" in
    */.evidence/worktrees/*) ;;
    *) exec ddev cargo test "${tests[@]}" ;;
esac

checkout=${here%%/.evidence/worktrees/*}
[[ -f "$here/.env" || ! -f "$checkout/.env" ]] || cp "$checkout/.env" "$here/.env"

# DDEV would take the worktree's folder for its checkout's project anyway: run from the checkout to be explicit.
cd "$checkout"
exec ddev exec --raw -d "/var/www/html/${here#"$checkout"/}" -- bash -c '
    set -euo pipefail
    build=$OMNIA_CACHE/build/$DDEV_SITENAME.evidence
    /var/www/html/.ddev/seed-build-cache.sh "$OMNIA_CACHE/build/$DDEV_SITENAME" "$build"
    CARGO_BUILD_BUILD_DIR=$build exec cargo test "$@"
' evidence-test.sh "${tests[@]}"
