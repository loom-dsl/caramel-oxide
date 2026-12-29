#!/bin/sh
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only
#
# Puts a release of caramel-oxide in place under a prefix, ~/.local unless
# --prefix names another, and keeps an engine that is there as air-apparent
# (ARCHITECTURE decision 17, st038-a-published-release R2, GH-329):
#
#   sh install.sh [tag] [--prefix dir] [--url base]
#
# Without a tag it takes the latest release. It downloads the release with gh,
# or with curl from a mirror that --url names, laid out as GitHub's releases
# are: <base>/download/<tag>/<file>, and <base>/latest/download/<file>.
#
# It checks both programs against SHA256SUMS, and looks at what bin holds,
# before it writes anything. Then it writes the install's directory,
# share/caramel-oxide, and the names in bin last, each by a rename, so that a
# word that starts meanwhile gets the file before or the new one. Each name is
# a file of its own and never a link. It writes nothing outside the prefix.
#
# It runs on a Mac as it comes: sh, curl, shasum, grep, cmp, mktemp, and uname,
# and gh where no --url is named.

set -eu

REPOSITORY=mesh-intelligence/caramel-oxide
ENGINE=caramel-oxide
CHOOSER=caramel-oxide-chooser
SUMS=SHA256SUMS

# What a choosing program's file holds, and the canary's before it. Neither
# engine's holds either.
CHOOSER_SAYS='the choosing program of caramel-oxide'
CANARY_SAYS='the canary of caramel-oxide'

# The list where the canary had none, as it read it: the trial's repository.
CANARY_LIST='["mesh-intelligence/tpm"]'

AIR_APPARENT_INSTALLER='gh api repos/mesh-intelligence/air-apparent/contents/install.sh -H "Accept: application/vnd.github.raw" | sh'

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
canary=$prefix/share/caramel-oxide-canary
agent_kernel=$bin/agent-kernel
air_apparent=$bin/air-apparent
own_name=$bin/$CHOOSER
list=$share/repositories.json
log=$share/starts.jsonl

# Whether the file $1 is a choosing program, of any build, or the canary's. -a
# reads the program as text, since a grep such as ugrep passes over a binary
# file without it.
is_chooser() {
	LC_ALL=C grep -a -q -F -e "$CHOOSER_SAYS" -e "$CANARY_SAYS" "$1" 2>/dev/null
}

# Prints the first line that the program $1 prints for --version, started in /
# with no input, or nothing.
version_of() {
	(cd / && "$1" --version </dev/null 2>/dev/null) | sed -n 1p
}

# Looks at the name $1, through a link where it is one. Sets kind to none,
# chooser, caramel-oxide, go, or other, and line to what the program prints for
# --version. A choosing program is not started, since it would start an engine.
look_at() {
	kind=other line=''
	if [ ! -e "$1" ] && [ ! -L "$1" ]; then
		kind=none
		return 0
	fi
	# A directory, or a link that leads nowhere, is no program.
	[ -f "$1" ] || return 0
	if is_chooser "$1"; then
		kind=chooser
		return 0
	fi
	line=$(version_of "$1")
	case $line in
	'caramel-oxide version '*) kind=caramel-oxide ;;
	'agent-kernel version '*) kind=go ;;
	esac
}

# What agent-kernel is decides what the install does, and anything that it does
# not know stops it.
look_at "$agent_kernel"
found=$kind
if [ "$found" = other ]; then
	if [ -d "$agent_kernel" ]; then
		what='a directory'
	elif [ ! -e "$agent_kernel" ]; then
		what='a link that leads nowhere'
	elif [ -z "$line" ]; then
		what='a program that prints nothing for --version, or does not start'
	else
		what="a program that prints '$line' for --version"
	fi
	fail "$agent_kernel is $what, and neither caramel-oxide, the Go engine, nor a choosing program, so install.sh does not know what to keep there: move it away, and run install.sh again. Nothing was written."
fi
for file in "$air_apparent" "$own_name" "$share/$ENGINE" "$share/$CHOOSER" "$share/release" "$list" "$log"; do
	[ ! -d "$file" ] || fail "$file is a directory, where install.sh puts a file. Nothing was written."
done
for directory in "$prefix" "$bin" "$prefix/share" "$share"; do
	[ ! -e "$directory" ] || [ -d "$directory" ] || fail "$directory is no directory. Nothing was written."
done

# The canary's link to the Go engine that it put aside.
canary_link=''
if [ -L "$air_apparent" ]; then
	case $(readlink "$air_apparent") in */caramel-oxide-canary/agent-kernel) canary_link=1 ;; esac
fi
has_canary=''
[ ! -d "$canary" ] || has_canary=1

# Where there was an engine, an earlier install, or a canary, the choosing
# program is agent-kernel, and every repository keeps its engine. Where there
# was none, agent-kernel is caramel-oxide itself.
mode=engine
case $found in go | chooser) mode=chooser ;; esac
if [ -e "$air_apparent" ] || [ -e "$list" ] || [ -n "$has_canary" ]; then
	mode=chooser
