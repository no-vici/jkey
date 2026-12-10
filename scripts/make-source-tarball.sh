#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
if [[ -z "$version" ]]; then
  echo "could not read version from Cargo.toml" >&2
  exit 1
fi

tarball="jkey-$version.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/jkey-$version"
cp -a Cargo.toml src README.md PKGBUILD "$tmp/jkey-$version/"
[[ -f Cargo.lock ]] && cp -a Cargo.lock "$tmp/jkey-$version/"
tar -czf "$tarball" -C "$tmp" "jkey-$version"
echo "Created $tarball"
