#!/bin/sh
# The steps of .github/workflows/release.yml that touch a built binary, so that a local run and
# the workflow do the same.
#
#   release.sh archive <target> <version> <binary> <out-dir>
#       Writes <out-dir>/metaspec-<version>-<target>.tar.gz (.zip for the Windows target) with
#       one directory metaspec-<version>-<target>/ holding the binary (metaspec, or metaspec.exe
#       on Windows), LICENSE and README.md, and prints its path.
#   release.sh sums <dir>
#       Writes <dir>/SHA256SUMS over every metaspec-*.tar.gz and metaspec-*.zip in <dir>, in the
#       form sha256sum writes, and checks it.
#   release.sh smoke <binary> <version> <manifest> <pack-dir>
#       Runs `<binary> --version`, which must name <version>, and `<binary> pack check --manifest
#       <manifest> --pack <pack-dir>`, which must exit 0. `pack check` runs the ess on PATH.
#   release.sh attach <repository> <tag> <dir>
#       Attaches SHA256SUMS and every metaspec-*.tar.gz and metaspec-*.zip of <dir> to the release
#       of <tag> with `gh`. An asset the release holds already is downloaded and compared by
#       sha256: the same bytes are skipped, other bytes fail naming the asset, before anything is
#       uploaded. Nothing on the release is replaced. Fails when the tag has no release.
#   release.sh imports <listing>
#       Reads what `dumpbin /dependents` printed for the Windows binary, lists the DLLs and fails
#       when one is a VCRUNTIME*.dll (the C runtime must be linked statically) or when the
#       listing names no dependencies.
#
# Exit 0 done, 1 a step failed, 2 bad usage.

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")

usage() { echo "release.sh: $1" >&2; exit 2; }

archive() {
  [ $# -eq 4 ] || usage "archive <target> <version> <binary> <out-dir>"
  target=$1 version=$2 binary=$3 out=$4
  case "$target" in
    x86_64-unknown-linux-gnu | aarch64-unknown-linux-gnu | x86_64-apple-darwin | aarch64-apple-darwin)
      name=metaspec kind=tar.gz ;;
    x86_64-pc-windows-msvc)
      name=metaspec.exe kind=zip ;;
    *) usage "no release target $target" ;;
  esac
  printf '%s\n' "$version" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' \
    || usage "the version $version is no <major>.<minor>.<patch>"
  [ -f "$binary" ] || usage "no binary $binary"
  case "$binary" in
    *.exe) [ "$name" = metaspec.exe ] || usage "$binary is a Windows binary; $target takes metaspec" ;;
    *) [ "$name" = metaspec ] || usage "$target takes metaspec.exe, not $binary" ;;
  esac
  package=metaspec-$version-$target
  mkdir -p "$out"
  out=$(CDPATH= cd -- "$out" && pwd)
  stage=$out/$package
  rm -rf "$stage" "$out/$package.$kind"
  mkdir "$stage"
  cp "$binary" "$stage/$name"
  chmod 0755 "$stage/$name"
  cp "$root/LICENSE" "$root/README.md" "$stage/"
  case "$kind" in
    tar.gz) COPYFILE_DISABLE=1 tar -C "$out" -czf "$out/$package.tar.gz" "$package" ;;
    zip)
      if command -v 7z > /dev/null 2>&1; then
        (cd "$out" && 7z a -tzip -bso0 -bsp0 "$package.zip" "$package" > /dev/null)
      else
        (cd "$out" && zip -qr "$package.zip" "$package")
      fi
      ;;
  esac
  rm -rf "$stage"
  echo "$out/$package.$kind"
}

