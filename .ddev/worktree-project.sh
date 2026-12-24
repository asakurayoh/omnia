#!/usr/bin/env bash
# Gives each Git worktree of this repository its own DDEV project, and cleans up after worktrees that are gone (see
# docs/installation.md). Runs on the host, never through `ddev`: in a worktree that has no project yet, ddev commands
# act on the main checkout's.
#   add|remove <name>        A worktree in .worktrees/ (what `ddev worktree` runs)
#   slim <name>              Deletes a worktree's build caches and keeps the rest; its next start copies the main
#                            checkout's again
#   prune                    Lists the leftovers of worktrees that are gone, then deletes them once confirmed
#   prepare|delete [<path>]  For a worktree that another tool creates: prepare before any ddev command runs in it,
#                            delete before removing it (default: the current folder)
#   seed [<path>]            A worktree's first start, and the next one after slim, copies the main checkout's build cache
#                            (a pre-start hook)

set -euo pipefail

here=$(dirname "$0")
main_root=$(dirname "$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)")
# Named after its folder, the way DDEV names a project.
main_project=$(basename "$main_root" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9-]/-/g')
builds=$HOME/.cache/omnia/build

usage() {
    echo 'Usage: .ddev/worktree-project.sh add|remove|slim <name>, prune, or prepare|delete|seed [<worktree path>]' >&2
    exit 1
}

fail() {
    echo "$*" >&2
    exit 1
}

valid_name() {
    [[ "$1" =~ ^[a-z0-9]+(-[a-z0-9]+)*$ ]] || fail "A worktree's name must be lowercase letters, digits and hyphens: $1"
}

# Loads one "<name> <approot>" line per DDEV project, parsed without jq, which the host doesn't need. Stops when it
# can't read them all: taking that for "no projects" would make other projects look gone.
load_projects() {
    local json listed parsed
    json=$(ddev list -j 2>/dev/null) || fail 'DDEV could not list its projects: is Docker running?'
    projects=$(grep -o '"approot":"[^"]*"[^{}]*"name":"[^"]*"' <<<"$json" |
        sed -E 's/^"approot":"([^"]*)".*"name":"([^"]*)"$/\2 \1/' || true)
    listed=$(grep -o '"approot":' <<<"$json" | wc -l || true)
    parsed=$(grep -c . <<<"$projects" || true)
    [[ "$listed" -eq "$parsed" ]] || fail 'Could not read the list of DDEV projects'
}

project_of() {
    echo "$main_project-$(basename "$1")"
}

approot_of() {
    local name approot
    while read -r name approot; do
        if [[ "$name" == "$1" ]]; then
            echo "$approot"
            return
        fi
    done <<<"$projects"
}

# Sets path and project for the worktree at $1.
worktree_at() {
    [[ -d "$1" ]] || fail "No such folder: $1"
    path=$(cd "$1" && pwd -P)
    [[ "$(git -C "$path" rev-parse --show-toplevel 2>/dev/null)" == "$path" ]] || fail "Not the root of a Git checkout: $path"
    [[ "$path" != "$main_root" ]] || fail "$path is the main checkout, not a worktree"
    [[ "$(git -C "$path" rev-parse --path-format=absolute --git-common-dir)" == "$main_root/.git" ]] ||
        fail "$path is not a worktree of $main_root"
    valid_name "$(basename "$path")"
    project=$(project_of "$path")
}

prepare() {
    worktree_at "$1"
    load_projects

    local owner
    owner=$(approot_of "$project")
    [[ -z "$owner" || "$owner" == "$path" ]] || fail "The DDEV project $project already belongs to $owner: rename this worktree's folder"

    git -C "$path" diff --quiet -- .ddev/config.yaml ||
        fail "$path/.ddev/config.yaml has uncommitted changes, which ddev config would overwrite: commit or discard them first"

    # Until the project is named, DDEV takes a folder inside the main checkout for the main project: name it first.
    # `ddev config` rewrites config.yaml: restore it.
    printf 'name: %s\n' "$project" >"$path/.ddev/config.local.yaml"
    (cd "$path" && ddev config --auto >/dev/null && git checkout --quiet -- .ddev/config.yaml)

    [[ -f "$path/.env" || ! -f "$main_root/.env" ]] || cp "$main_root/.env" "$path/.env"
    echo "Prepared the DDEV project $project"
}

# By name, never from the folder: an unnamed worktree would resolve to the main project and its database. DDEV
# forgets a project whose folder is gone, but `ddev delete` still deletes its containers, volumes and images.
delete_project() {
    local project=$1 path=$2 owner
    load_projects
    owner=$(approot_of "$project")
    if [[ -n "$owner" && "$owner" != "$path" ]]; then
        echo "The DDEV project $project belongs to $owner: left it alone"
        return
    fi
    drop "$project"
}

