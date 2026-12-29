#!/bin/sh
# Prints the version of the next release: the newest vX.Y.Z tag with its patch
# number raised, or the version in Cargo.toml if that one is higher (which is
# how a new minor or major version is started).
set -eu
cd "$(dirname "$0")/.."

cargo=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
last=$(git tag --list 'v*' | sed -n 's/^v\([0-9]*\.[0-9]*\.[0-9]*\)$/\1/p' | sort -V | tail -1)
if [ -z "$last" ]; then
    echo "$cargo"
    exit
fi
next="${last%.*}.$((${last##*.} + 1))"
printf '%s\n%s\n' "$next" "$cargo" | sort -V | tail -1