sums() {
  [ $# -eq 1 ] || usage "sums <dir>"
  dir=$1
  cd "$dir"
  set --
  for file in metaspec-*.tar.gz metaspec-*.zip; do
    if [ -f "$file" ]; then set -- "$@" "$file"; fi
  done
  [ $# -gt 0 ] || { echo "release.sh: no metaspec-*.tar.gz or metaspec-*.zip in $dir" >&2; exit 1; }
  sha256sum "$@" > SHA256SUMS
  sha256sum --check --strict SHA256SUMS
  cat SHA256SUMS
}

smoke() {
  [ $# -eq 4 ] || usage "smoke <binary> <version> <manifest> <pack-dir>"
  binary=$1 version=$2 manifest=$3 pack=$4
  printed=$("$binary" --version) || { echo "release.sh: $binary --version failed" >&2; exit 1; }
  echo "$printed"
  if [ "${printed##* }" != "$version" ]; then
    echo "release.sh: $binary names ${printed##* }, not $version" >&2
    exit 1
  fi
  code=0
  "$binary" pack check --manifest "$manifest" --pack "$pack" || code=$?
  echo "pack check: exit $code"
  [ "$code" -eq 0 ] || exit 1
}

digest() { sha256sum < "$1" | cut -d ' ' -f 1; }

attach() {
  [ $# -eq 3 ] || usage "attach <repository> <tag> <dir>"
  repository=$1 tag=$2 dir=$3
  printf '%s\n' "$tag" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' \
    || usage "the tag $tag is no <major>.<minor>.<patch>"
  [ -d "$dir" ] || usage "no directory $dir"
  dir=$(CDPATH= cd -- "$dir" && pwd)
  [ -f "$dir/SHA256SUMS" ] || { echo "release.sh: no SHA256SUMS in $dir" >&2; exit 1; }
  held=$(gh release view "$tag" --repo "$repository" --json assets --jq '.assets[].name') \
    || { echo "release.sh: $tag has no release on $repository; create it, then attach again" >&2; exit 1; }
  fetched=$(mktemp -d "${TMPDIR:-/tmp}/release-attach.XXXXXX")
  trap 'rm -rf "$fetched"' EXIT INT TERM
  set --
  for file in "$dir"/metaspec-*.tar.gz "$dir"/metaspec-*.zip "$dir/SHA256SUMS"; do
    if [ -f "$file" ]; then set -- "$@" "$file"; fi
  done
  # First every asset the release holds is compared; nothing is uploaded when one differs.
  differ=0
  for file in "$@"; do
    name=$(basename "$file")
    printf '%s\n' "$held" | grep -qxF "$name" || continue
    gh release download "$tag" --repo "$repository" --pattern "$name" --dir "$fetched" \
      || { echo "release.sh: $name on the release of $tag cannot be downloaded" >&2; exit 1; }
    if [ "$(digest "$fetched/$name")" = "$(digest "$file")" ]; then
      echo "$name: on the release already, the same sha256; skipped"
    else
      echo "release.sh: $name on the release of $tag has another sha256 than the one built" >&2
      differ=1
    fi
  done
  [ "$differ" -eq 0 ] || exit 1
  for file in "$@"; do
    name=$(basename "$file")
    printf '%s\n' "$held" | grep -qxF "$name" && continue
    gh release upload "$tag" --repo "$repository" "$file"
    echo "$name: attached"
  done
}

imports() {
  [ $# -eq 1 ] || usage "imports <listing>"
  [ -f "$1" ] || usage "no listing $1"
  dlls=$(tr -d '\r' < "$1" | awk '
    /Image has the following dependencies:/ { inlist = 1; next }
    inlist && /^ *Summary/ { exit }
    inlist && NF == 1 { print $1 }
  ')
  [ -n "$dlls" ] || { echo "release.sh: $1 names no dependencies" >&2; exit 1; }
  printf '%s\n' "$dlls"
  runtime=$(printf '%s\n' "$dlls" | grep -iE '^vcruntime[0-9_]*\.dll$' || true)
  if [ -n "$runtime" ]; then
    echo "release.sh: the binary needs $(echo "$runtime" | tr '\n' ' ')- link the C runtime statically" >&2
    exit 1
  fi
}

[ $# -ge 1 ] || usage "archive | sums | smoke | attach | imports"
command=$1
shift
case "$command" in
  archive) archive "$@" ;;
  sums) sums "$@" ;;
  smoke) smoke "$@" ;;
  attach) attach "$@" ;;
  imports) imports "$@" ;;
  *) usage "no command $command; archive | sums | smoke | attach | imports" ;;
esac
