#!/bin/sh
# Installs the FiveRS runtime into a Linux FXServer folder, or removes it.
#
# Does what docs/server/installation.md describes by hand:
#
#   1. checks that the folder holds FXServer of the build this release is
#      made for, and that the server is not running;
#   2. checks libcitizen-scripting-wasm.so and libcitizen-scripting-wasm.json
#      against SHA256SUMS, all next to this script, and copies them next to
#      FXServer, in alpine/opt/cfx-server;
#   3. adds "citizen:scripting:wasm" to components.json, after
#      "citizen:scripting:lua", keeping a copy of the original file as
#      components.json.bak.
#
# --uninstall removes the entry from components.json and the two files.
#
# Unpack the release into the server folder, the one with run.sh, and run
# "sh install.sh" there, or run it from anywhere with --server.
#
# Options:
#   --server DIR   the FXServer folder, the one with run.sh and alpine/.
#                  Default: the folder of this script.
#   --uninstall    removes FiveRS from the server instead of installing it.
#   --force        installs on another FXServer build than the one the
#                  release is made for. The runtime may then fail to load or
#                  crash the server.
set -eu

# The FXServer build this release is built and tested for.
fxserver_build=38435
component='citizen:scripting:wasm'
library='libcitizen-scripting-wasm.so'
metadata='libcitizen-scripting-wasm.json'

step() { printf '==> %s\n' "$*"; }
fail() {
	printf 'ERROR: %s\n' "$*" >&2
	exit 1
}

here=$(cd "$(dirname "$0")" && pwd)
server=$here
uninstall=
force=
while [ $# -gt 0 ]; do
	case $1 in
	--server)
		[ $# -ge 2 ] || fail '--server needs a folder.'
		server=$2
		shift 2
		;;
	--uninstall) uninstall=1; shift ;;
	--force) force=1; shift ;;
	-h | --help)
		sed -n '2,/^set -eu/p' "$0" | sed -e '$d' -e 's/^# \{0,1\}//'
		exit 0
		;;
	*) fail "Unknown option: $1 (see --help)." ;;
	esac
done

# The server folder: the official layout keeps the binaries in
# alpine/opt/cfx-server, next to run.sh; a folder with FXServer itself is
# taken as it is.
[ -d "$server" ] || fail "No folder '$server'."
server=$(cd "$server" && pwd)
if [ -f "$server/alpine/opt/cfx-server/FXServer" ]; then
	bin=$server/alpine/opt/cfx-server
elif [ -f "$server/FXServer" ]; then
	bin=$server
else
	fail "No FXServer in '$server' or in its alpine/opt/cfx-server: give the server folder, the one with run.sh, with --server."
fi
components=$bin/components.json
[ -f "$components" ] || fail "No components.json in $bin."

# A running server keeps the component loaded and rewrites nothing, but
# the change would only apply at its next start, half done.
if command -v pgrep >/dev/null 2>&1 && pgrep -f "$bin/FXServer" >/dev/null 2>&1; then
	fail 'The server is running: stop it, then run the installer again.'
fi

save_components() {
	# $1: the new content, in a temporary file.
	[ -f "$components.bak" ] || cp "$components" "$components.bak"
	cat "$1" >"$components"
	rm -f "$1"
}

if [ -n "$uninstall" ]; then
	step "Removing FiveRS from $bin"
	if grep -q "\"$component\"" "$components"; then
		tmp=$(mktemp)
		grep -v "\"$component\"" "$components" >"$tmp"
		save_components "$tmp"
	fi
	rm -f "$bin/$library" "$bin/$metadata"
	step 'FiveRS removed. Resources that use .wasm scripts no longer start.'
	exit 0
fi

# The FXServer build, as the server records it: "v1.0.0.<build> linux".
impl=$bin/libcitizen-server-impl.so
[ -f "$impl" ] || fail "No libcitizen-server-impl.so in $bin."
build=$(grep -aoE 'v1\.0\.0\.[0-9]+ linux' "$impl" | head -n 1 | sed -e 's/^v1\.0\.0\.//' -e 's/ linux$//')
if [ "$build" != "$fxserver_build" ]; then
	if [ -n "$build" ]; then found="build $build"; else found='an FXServer whose build is unknown'; fi
	if [ -z "$force" ]; then
		other=
		[ -n "$build" ] && other=" or a FiveRS release made for build $build"
		fail "This FiveRS release is for FXServer build $fxserver_build, and $bin holds $found. Use the official FXServer build $fxserver_build$other. --force installs anyway; the runtime may then fail to load or crash the server."
	fi
	printf 'WARNING: installing on %s, not on build %s (--force).\n' "$found" "$fxserver_build" >&2
fi

# The files, checked against SHA256SUMS of the release.
sums=$here/SHA256SUMS
[ -f "$sums" ] || fail 'No SHA256SUMS next to this script.'
command -v sha256sum >/dev/null 2>&1 || fail 'sha256sum is needed to check the files (coreutils or busybox).'
for name in "$library" "$metadata"; do
	[ -f "$here/$name" ] || fail "No $name next to this script."
	expected=$(awk -v name="$name" '{ file = $2; sub(/^\*/, "", file); if (file == name) { print tolower($1); exit } }' "$sums")
	[ -n "$expected" ] || fail "SHA256SUMS has no line for $name."
	actual=$(sha256sum "$here/$name" | cut -d ' ' -f 1)
	[ "$actual" = "$expected" ] || fail "$name is damaged or not the one of this release (SHA-256 $actual). Download the release again."
done

step "Installing FiveRS into $bin (FXServer build ${build:-unknown})"
for name in "$library" "$metadata"; do
	[ "$here/$name" -ef "$bin/$name" ] || cp -f "$here/$name" "$bin/$name"
done
chmod 755 "$bin/$library"

if ! grep -q "\"$component\"" "$components"; then
	grep -q '"citizen:scripting:lua",' "$components" || fail 'components.json has no "citizen:scripting:lua", entry.'
	tmp=$(mktemp)
	awk -v entry="\"$component\"," '
		{ print }
		/"citizen:scripting:lua",/ && !done {
			match($0, /^[ \t]*/)
			print substr($0, 1, RLENGTH) entry
			done = 1
		}' "$components" >"$tmp"
	save_components "$tmp"
fi

step 'FiveRS installed.'
echo 'Start the server and type wasm_stats in its console: it prints "wasm_stats: runtimes=0 stores=0 modules=0".'
echo 'An FXServer update replaces components.json: run the installer again after it, with a FiveRS release made for the new build.'
