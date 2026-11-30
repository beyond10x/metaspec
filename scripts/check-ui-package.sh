#!/bin/sh
# check-ui-package.sh: the published package @beyond10x/metaspec-ui (web/ui) as a page outside
# this repository gets it. Builds web/ui, then:
#
#   1. `npm pack --dry-run` lists only dist/**, LICENSE, README.md and package.json (npm adds the
#      manifest to every tarball), with the element, the components and both style sheets; the
#      JSON of npm 10 and of npm 11 and later is read by scripts/ui-pack-files.mjs;
#   2. a scratch consumer under target/ui-consumer holds only the unpacked tarball and React
#      (react, react-dom, scheduler, copied from web/node_modules) and bundles two entries with
#      its own esbuild call, no alias and no other package: one imports the element and
#      `pairSelection` from it (`@beyond10x/metaspec-ui/element`, D486; the tarball's
#      dist/element.js must export it), one the React components; every input of each bundle
#      lies in the consumer, and no bundle names @docusaurus, docs-system or this repository's
#      path;
#   3. the same consumer, with @types/react, typechecks a page in the README's React form, and
#      `pairSelection` imported from the element entry, against the tarball's types, with no
#      skipLibCheck.
#
#   scripts/check-ui-package.sh
#
# Needs `npm ci` in web/. Exit 0: the package is as above; 1 otherwise.

set -eu
LC_ALL=C
export LC_ALL

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
web=$root/web
ui=$web/ui
out=$root/target/ui-consumer
esbuild=$web/node_modules/.bin/esbuild

fail() { echo "check-ui-package: FAIL: $1" >&2; exit 1; }
[ -x "$esbuild" ] || fail "no $esbuild; run npm ci in web/"

mkdir -p "$root/target"
(cd "$web" && npm run build --workspace ui --silent)

# 1. The files of the tarball.
(cd "$ui" && npm pack --dry-run --json --silent) > "$root/target/ui-pack.json"
files=$(node "$root/scripts/ui-pack-files.mjs" "$root/target/ui-pack.json") || fail "npm pack --json: see the line above"
files=$(echo "$files" | sort)
echo "$files" | grep -vE '^(dist/.+|LICENSE|README\.md|package\.json)$' > "$root/target/ui-pack.extra" || true
[ ! -s "$root/target/ui-pack.extra" ] || fail "the tarball holds more than dist/**, LICENSE, README.md and package.json: $(tr '\n' ' ' < "$root/target/ui-pack.extra")"
for f in LICENSE README.md package.json dist/index.js dist/index.d.ts dist/element.js dist/element.d.ts dist/styles.css dist/palette.css; do
  echo "$files" | grep -qx "$f" || fail "the tarball holds no $f"
done
echo "check-ui-package: npm pack lists $(echo "$files" | wc -l | tr -d ' ') files: dist/**, LICENSE, README.md, package.json"

# 2. A scratch consumer of the tarball.
rm -rf "$out"
mkdir -p "$out/pkg" "$out/node_modules/@beyond10x/metaspec-ui" "$out/src"
(cd "$ui" && npm pack --silent --pack-destination "$out/pkg") > /dev/null
tarball=$(find "$out/pkg" -name 'beyond10x-metaspec-ui-*.tgz' | head -1)
[ -n "$tarball" ] || fail "npm pack wrote no tarball"
tar -xzf "$tarball" -C "$out/node_modules/@beyond10x/metaspec-ui" --strip-components=1
for dep in react react-dom scheduler; do
  [ -d "$web/node_modules/$dep" ] || fail "no $dep in web/node_modules"
  cp -R "$web/node_modules/$dep" "$out/node_modules/$dep"
done
grep -qE '[{,]([A-Za-z_$][A-Za-z0-9_$]* as )?pairSelection[,}]' "$out/node_modules/@beyond10x/metaspec-ui/dist/element.js" \
  || fail "the tarball's dist/element.js does not export pairSelection (D486)"