# Deletes a project by name, with its containers, volumes, images and build caches.
drop() {
    ddev delete --omit-snapshot --yes "$1" </dev/null
    drop_builds "$1"
}

drop_builds() {
    rm -rf "${builds:?}/$1" "${builds:?}/$1.evidence"
}

is_worktree() {
    git -C "$main_root" worktree list --porcelain | grep -qxF "worktree $1"
}

delete() {
    worktree_at "$1"
    delete_project "$project" "$path"
}

add() {
    valid_name "$1"
    local dir=$main_root/.worktrees/$1
    [[ ! -e "$dir" ]] || fail "$dir already exists"

    if git -C "$main_root" show-ref --quiet --verify "refs/heads/$1"; then
        git -C "$main_root" worktree add "$dir" "$1"
    else
        git -C "$main_root" worktree add "$dir" -b "$1"
    fi

    # An unprepared worktree must not stay behind: ddev commands in it would act on the main project.
    trap "git -C $(printf %q "$main_root") worktree remove --force $(printf %q "$dir")" EXIT
    prepare "$dir"
    trap - EXIT

    (cd "$dir" && ddev start)
}

remove() {
    valid_name "$1"
    local dir=$main_root/.worktrees/$1
    if is_worktree "$dir" && [[ -d "$dir" && -n "$(git -C "$dir" status --porcelain)" ]]; then
        fail "$dir has uncommitted changes: commit or discard them first"
    fi
    delete_project "$(project_of "$dir")" "$dir"
    if is_worktree "$dir"; then
        git -C "$main_root" worktree remove "$dir"
    else
        git -C "$main_root" worktree prune
        [[ ! -e "$dir" ]] || echo "$dir is no longer a Git worktree: delete it by hand"
    fi
}

# The running app keeps working: its binary is in the worktree's target/, not in the build cache.
slim() {
    valid_name "$1"
    local dir=$main_root/.worktrees/$1 project container
    is_worktree "$dir" || fail "No such worktree: $dir"
    project=$(project_of "$dir")
    container=ddev-$project-web
    if [[ -n "$(docker ps --quiet --filter "name=^$container$")" ]] && docker exec "$container" pgrep -x 'cargo|rustc' >/dev/null; then
        fail "$project is compiling: try again once it is done"
    fi
    drop_builds "$project"
    echo "Deleted the build caches of $project: run ddev restart in $dir before working there again"
}

seed() {
    local dir project
    dir=$(cd "$1" && pwd -P)
    [[ "$dir" != "$main_root" ]] || return 0
    project=$(project_of "$dir")
    # Only a worktree that prepare named: any other would fill a cache that its project never uses.
    grep -qx "name: $project" "$dir/.ddev/config.local.yaml" 2>/dev/null || return 0
    "$here/seed-build-cache.sh" "$builds/$main_project" "$builds/$project"
}

# The names of the build caches whose project DDEV no longer lists (it forgets a project whose folder is gone), and
# that no worktree still uses. Only this repository's checkouts have one, so the name is its own even without the main
# project's prefix.
leftovers() {
    local dir name live
    live=$(git -C "$main_root" worktree list --porcelain | sed -n 's/^worktree //p' | while read -r dir; do project_of "$dir"; done)
    for dir in "$builds"/*/; do
        [[ -d "$dir" ]] || continue
        name=$(basename "$dir")
        name=${name%.evidence}
        if [[ "$name" != "$main_project" && -z "$(approot_of "$name")" ]] && ! grep -qxF "$name" <<<"$live"; then
            echo "$name"
        fi
    done | sort -u
}

prune() {
    load_projects
    # Every cache would look orphaned if DDEV didn't list this repository's projects.
    [[ -n "$(approot_of "$main_project")" ]] || fail "DDEV doesn't list the main checkout's project, $main_project: run ddev start in $main_root first"
    local names name dir
    names=$(leftovers)
    if [[ -z "$names" ]]; then
        echo 'Nothing to prune'
        return
    fi

    echo 'Leftovers of worktrees that no longer exist:'
    while read -r name; do
        echo "  DDEV project $name: its containers, database and images, if any"
        for dir in "$builds/$name" "$builds/$name.evidence"; do
            if [[ -d "$dir" ]]; then
                echo "  Build cache $dir"
            fi
        done
    done <<<"$names"

    local answer
    read -rp 'Delete them? [y/N] ' answer || true
    if [[ "$answer" != [yY] ]]; then
        echo 'Nothing deleted'
        return
    fi
    while read -r name; do
        drop "$name"
    done <<<"$names"
    echo 'Pruned'
}

case "${1:-}" in
    add | remove | slim)
        [[ $# -eq 2 ]] || usage
        "$1" "$2"
        ;;
    prune)
        [[ $# -eq 1 ]] || usage
        prune
        ;;
    prepare | delete | seed)
        [[ $# -le 2 ]] || usage
        "$1" "${2:-$PWD}"
        ;;
    *) usage ;;
esac
