#!/bin/sh
# Tests of scripts/release.sh and of what .github/workflows/release.yml names: the archive of a
# target (its name, its one directory, the binary, LICENSE and README.md), SHA256SUMS over the
# archives, the smoke run of a binary, and the five targets, their runners and the triggers of
# the workflow.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")
sut=$here/release.sh
workflow=$root/.github/workflows/release.yml
work=$(mktemp -d "${TMPDIR:-/tmp}/release-test.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "release.test: FAIL: $1" >&2; exit 1; }

# expect <exit> <label> [args...] : run release.sh and compare the exit code; output in $work/out
expect() {
  want=$1; label=$2; shift 2
  got=0
  sh "$sut" "$@" > "$work/out" 2>&1 || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" >&2; fail "$label: exit $got, wanted $want"; }
}

# A stand-in binary: `--version` names the version in fake.version, `pack check` exits with the
# code in fake.check.
fake=$work/bin/metaspec
mkdir -p "$work/bin"
echo 1.2.3 > "$work/fake.version"
echo 0 > "$work/fake.check"
cat > "$fake" <<EOF
#!/bin/sh
case "\$1" in
  --version) echo "metaspec \$(cat "$work/fake.version")" ;;
  pack) [ "\$2" = check ] || exit 2; echo "checked \$*"; exit "\$(cat "$work/fake.check")" ;;
  *) exit 2 ;;
esac
EOF
chmod +x "$fake"
cp "$fake" "$work/bin/metaspec.exe"

# --- archive: the four Unix targets are .tar.gz, Windows is .zip
out=$work/dist
for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-apple-darwin aarch64-apple-darwin; do
  expect 0 "archive $target" archive "$target" 1.2.3 "$fake" "$out"
  archive=$out/metaspec-1.2.3-$target.tar.gz
  [ -f "$archive" ] || fail "archive $target: $archive missing"
  grep -qx "$archive" "$work/out" || fail "archive $target: the path is not printed"
  listing=$(tar -tzf "$archive" | sed 's:/$::' | sort | tr '\n' ' ')
  wanted="metaspec-1.2.3-$target metaspec-1.2.3-$target/LICENSE metaspec-1.2.3-$target/README.md metaspec-1.2.3-$target/metaspec "
  [ "$listing" = "$wanted" ] || fail "archive $target: holds '$listing', wanted '$wanted'"
done
mkdir -p "$work/unpacked"
tar -xzf "$out/metaspec-1.2.3-x86_64-unknown-linux-gnu.tar.gz" -C "$work/unpacked"
dir=$work/unpacked/metaspec-1.2.3-x86_64-unknown-linux-gnu
[ -x "$dir/metaspec" ] || fail "archive: the binary is not executable once unpacked"
cmp -s "$dir/metaspec" "$fake" || fail "archive: the binary differs"
cmp -s "$dir/LICENSE" "$root/LICENSE" || fail "archive: LICENSE differs"
cmp -s "$dir/README.md" "$root/README.md" || fail "archive: README.md differs"

expect 0 "archive windows" archive x86_64-pc-windows-msvc 1.2.3 "$work/bin/metaspec.exe" "$out"
zip=$out/metaspec-1.2.3-x86_64-pc-windows-msvc.zip
[ -f "$zip" ] || fail "archive windows: $zip missing"
listing=$(unzip -Z1 "$zip" | sed 's:/$::' | sort | tr '\n' ' ')
wanted="metaspec-1.2.3-x86_64-pc-windows-msvc metaspec-1.2.3-x86_64-pc-windows-msvc/LICENSE metaspec-1.2.3-x86_64-pc-windows-msvc/README.md metaspec-1.2.3-x86_64-pc-windows-msvc/metaspec.exe "
[ "$listing" = "$wanted" ] || fail "archive windows: holds '$listing', wanted '$wanted'"

expect 2 "archive of an unknown target" archive riscv64gc-unknown-linux-gnu 1.2.3 "$fake" "$out"
expect 2 "archive of a version that is no X.Y.Z" archive x86_64-unknown-linux-gnu v1.2.3 "$fake" "$out"
expect 2 "archive of a missing binary" archive x86_64-unknown-linux-gnu 1.2.3 "$work/none" "$out"
expect 2 "archive of a Windows binary without .exe" archive x86_64-pc-windows-msvc 1.2.3 "$fake" "$out"

# --- sums: one SHA256SUMS over every archive, in the form sha256sum writes and checks
printf 'not an archive\n' > "$out/notes.txt"
expect 0 "sums" sums "$out"
[ -f "$out/SHA256SUMS" ] || fail "sums: SHA256SUMS missing"
[ "$(wc -l < "$out/SHA256SUMS" | tr -d ' ')" = 5 ] || fail "sums: $(wc -l < "$out/SHA256SUMS") lines, wanted 5"
grep -q 'notes.txt' "$out/SHA256SUMS" && fail "sums: a file that is no archive is listed"
grep -qE '^[0-9a-f]{64}  metaspec-1\.2\.3-x86_64-pc-windows-msvc\.zip$' "$out/SHA256SUMS" \
  || fail "sums: the zip is not listed in sha256sum's form"