fi

# The Go engine that comes to be air-apparent: the one under the name
# agent-kernel, or the one that the canary put aside in place of its link.
go_engine=''
if [ "$found" = go ]; then
	go_engine=$agent_kernel
elif [ -n "$has_canary" ] && [ -f "$canary/agent-kernel" ] &&
	{ [ -n "$canary_link" ] || [ ! -e "$air_apparent" ]; }; then
	go_engine=$canary/agent-kernel
fi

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
	gh "$@" --repo "$REPOSITORY" --pattern "$SUMS" --pattern "$ENGINE" --pattern "$CHOOSER" --dir "$work" ||
		fail "gh did not download $SUMS, $ENGINE, and $CHOOSER of $release from https://github.com/$REPOSITORY/releases, for the reason above. Nothing was written."
else
	source=$url
	for asset in "$SUMS" "$ENGINE" "$CHOOSER"; do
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

for asset in "$ENGINE" "$CHOOSER"; do
	[ -f "$work/$asset" ] || fail "$release has no $asset. Nothing was written."
	want=$(listed "$asset")
	[ -n "$want" ] || fail "$SUMS of $release lists no $asset, so it cannot be checked. Nothing was written."
	got=$(sum_of "$work/$asset")
	[ "$got" = "$want" ] ||
		fail "$asset of $release does not match $SUMS: its SHA-256 is $got, and $SUMS says $want. Nothing was written."
done
chmod 755 "$work/$ENGINE" "$work/$CHOOSER"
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

# The install's directory first, then air-apparent, then the program's own name,
# and agent-kernel last.
make_directory "$share"
make_directory "$bin"
put "$work/$ENGINE" "$share/$ENGINE" 755
put "$work/$CHOOSER" "$share/$CHOOSER" 755
write "$installed" "$share/release"
if [ "$mode" = chooser ]; then
	if [ -n "$has_canary" ]; then
		# The canary's list and log. A list of an earlier install counts first.
		if [ ! -e "$list" ]; then
			if [ -f "$canary/repositories.json" ]; then
				put "$canary/repositories.json" "$list" 644
			else
				write "$CANARY_LIST" "$list"
			fi
		fi
		if [ -f "$canary/starts.jsonl" ]; then
			if [ -f "$log" ] && [ ! -L "$log" ]; then
				cat "$canary/starts.jsonl" >>"$log"
			else
				put "$canary/starts.jsonl" "$log" 644
			fi
		fi
	fi
	[ -e "$list" ] || write '[]' "$list"
	[ -z "$go_engine" ] || put "$go_engine" "$air_apparent" 755
	put "$work/$CHOOSER" "$own_name" 755
	put "$work/$CHOOSER" "$agent_kernel" 755
	# The build of a commit and the canary's state go with its directory.
	[ -z "$has_canary" ] || rm -rf "$canary"
else
	put "$work/$ENGINE" "$agent_kernel" 755
fi

say "caramel-oxide is installed from $source: $installed, in $share."
if [ "$mode" = chooser ]; then
	say "$agent_kernel is the choosing program, as is $own_name: it starts caramel-oxide for a word of a repository on the list, and air-apparent for any other."
else
	say "$agent_kernel is caramel-oxide itself, in every directory. No engine was here, so there is no choosing program and no air-apparent."
fi
look_at "$air_apparent"
case $kind in
go) say "$air_apparent is the Go engine: $line." ;;
none)
	[ "$mode" = engine ] ||
		say "There is no $air_apparent, so the choosing program starts no engine for a repository that is not on the list. air-apparent's installer gives the Go engine, and then run this one again."
	;;
chooser) say "$air_apparent is a choosing program, and no Go engine: put the Go engine there with air-apparent's installer, and then run this one again." ;;
*) say "$air_apparent is there, and it is no Go engine that install.sh knows: it prints '$line' for --version." ;;
esac
if [ -f "$list" ]; then
	count=$(LC_ALL=C grep -o '"[^"]*"' "$list" | wc -l | tr -d ' ')
	case $count in 1) on="1 repository is" ;; *) on="$count repositories are" ;; esac
	say "$on on the list, $list. caramel-oxide-chooser move <checkout> puts one on it, and caramel-oxide-chooser back --all takes every one off."
fi
case ":${PATH:-}:" in
*":$bin:"*) say "$bin is on the PATH." ;;
*) say "$bin is not on the PATH: add it there, as with export PATH=\"$bin:\$PATH\" in your shell's profile." ;;
esac
if spec_corpus=$(command -v spec-corpus 2>/dev/null); then
	say "spec-corpus is on the PATH, at $spec_corpus."
else
	say "spec-corpus is not on the PATH. It stays air-apparent's, and air-apparent's installer gives it, with the Go engine:"
	say "  $AIR_APPARENT_INSTALLER"
	say "Until mesh-intelligence/air-apparent#1098, that installer writes the Go engine over agent-kernel: run caramel-oxide's install.sh again after it, which keeps that engine as air-apparent."
fi
