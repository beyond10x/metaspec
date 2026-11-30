#!/bin/sh
# ui-version.sh: the version of the published package @beyond10x/metaspec-ui (web/ui) is the
# workspace version of Cargo.toml ([workspace.package] version), and the two packages of web/
# that depend on it pin exactly that version (web/docusaurus, web/site, and both in
# web/package-lock.json).
#
#   scripts/ui-version.sh check [<root>]   exit 0 when they agree, 1 naming each that differs
#   scripts/ui-version.sh sync [<root>]    rewrite web/ui's version and the pins to Cargo's
#
# <root> is the repository (default: the one this script is in). Exit 2: wrong usage or a file
# that names no version.

set -eu

usage() { echo "usage: ui-version.sh check|sync [<root>]" >&2; exit 2; }
[ $# -ge 1 ] && [ $# -le 2 ] || usage
mode=$1
case "$mode" in check | sync) ;; *) usage ;; esac
root=${2:-$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)}

cargo=$root/Cargo.toml
ui=$root/web/ui/package.json
lock=$root/web/package-lock.json
pinned="$root/web/docusaurus/package.json $root/web/site/package.json $lock"

want=$(sed -n '/^\[workspace.package\]$/,/^\[/s/^version = "\(.*\)"$/\1/p' "$cargo")
printf '%s\n' "$want" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' \
  || { echo "ui-version: $cargo names no workspace version <major>.<minor>.<patch>: '$want'" >&2; exit 2; }

# The version of web/ui: the first "version" line of its manifest.
uiversion() { sed -n 's/^  "version": "\([^"]*\)",$/\1/p' "$ui" | head -1; }
# The version of web/ui in the lock: the "version" line after its "name" line.
lockversion() { sed -n '/^      "name": "@beyond10x\/metaspec-ui",$/{n;s/^      "version": "\([^"]*\)",$/\1/p;}' "$lock"; }
# Each pin of web/ui in a file, one per line.
pins() { sed -n 's/^ *"@beyond10x\/metaspec-ui": "\([^"]*\)",\{0,1\}$/\1/p' "$1"; }

if [ "$mode" = sync ]; then
  for f in "$ui" $pinned; do
    tmp=$f.ui-version.$$
    sed -e "/^      \"name\": \"@beyond10x\\/metaspec-ui\",\$/{n;s/^      \"version\": \"[^\"]*\",\$/      \"version\": \"$want\",/;}" \
      -e "s/^\\( *\"@beyond10x\\/metaspec-ui\": \"\\)[^\"]*\\(\",\\{0,1\\}\\)\$/\\1$want\\2/" "$f" > "$tmp"
    if [ "$f" = "$ui" ]; then
      sed "1,/^  \"version\": \"[^\"]*\",\$/s/^  \"version\": \"[^\"]*\",\$/  \"version\": \"$want\",/" "$tmp" > "$tmp.2"
      mv "$tmp.2" "$tmp"
    fi
    cat "$tmp" > "$f"
    rm -f "$tmp"
  done
fi

bad=0
got=$(uiversion)
[ -n "$got" ] || { echo "ui-version: $ui names no version" >&2; exit 2; }
if [ "$got" != "$want" ]; then
  echo "ui-version: web/ui/package.json is $got, Cargo.toml's workspace version is $want" >&2
  bad=1
fi
got=$(lockversion)
if [ "$got" != "$want" ]; then
  echo "ui-version: web/package-lock.json holds web/ui at '$got', not $want" >&2
  bad=1
fi
for f in $pinned; do
  n=0
  for p in $(pins "$f"); do
    n=$((n + 1))
    if [ "$p" != "$want" ]; then
      echo "ui-version: ${f#"$root"/} pins @beyond10x/metaspec-ui $p, not $want" >&2
      bad=1
    fi
  done
  if [ "$n" -eq 0 ]; then
    echo "ui-version: ${f#"$root"/} does not pin @beyond10x/metaspec-ui" >&2
    bad=1
  fi
done
[ "$bad" -eq 0 ] && echo "ui-version: @beyond10x/metaspec-ui $want, as Cargo.toml"
exit "$bad"