(cd "$out" && sha256sum --check --strict SHA256SUMS > /dev/null) || fail "sums: sha256sum -c fails"
mkdir -p "$work/empty"
expect 1 "sums of a directory without archives" sums "$work/empty"

# --- smoke: --version names the version, pack check exits 0
expect 0 "smoke" smoke "$fake" 1.2.3 fixtures/manifests/harbor.yaml fixtures/packs/harbor
grep -q '^metaspec 1.2.3$' "$work/out" || fail "smoke: --version is not logged"
grep -q 'pack check: exit 0' "$work/out" || fail "smoke: the exit of pack check is not logged"
echo 1.2.4 > "$work/fake.version"
expect 1 "smoke of a binary of another version" smoke "$fake" 1.2.3 m p
echo 1.2.3 > "$work/fake.version"
echo 1 > "$work/fake.check"
expect 1 "smoke of a binary whose pack check fails" smoke "$fake" 1.2.3 m p

expect 2 "an unknown command" unpack x

# --- attach (D372): each asset is uploaded once; an asset the release holds already is compared
# by sha256, equal is skipped, different fails naming it, and nothing is replaced.
# A stand-in of gh: the release of the tag is the directory $work/release; every call is logged.
cat > "$work/bin/gh" <<EOF
#!/bin/sh
echo "\$*" >> "$work/gh.log"
[ "\$1" = release ] || exit 2
verb=\$2
shift 3
release=$work/release
case "\$verb" in
  view)
    [ -d "\$release" ] || { echo "release not found" >&2; exit 1; }
    ls "\$release"
    ;;
  download)
    pattern= dir=.
    while [ \$# -gt 0 ]; do
      case "\$1" in
        --pattern) pattern=\$2; shift 2 ;;
        --dir) dir=\$2; shift 2 ;;
        --repo) shift 2 ;;
        *) echo "gh stand-in: download takes no \$1" >&2; exit 2 ;;
      esac
    done
    [ -f "\$release/\$pattern" ] || exit 1
    cp "\$release/\$pattern" "\$dir/"
    ;;
  upload)
    while [ \$# -gt 0 ]; do
      case "\$1" in
        --repo) shift 2 ;;
        -*) echo "gh stand-in: upload takes no \$1" >&2; exit 2 ;;
        *) cp "\$1" "\$release/"; shift ;;
      esac
    done
    ;;
  *) exit 2 ;;
esac
EOF
chmod +x "$work/bin/gh"
PATH=$work/bin:$PATH
export PATH
assets=$work/assets
mkdir -p "$assets"
cp "$out"/metaspec-* "$out/SHA256SUMS" "$out/notes.txt" "$assets/"
uploads() { grep -c '^release upload' "$work/gh.log" || true; }

expect 1 "attach to a tag without a release" attach example/metaspec 1.2.3 "$assets"
grep -q '1.2.3' "$work/out" || fail "attach without a release: the tag is not named"
[ "$(uploads)" = 0 ] || fail "attach without a release: uploaded"

