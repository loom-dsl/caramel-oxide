#!/bin/sh
# Copyright (C) 2026 Petar Djukic
# SPDX-License-Identifier: GPL-3.0-only
#
# Puts a release of caramel-oxide in place under a prefix, ~/.local unless
# --prefix names another, as agent-kernel (ARCHITECTURE decision 17,
# st038-a-published-release R2, GH-329, GH-417):
#
#   sh install.sh [tag] [--prefix dir] [--url base]
#
# Without a tag it takes the latest release. It downloads the release with gh,
# or with curl from a mirror that --url names, laid out as GitHub's releases
# are: <base>/download/<tag>/<file>, and <base>/latest/download/<file>.
#
# It checks caramel-oxide against SHA256SUMS before it writes anything. Then it
# writes the install's directory, share/caramel-oxide, and bin/agent-kernel
# last, each by a rename, so that a word that starts meanwhile gets the file
# before or the new one. Each name is a file of its own and never a link. It
# writes nothing outside the prefix.
#
# It runs on a Mac as it comes: sh, curl, shasum, grep, mktemp, and uname, and
# gh where no --url is named.

set -eu

REPOSITORY=loom-dsl/caramel-oxide
ENGINE=caramel-oxide
SUMS=SHA256SUMS

USAGE='usage: sh install.sh [tag] [--prefix dir] [--url base]'

say() {
	printf '%s\n' "$*"
}

fail() {
	printf 'install.sh: %s\n' "$*" >&2
	exit 1
}

usage() {
	printf 'install.sh: %s\n%s\n' "$1" "$USAGE" >&2
	exit 2
}

# The command line.
tag='' prefix='' url='' prefix_named='' url_named=''
while [ $# -gt 0 ]; do
	case $1 in
	--prefix | --url)
		[ $# -ge 2 ] || usage "$1 needs a value"
		case $1 in --prefix) prefix=$2 prefix_named=1 ;; *) url=$2 url_named=1 ;; esac
		shift 2
		;;
	--prefix=*) prefix=${1#--prefix=} prefix_named=1 && shift ;;
	--url=*) url=${1#--url=} url_named=1 && shift ;;
	-h | --help)
		say "$USAGE"
		exit 0
		;;
	-*) usage "$1 is no option of install.sh" ;;
	*)
		[ -z "$tag" ] || usage "one tag at most, and $tag is one"
		tag=$1
		shift
		;;
	esac
done
[ -z "$prefix_named" ] || [ -n "$prefix" ] || usage "--prefix names no directory"
[ -z "$url_named" ] || [ -n "$url" ] || usage "--url names no mirror"
if [ -z "$prefix" ]; then
	[ -n "${HOME:-}" ] || fail "there is no HOME, so name the prefix with --prefix"
	prefix=$HOME/.local
fi
case $prefix in /*) ;; *) prefix=$(pwd)/$prefix ;; esac
case $prefix in ?*/) prefix=${prefix%/} ;; esac
url=${url%/}
release=${tag:-the latest release}

system=$(uname -s)
machine=$(uname -m)
[ "$system" = Darwin ] && [ "$machine" = arm64 ] ||
	fail "caramel-oxide is released for macOS on arm64 alone, and this is $system on $machine"

bin=$prefix/bin
share=$prefix/share/caramel-oxide
agent_kernel=$bin/agent-kernel

# Prints the first line that the program $1 prints for --version, started in /
# with no input, or nothing.
version_of() {
	(cd / && "$1" --version </dev/null 2>/dev/null) | sed -n 1p
}

for file in "$agent_kernel" "$share/$ENGINE" "$share/release"; do
	[ ! -d "$file" ] || fail "$file is a directory, where install.sh puts a file. Nothing was written."
done
for directory in "$prefix" "$bin" "$prefix/share" "$share"; do
	[ ! -e "$directory" ] || [ -d "$directory" ] || fail "$directory is no directory. Nothing was written."
done

# The directories that this install made, the deepest first. An install that
# stops takes away those that it left empty.
made=''
make_directory() {
	[ -d "$1" ] && return 0
	make_directory "$(dirname "$1")"
	mkdir "$1"
	made="$1
$made"
}

