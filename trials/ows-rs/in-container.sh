#!/usr/bin/env bash
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# The container's entry point: looks at what is in reach, and runs the command
# only when no credential is (st009-the-runner-on-one-host R1.2). What is
# expected is listed, and anything else refuses the command, so a credential
# need not look like one to be found.
set -euo pipefail

refuse() {
    echo "in-container.sh: refused: $*" >&2
    exit 3
}

while IFS= read -r name; do
    case "$name" in
    PATH | HOME | HOSTNAME | PWD | OLDPWD | SHLVL | _) ;;
    RUSTUP_HOME | RUST_VERSION | CARGO_HOME | CARGO_TARGET_DIR) ;;
    *) refuse "the environment holds $name" ;;
    esac
done < <(compgen -e)

while read -r _ _ _ _ mount _; do
    case "$mount" in
    / | /proc | /proc/* | /sys | /sys/* | /dev | /dev/*) ;;
    /etc/resolv.conf | /etc/hostname | /etc/hosts | /usr/sbin/docker-init) ;;
    /trial | /cache) ;;
    *) refuse "$mount is mounted" ;;
    esac
done </proc/self/mountinfo

for file in "$CARGO_HOME"/credentials{,.toml} \
    "$HOME"/{.git-credentials,.netrc,.cargo,.config,.docker,.ssh,.kube,.aws,.gnupg} \
    /var/run/docker.sock /run/secrets; do
    [ ! -e "$file" ] || refuse "$file exists"
done

exec "$@"