mkdir "$work/release"
expect 0 "attach to an empty release" attach example/metaspec 1.2.3 "$assets"
held=$(ls "$work/release" | tr '\n' ' ')
wanted=$(cd "$assets" && ls metaspec-* SHA256SUMS | sort | tr '\n' ' ')
[ "$held" = "$wanted" ] || fail "attach: the release holds '$held', wanted '$wanted'"
for f in "$work"/release/*; do
  cmp -s "$f" "$assets/$(basename "$f")" || fail "attach: $(basename "$f") differs from the built one"
done
[ "$(uploads)" = 6 ] || fail "attach: $(uploads) uploads, wanted 6"

: > "$work/gh.log"
expect 0 "attach again, the same bytes" attach example/metaspec 1.2.3 "$assets"
[ "$(uploads)" = 0 ] || fail "attach again: uploaded $(uploads) time(s)"
[ "$(grep -c 'same sha256' "$work/out")" = 6 ] || fail "attach again: not every asset is named as skipped"

: > "$work/gh.log"
rm "$work/release/SHA256SUMS"
printf 'other bytes\n' > "$work/release/metaspec-1.2.3-x86_64-pc-windows-msvc.zip"
expect 1 "attach over an asset with other bytes" attach example/metaspec 1.2.3 "$assets"
grep -q 'metaspec-1.2.3-x86_64-pc-windows-msvc.zip' "$work/out" || fail "attach over other bytes: the asset is not named"
[ "$(uploads)" = 0 ] || fail "attach over other bytes: uploaded before failing"
[ "$(cat "$work/release/metaspec-1.2.3-x86_64-pc-windows-msvc.zip")" = "other bytes" ] \
  || fail "attach over other bytes: the asset was replaced"

rm "$assets/SHA256SUMS"
expect 1 "attach without SHA256SUMS" attach example/metaspec 1.2.3 "$assets"
expect 2 "attach with a tag that is no X.Y.Z" attach example/metaspec v1.2.3 "$assets"

# --- imports (D373): the dependents dumpbin lists for the Windows binary name no VCRUNTIME*.dll
printf 'Dump of file metaspec.exe\r\n\r\nFile Type: EXECUTABLE IMAGE\r\n\r\n  Image has the following dependencies:\r\n\r\n    KERNEL32.dll\r\n    ntdll.dll\r\n\r\n  Summary\r\n' > "$work/static.txt"
expect 0 "imports of a statically linked runtime" imports "$work/static.txt"
grep -q 'KERNEL32.dll' "$work/out" || fail "imports: the dependents are not listed"
sed 's/    ntdll.dll/    VCRUNTIME140.dll/' "$work/static.txt" > "$work/dynamic.txt"
expect 1 "imports naming VCRUNTIME140.dll" imports "$work/dynamic.txt"
grep -q 'VCRUNTIME140.dll' "$work/out" || fail "imports: the DLL is not named"
sed 's/    ntdll.dll/    vcruntime140_1.dll/' "$work/static.txt" > "$work/dynamic.txt"
expect 1 "imports naming vcruntime140_1.dll" imports "$work/dynamic.txt"
printf 'Dump of file metaspec.exe\r\n\r\n  Summary\r\n' > "$work/none.txt"
expect 1 "imports of a listing without dependents" imports "$work/none.txt"
expect 2 "imports of a missing listing" imports "$work/missing.txt"

# --- the ess stand-in of the smoke step: replays one compile answer, refuses anything else
rustc --edition 2024 -o "$work/ess" "$here/ess-replay.rs" || fail "ess-replay.rs does not build"
printf '{"answer": true}\n' > "$work/answer.json"
env ESS_REPLAY_ANSWER="$work/answer.json" "$work/ess" specify compile --path . --format json > "$work/replayed" \
  || fail "ess replay: the compile call fails"
cmp -s "$work/replayed" "$work/answer.json" || fail "ess replay: the answer differs"
[ "$("$work/ess" --version)" = "ess replay" ] || fail "ess replay: --version"
got=0
env ESS_REPLAY_ANSWER="$work/answer.json" "$work/ess" specify validate --path . --format json > /dev/null 2>&1 || got=$?
[ "$got" -eq 2 ] || fail "ess replay: another call exits $got, wanted 2"
got=0
env -u ESS_REPLAY_ANSWER "$work/ess" specify compile --path . --format json > /dev/null 2>&1 || got=$?
[ "$got" -eq 2 ] || fail "ess replay: without an answer exits $got, wanted 2"

# --- the workflow builds every target of D319 on its native runner, with these triggers, and
# calls the steps above. The guards of publication (permissions, which event attaches, which pull
# requests run the workflow, which binary is smoked and packed) are checked once, in
# scripts/release-adversary.test.sh.
[ -f "$workflow" ] || fail "workflow: $workflow missing"
for pair in \
  x86_64-unknown-linux-gnu:ubuntu-22.04 \
  aarch64-unknown-linux-gnu:ubuntu-22.04-arm \
  x86_64-apple-darwin:macos-15-intel \
  aarch64-apple-darwin:macos-15 \
  x86_64-pc-windows-msvc:windows-2022; do
  target=${pair%%:*}
  runner=${pair#*:}
  grep -A1 -E "^ +- target: $target\$" "$workflow" | grep -qE "^ +runner: $runner\$" \
    || fail "workflow: $target is not built on $runner"
done
[ "$(grep -cE '^ +- target: ' "$workflow")" = 5 ] || fail "workflow: not exactly five targets"
grep -qE "^ +- '\[0-9\]\+\.\[0-9\]\+\.\[0-9\]\+'$" "$workflow" || fail "workflow: no version tag trigger"
grep -qE '^  workflow_dispatch:' "$workflow" || fail "workflow: no workflow_dispatch"
grep -q 'scripts/release.sh sums' "$workflow" || fail "workflow: does not write SHA256SUMS with release.sh"
grep -q 'sh scripts/release.sh attach "\$REPOSITORY" "\$TAG" dist' "$workflow" \
  || fail "workflow: does not attach with release.sh"
grep -q -- '--clobber' "$workflow" && fail "workflow: an asset on the release may be replaced (--clobber)"
grep -q 'gh release upload' "$workflow" && fail "workflow: uploads past release.sh attach"
grep -B12 'scripts/release.sh imports' "$workflow" | grep -qF "if: matrix.target == 'x86_64-pc-windows-msvc'" \
  || fail "workflow: the imports of the Windows binary are not checked on its runner"

# --- D373: the Windows binary links the C runtime statically, for that target only
config=$root/.cargo/config.toml
[ -f "$config" ] || fail "config: $config missing"
awk '/^\[target\.x86_64-pc-windows-msvc\]$/ { t = 1; next } /^\[/ { t = 0 } t' "$config" \
  | grep -qF 'rustflags = ["-C", "target-feature=+crt-static"]' \
  || fail "config: x86_64-pc-windows-msvc does not link the C runtime statically"
[ "$(grep -c 'crt-static' "$config")" = 1 ] || fail "config: crt-static is set for more than one target"

echo "release.test: ok"
