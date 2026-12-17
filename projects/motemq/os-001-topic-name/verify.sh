#!/bin/sh
set -eu
dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
rev=76953bc4342d74faf73415010164ef3747ddb71d
file=crates/mqtt-protocol/src/lib.rs
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
case $# in
    0) curl -fsSL --max-time 45 --retry 1 -H "Accept: application/vnd.github.raw+json" \
          "https://api.github.com/repos/byx-darwin/motemq/contents/$file?ref=$rev" -o "$tmp/lib.rs" ;;
    1) git -C "$1" show "$rev:$file" > "$tmp/lib.rs" ;;
    *) echo 'Usage: sh verify.sh [path-to-motemq]' >&2; exit 2 ;;
esac
if command -v sha256sum >/dev/null; then
    digest=$(sha256sum < "$tmp/lib.rs")
else
    digest=$(shasum -a 256 < "$tmp/lib.rs")
fi
if [ "${digest%% *}" != 80b7a36a825d2d159df492d7df45a44f8c8fc00e70fab7948cdbbb88c346db82 ]; then
    echo 'Source SHA-256 mismatch' >&2
    exit 1
fi
cp "$dir/Cargo.toml.in" "$tmp/Cargo.toml"
cp "$dir/Cargo.lock.in" "$tmp/Cargo.lock"
cp "$dir/os001.rs" "$tmp/"
cargo test --locked --manifest-path "$tmp/Cargo.toml" --test os001