printf '%s\n' "import {pairSelection} from '@beyond10x/metaspec-ui/element';" \
  "const el = document.createElement('metaspec-graph');" \
  "document.body.append(el);" \
  "el.selected = pairSelection([['zz_a', 'zz_b']], 'a', {kind: 'part', id: 'zz_a'});" > "$out/src/element.js"
printf '%s\n' "import {createElement} from 'react';" "import {createRoot} from 'react-dom/client';" \
  "import {GraphView, ICONS} from '@beyond10x/metaspec-ui';" \
  "createRoot(document.body).render(createElement(GraphView, {data: globalThis.scene, presentation: {blocks: {}, groups: [], icons: ICONS, vocabulary: {}}}));" \
  > "$out/src/react.js"
for entry in element react; do
  (cd "$out" && "$esbuild" "src/$entry.js" --bundle --format=esm --platform=browser \
    --define:process.env.NODE_ENV='"production"' --metafile="meta-$entry.json" --outfile="dist/$entry.js" --log-level=warning)
  node -e 'for (const i of Object.keys(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).inputs)) console.log(i)' "$out/meta-$entry.json" \
    | grep -vE '^(src/|node_modules/)' > "$out/outside-$entry.txt" || true
  [ ! -s "$out/outside-$entry.txt" ] || fail "the $entry bundle reads files outside the consumer: $(head -3 "$out/outside-$entry.txt" | tr '\n' ' ')"
  for word in '@docusaurus' 'docs-system' "$root"; do
    if grep -qF -- "$word" "$out/dist/$entry.js"; then fail "the $entry bundle names $word"; fi
  done
done
grep -qF 'metaspec-graph' "$out/dist/element.js" || fail "the element bundle does not define metaspec-graph"
grep -qF 'metaspec-select' "$out/dist/element.js" || fail "the element bundle sends no metaspec-select"

# 3. The README's React form typechecks against the tarball's types, the package's own types
#    checked too (no skipLibCheck): `<metaspec-graph scene={scene} />` and the element's events.
for dep in @types/react csstype; do
  [ -d "$web/node_modules/$dep" ] || fail "no $dep in web/node_modules"
  mkdir -p "$(dirname "$out/node_modules/$dep")"
  cp -R "$web/node_modules/$dep" "$out/node_modules/$dep"
done
printf '%s\n' "import {pairSelection, type Pairs, type Side} from '@beyond10x/metaspec-ui/element';" \
  "import type {GraphSwitchData, Scene} from '@beyond10x/metaspec-ui';" \
  "const pairs: Pairs = [['zz_a', 'zz_b']];" "const side: Side = 'b';" \
  "export const paired = pairSelection(pairs, side, null);" \
  "declare const scene: Scene;" "declare const pair: GraphSwitchData;" \
  "export const one = <metaspec-graph scene={scene} selected={{kind: 'part', id: 'a'}} className=\"g\" />;" \
  "export const two = <metaspec-graph scene={pair} presentation='{}' />;" \
  "const el = document.createElement('metaspec-graph');" \
  "el.scene = scene;" \
  "el.addEventListener('metaspec-select', (e) => e.detail.id);" \
  "el.addEventListener('metaspec-error', (e) => e.detail.reason);" > "$out/src/page.tsx"
printf '%s\n' '{"compilerOptions": {"target": "ES2022", "lib": ["ES2022", "DOM", "DOM.Iterable"], "module": "ESNext",' \
  '"moduleResolution": "Bundler", "jsx": "react-jsx", "strict": true, "skipLibCheck": false, "noEmit": true, "types": []},' \
  '"files": ["src/page.tsx"]}' > "$out/tsconfig.json"
(cd "$out" && "$web/node_modules/.bin/tsc" -p tsconfig.json) || fail "the README's React form does not typecheck against the tarball's types"
echo "check-ui-package: a consumer of the tarball and React bundles the element ($(wc -c < "$out/dist/element.js" | tr -d ' ') bytes) and the components ($(wc -c < "$out/dist/react.js" | tr -d ' ') bytes) from its own files; the React form typechecks against its types"
