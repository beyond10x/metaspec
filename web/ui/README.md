# @beyond10x/metaspec-ui

The components of [metaspec](https://github.com/beyond10x/metaspec)'s docs site, and the web
component `<metaspec-graph>`, which draws a metaspec architecture graph in any page: plain HTML,
Vue or React. The version is metaspec's.

## Draw a graph in a page

The graph is drawn from a scene that metaspec lays out at build time; the page runs no layout.

1. Write the pages of a pack with metaspec:

   ```sh
   metaspec docs build --manifest <file> --pack <dir> --out <dir>
   ```

   Each page of the pack is `<out>/<pack>/pages/<id>.json` (`id` such as `plan/cove`). Its
   `data["scene-N"]` is one view of the document: a scene (`metaspec-scene/1`), or for a view
   with hubs the pair of it and its `/edges` view (`{"views": [...]}`). The pack's presentation
   table is `presentation` in `<out>/<pack>/site.json`.

2. Load the element and give it the scene. The page loads the built file by its path, here where
   the page's server serves the installed package:

   ```html
   <metaspec-graph id="graph"></metaspec-graph>
   <script type="module" src="/node_modules/@beyond10x/metaspec-ui/dist/element.js"></script>
   <script type="module">
     const page = await (await fetch('/pages/plan/cove.json')).json();
     const site = await (await fetch('/site.json')).json();
     const graph = document.getElementById('graph');
     graph.presentation = site.presentation;
     graph.scene = page.data['scene-1'];
     graph.addEventListener('metaspec-select', (e) => console.log(e.detail));
   </script>
   ```

A bare `import '@beyond10x/metaspec-ui/element'` resolves only with an import map that maps the
name to the file, or in a page built by a bundler (Vite, webpack, esbuild).

`dist/element.js` holds React and the styles; the page needs nothing else. The element draws in
its own shadow root, so the page's styles do not reach the drawing: the text properties an
ancestor passes on (direction, letter and word spacing, case, font style, weight and variant, line
height, alignment) are reset on the element.

| Property or attribute | What it is |
|---|---|
| `scene` | a scene, or `{views: [scene, edgesScene]}`, or its JSON text |
| `presentation` | optional: the pack's presentation table, or its JSON text; without it the blocks are drawn by their colour and metaspec's icons |
| `selected` | optional: the part or link drawn as selected, `{kind, id}`, a list of them, or its JSON text |
| `theme` | optional: `light` (the default) or `dark` |

Each is a property and an attribute (JSON text, but `theme`). Input that is not a scene or a presentation
table draws nothing and throws nothing; the element sends `metaspec-error` with the reason.

| Event | `detail` |
|---|---|
| `metaspec-select` (bubbles, composed) | `{kind: 'part' \| 'link', id, links?, members?}` |
| `metaspec-error` (bubbles, composed) | `{reason}`: why the element draws nothing (or, for `selected`, no selection) |

### Light and dark

The attribute (and property) `theme` picks the colours: `theme="dark"` draws the dark set of
metaspec's palette, `theme="light"` and no attribute the light set; any other value is light. With
`theme` set, the element paints its backdrop in the theme's `--sa-bg` and takes the theme's
scrollbars (`color-scheme: light` or `dark`), whatever the page's `color-scheme` is. A change of
`theme` or of a variable redraws nothing; no box moves.

The element reads neither the page's `prefers-color-scheme` nor its `data-theme`: the host sets
`theme`. It reads no variable an ancestor sets either, but the two font variables below: each
variable of this table is declared inside the element, so a variable is set on the element itself
(`metaspec-graph { --sa-bg: #fff }`, or `el.style.setProperty('--sa-bg', '#fff')`), where it wins
over both sets of the palette.

| Variable | What it colours |
|---|---|
| `--sa-bg` | the page: backdrop, pills, containers |
| `--sa-fg` | text |
| `--sa-muted` | secondary text: legend, band titles |
| `--sa-line` | edges, arrowheads, pill borders |
| `--sa-band` | the bands of the rows |
| `--sa-finding` | finding marks and marked boxes and edges |
| `--sa-finding-fg` | the text of a finding mark |
| `--sa-link` | the selected part or link, focus rings |
| `--sa-live-ok` | live status `ok`: dot and pill border |
| `--sa-live-info` | live status `info` |
| `--sa-live-warn` | live status `warn` |
| `--sa-live-bad` | live status `bad` |
| `--sa-live-idle` | live status `idle` |
| `--sa-fill` | the fill of a box, set per colour class `.sa-c-<name>`, not on the element |
| `--sa-stroke` | the border and icon of a box, set per colour class, not on the element |
| `--sa-inactive-opacity` | the opacity of an inactive part and its links, default `0.7` |

`--sa-card`, `--sa-edge` and `--sa-rule` are mixed from these. The fonts follow
`--b10x-font-sans` and `--b10x-font-mono`, set on the element or on an ancestor; a font wider than the default may overflow a box,
because the boxes are laid out by metaspec at build time. There are no size variables.

In Vue, mark the tag as a custom element (`compilerOptions.isCustomElement: (tag) => tag ===
'metaspec-graph'`) and bind the properties with `.prop`: `<metaspec-graph :scene.prop="scene"
@metaspec-select="pick" />`. In React 19: `<metaspec-graph scene={scene} />`; importing the
element declares the tag for TypeScript (`React.JSX.IntrinsicElements`).

## The components

`GraphView`, `GraphSwitch` and the other components draw the data of a generated page in a React
page; React 19 and React DOM are its peers. They are optional, since the element bundles its own
React. Import `@beyond10x/metaspec-ui/styles.css` and `@beyond10x/metaspec-ui/palette.css`
beside them. `ICONS` is metaspec's icon table.

## Publishing

`.github/workflows/publish-ui.yml` packs the package on every pull request that touches it and
runs `npm publish --dry-run` with no token. It publishes on a pushed version tag only, and only
once the repository's owner has made three settings:

1. the repository variable `METASPEC_UI_PUBLISH` set to `yes`; until then the job `allowed` is
   skipped, and so is the publish job, which needs it, so a version tag publishes nothing;
2. the environment `npm`, protected by required reviewers and limited to version tags;
3. the secret `NPM_TOKEN` of that environment, a token of npm that may publish
   `@beyond10x/metaspec-ui`.

A job that names an environment the repository does not have creates it without protection;
setting the variable last keeps that from happening.

## License

Apache-2.0