work=''
finish() {
	status=$?
	[ -z "$work" ] || rm -rf "$work"
	if [ "$status" -ne 0 ]; then
		printf '%s\n' "$made" | while IFS= read -r directory; do
			[ -z "$directory" ] || rmdir "$directory" 2>/dev/null || true
		done
	fi
	exit "$status"
}
trap finish EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

# The download lies under the prefix, and goes when the install ends.
make_directory "$prefix/share"
work=$(mktemp -d "$prefix/share/.caramel-oxide-download.XXXXXX")
if [ -z "$url" ]; then
	source="GitHub, $REPOSITORY"
	command -v gh >/dev/null 2>&1 ||
		fail "gh is not on the PATH, and install.sh downloads the release with it: install gh (brew install gh) and log in with gh auth login, or name a mirror with --url. Nothing was written."
	set -- release download
	[ -z "$tag" ] || set -- "$@" "$tag"
	gh "$@" --repo "$REPOSITORY" --pattern "$SUMS" --pattern "$ENGINE" --dir "$work" ||
		fail "gh did not download $SUMS and $ENGINE of $release from https://github.com/$REPOSITORY/releases, for the reason above. Nothing was written."
else
	source=$url
	for asset in "$SUMS" "$ENGINE"; do
		if [ -n "$tag" ]; then
			from=$url/download/$tag/$asset
		else
			from=$url/latest/download/$asset
		fi
		curl -fsSL -o "$work/$asset" "$from" ||
			fail "cannot download $asset of $release from $from. Nothing was written."
	done
fi

# Prints the SHA-256 that SHA256SUMS lists for the file $1, as `<hex>  <name>`
# or `<hex> *<name>`.
listed() {
	awk -v name="$1" '{ sub(/\r$/, ""); file = $2; sub(/^\*/, "", file) }
		NF == 2 && file == name && length($1) == 64 { print tolower($1); exit }' "$work/$SUMS"
}

# Prints the SHA-256 of the file $1.
sum_of() {
	if command -v shasum >/dev/null 2>&1; then
		shasum -a 256 "$1"
	else
		sha256sum "$1"
	fi | awk '{ print tolower($1) }'
}

[ -f "$work/$ENGINE" ] || fail "$release has no $ENGINE. Nothing was written."
want=$(listed "$ENGINE")
[ -n "$want" ] || fail "$SUMS of $release lists no $ENGINE, so it cannot be checked. Nothing was written."
got=$(sum_of "$work/$ENGINE")
[ "$got" = "$want" ] ||
	fail "$ENGINE of $release does not match $SUMS: its SHA-256 is $got, and $SUMS says $want. Nothing was written."

chmod 755 "$work/$ENGINE"
installed=$(version_of "$work/$ENGINE")
case $installed in
'caramel-oxide version '*) ;;
*) fail "the $ENGINE of $release does not say that it is caramel-oxide for --version, but '$installed'. Nothing was written." ;;
esac

# Puts a copy of the file $1 at $2 with the mode $3. The rename replaces a link
# at $2 and never writes through it, and what runs keeps the file it has.
put() {
	new=$(dirname "$2")/.$(basename "$2").new.$$
	rm -f "$new"
	cp "$1" "$new"
	chmod "$3" "$new"
	mv -f "$new" "$2"
}

# Writes the line $1 to the file $2 by a rename, as put does.
write() {
	new=$(dirname "$2")/.$(basename "$2").new.$$
	rm -f "$new"
	printf '%s\n' "$1" >"$new"
	chmod 644 "$new"
	mv -f "$new" "$2"
}

# The install's directory first, and agent-kernel last.
make_directory "$share"
make_directory "$bin"
put "$work/$ENGINE" "$share/$ENGINE" 755
write "$installed" "$share/release"
put "$work/$ENGINE" "$agent_kernel" 755

say "caramel-oxide is installed from $source: $installed, in $share."
say "$agent_kernel is caramel-oxide itself, in every directory."
case ":${PATH:-}:" in
*":$bin:"*) say "$bin is on the PATH." ;;
*) say "$bin is not on the PATH: add it there, as with export PATH=\"$bin:\$PATH\" in your shell's profile." ;;
esac
