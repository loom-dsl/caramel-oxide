#!/usr/bin/env bash
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# Fetches, builds, and tests the ows-rs trial, in a container and nowhere else
# (st009-the-runner-on-one-host R1.2).
#
#   trial.sh test       fetch, then format, lint, and test the crate
#   trial.sh long-wait  hold one agent step open for five minutes
#   trial.sh verify     show that ows-rs is unchanged and no credential is in reach
#   trial.sh binary     build the runner and write it to standard output
#   trial.sh cargo ..   run a cargo command on the crate, without the network
#   trial.sh lock ..    run a cargo command that may write Cargo.lock, with it
#
# The container mounts this directory and a cache volume. The fetch has the
# network and runs none of what it fetched. What runs it, has no network and
# cannot write this directory.
set -euo pipefail
cd "$(dirname "$0")"

commit=3e62718bb250fe4b34f944f6337f385daf74bc5c
image=ows-trial-build
cache=ows-trial-cache

# in_container <network> <ro|rw> <docker option>... -- <command>...
in_container() {
    local network=$1 mode=$2 options=()
    shift 2
    while [ "$1" != -- ]; do
        options+=("$1")
        shift
    done
    shift
    docker run --rm --init --network "$network" \
        --cap-drop ALL --security-opt no-new-privileges \
        --volume "$PWD:/trial:$mode" --volume "$cache:/cache" \
        --env CARGO_HOME=/cache/cargo --env CARGO_TARGET_DIR=/cache/target \
        --workdir /trial ${options[@]+"${options[@]}"} \
        "$image" /trial/in-container.sh "$@"
}

offline() { in_container none ro -- cargo "$@"; }

build_image() {
    docker build --quiet --tag "$image" - <Containerfile >/dev/null
}

fetch() {
    build_image
    in_container bridge ro -- cargo fetch --locked
}

refuses() {
    local what=$1 left=0
    shift
    in_container none ro "$@" -- true 2>/dev/null || left=$?
    if [ "$left" != 3 ]; then
        echo "trial.sh: with $what the container's check left with $left, not 3" >&2
        exit 1
    fi
    echo "refused, as it should be: $what"
}

verify() {
    fetch
    in_container none ro -- true
    echo "the container's environment and mounts hold no credential"
    refuses "a token in the environment" --env GITHUB_TOKEN=planted
    refuses "a home directory" --volume "$PWD/documents:/root/.config:ro"
    refuses "a Docker socket" --volume "$PWD/trial.sh:/var/run/docker.sock:ro"

    if grep -n '^\[patch\|^\[replace\|^paths' Cargo.toml; then
        echo "trial.sh: Cargo.toml replaces a crate" >&2
        exit 1
    fi
    if grep 'dinosath/ows-rs' Cargo.lock | grep -v "?rev=$commit#$commit\""; then
        echo "trial.sh: Cargo.lock holds another commit of ows-rs" >&2
        exit 1
    fi
    # An index read afresh from the commit holds no file times, so git compares
    # every file's content. --cap-drop leaves root unable to read other users'
    # files, and the checkout is root's own.
    in_container none ro -- bash -euc '
        for checkout in /cache/cargo/git/checkouts/ows-rs-*/*; do
            cd "$checkout"
            test "$(git rev-parse HEAD)" = "$1"
            export GIT_INDEX_FILE=/tmp/index
            git read-tree "$1"
            git diff --exit-code "$1"
            test -z "$(git ls-files --others | grep -vx .cargo-ok)"
            echo "$checkout is ows-rs at $1, unchanged"
        done
    ' verify "$commit"
}

case "${1:-}" in
test)
    fetch
    offline fmt --check
    offline clippy --locked --offline --all-targets -- --deny warnings
    offline test --locked --offline
    ;;
long-wait)
    fetch
    offline test --locked --offline --test agent_step -- \
        --ignored --exact --nocapture a_wait_of_five_minutes_holds
    ;;
verify) verify ;;
binary)
    fetch >&2
    offline build --locked --offline --release >&2
    in_container none ro -- cat /cache/target/release/ows-trial
    ;;
cargo)
    shift
    offline "$@"
    ;;
lock)
    shift
    build_image
    in_container bridge rw -- cargo "$@"
    ;;
*)
    sed -n '/^#   trial.sh/s/^#   //p' "$0" >&2
    exit 2
    ;;
esac
