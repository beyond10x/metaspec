import {expect, test} from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

// The web component <metaspec-graph> (web/ui/dist/element.js, built by `task ux`) in a page that
// is not the docs site and holds hostile global rules for svg: a box keeps the fill and stroke
// of its palette colour, because the element draws in its own shadow root with its own styles.
// On a hand-written scene of invented words.

const element = path.resolve(__dirname, '../../ui/dist/element.js');

const scene = {
  format: 'metaspec-scene/1',
  document: 'zz/doc.yaml',
  view: {id: 'zz_v', title: 'zz V', layout: 'layers', implicit: false},
  width: 320,
  height: 120,
  rows: [],
  boxes: [
    {id: 'zz_alpha', label: 'zz_alpha', lines: [], colour: 'blue', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: 'zz_alpha', x: 10, y: 30, w: 120, h: 48},
    {id: 'zz_bravo', label: 'zz_bravo', lines: [], colour: 'green', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: 'zz_bravo', x: 180, y: 30, w: 120, h: 48},
  ],
  edges: [],
  marks: [],
  legend: [],
};

test('a box of <metaspec-graph> keeps its palette colour under hostile global svg rules', async ({page}) => {
  await page.setContent(
    '<!doctype html><html><head><style>svg, svg * { fill: rgb(255, 0, 0) !important; stroke: rgb(255, 0, 0) !important; } rect { fill: rgb(255, 0, 0) !important; } .sa-scene__body { fill: rgb(255, 0, 0) !important; }</style></head><body><metaspec-graph></metaspec-graph></body></html>',
  );
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    (document.querySelector('metaspec-graph') as HTMLElement & {scene: unknown}).scene = s;
  }, scene);
  const body = page.locator('metaspec-graph g[data-id="zz_alpha"] > rect.sa-scene__body');
  await expect(body).toHaveCount(1);
  const drawn = await body.evaluate((e) => {
    const s = getComputedStyle(e);
    return {fill: s.fill, stroke: s.stroke};
  });
  expect(drawn).toEqual({fill: 'rgb(219, 234, 254)', stroke: 'rgb(29, 78, 216)'});
  const green = await page.locator('metaspec-graph g[data-id="zz_bravo"] > rect.sa-scene__body').evaluate((e) => getComputedStyle(e).fill);
  expect(green).toBe('rgb(220, 252, 231)');
  expect(await page.evaluate(() => document.querySelector('metaspec-graph')!.querySelector('svg'))).toBeNull();
});

// The plain HTML page of web/ui/README.md, as its text stands, served on an origin of its own: the
// script it names is the built file, and the JSON it fetches are stubs. No network.
test('the plain HTML page of web/ui/README.md, from its own text, draws the scene with no bundler', async ({page}) => {
  const readme = fs.readFileSync(path.resolve(__dirname, '../../ui/README.md'), 'utf8');
  const html = /```html\n([\s\S]*?)```/.exec(readme)?.[1];
  expect(html, 'an html block in web/ui/README.md').toBeDefined();
  expect(html!, 'the page imports no bare package name').not.toMatch(/import\s+['"]@/);
  const src = /<script type="module" src="([^"]+)"><\/script>/.exec(html!)?.[1];
  expect(src, 'a <script type="module" src> of the built file').toMatch(/\/dist\/element\.js$/);
  expect(readme, 'the README says what a bare import needs').toMatch(/import map/);
  const origin = 'http://metaspec-readme.test';
  const fetched = [...html!.matchAll(/fetch\('([^']+)'\)/g)].map((m) => m[1]);
  expect(fetched.length).toBe(2);
  await page.route(`${origin}/**`, (route) => {
    const url = new URL(route.request().url());
    if (url.pathname === '/') return route.fulfill({contentType: 'text/html', body: `<!doctype html><html><body>${html}</body></html>`});
    if (url.pathname === new URL(src!, `${origin}/`).pathname) return route.fulfill({contentType: 'text/javascript', path: element});
    if (url.pathname === fetched[0]) return route.fulfill({contentType: 'application/json', body: JSON.stringify({data: {'scene-1': scene}})});
    if (url.pathname === fetched[1]) return route.fulfill({contentType: 'application/json', body: JSON.stringify({presentation: {blocks: {}, groups: [], icons: {}, vocabulary: {}}})});
    return route.fulfill({status: 404, body: ''});
  });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`${origin}/`);
  await expect(page.locator('metaspec-graph g[data-id="zz_alpha"] > rect.sa-scene__body')).toHaveCount(1);
  expect(errors).toEqual([]);
});

// D477: every inherited text property a styled ancestor sets leaves the drawing's text as it is on
// a plain page, and each label stays inside its box.
const inherited: Record<string, string> = {
  direction: 'rtl',
  'writing-mode': 'vertical-rl',
  'letter-spacing': '6px',
  'word-spacing': '20px',
  'text-transform': 'uppercase',
  'font-style': 'italic',
  'font-variant': 'small-caps',
  'font-weight': '900',
  'font-stretch': 'condensed',
  'font-kerning': 'none',
  'font-feature-settings': '"smcp"',
  'font-variation-settings': '"wght" 900',
  'font-size-adjust': '0.2',
  'line-height': '3',
  'text-align': 'right',
  'text-indent': '40px',
  'text-shadow': 'rgb(255, 0, 0) 2px 2px 0px',
  'white-space': 'pre',
  'word-break': 'break-all',
  '-webkit-text-stroke-width': '2px',
};

async function textStyle(page: import('@playwright/test').Page, card: string): Promise<{style: Record<string, Record<string, string>>; boxes: {id: string; inside: boolean}[]}> {
  await page.setContent(`<!doctype html><html><head><style>.card { ${card} }</style></head><body><div class="card"><metaspec-graph></metaspec-graph></div></body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    (document.querySelector('metaspec-graph') as HTMLElement & {scene: unknown}).scene = s;
  }, {...scene, boxes: scene.boxes.map((b) => ({...b, lines: ['zz line one']}))});
  await expect(page.locator('metaspec-graph g[data-id="zz_alpha"] text.sa-scene__label')).toHaveCount(1);
  return page.evaluate((props) => {
    const root = document.querySelector('metaspec-graph')!.shadowRoot!;
    const style: Record<string, Record<string, string>> = {};
    for (const sel of ['text.sa-scene__label', 'text.sa-scene__line', 'svg.sa-scene']) {
      const s = getComputedStyle(root.querySelector(sel)!);
      style[sel] = Object.fromEntries(props.map((p) => [p, s.getPropertyValue(p)]));
    }
    const boxes = [...root.querySelectorAll('g.sa-scene__box')].map((g) => {
      const t = (g.querySelector('text.sa-scene__label') as SVGGraphicsElement).getBBox();
      const r = (g.querySelector('rect.sa-scene__body') as SVGGraphicsElement).getBBox();
      return {id: g.getAttribute('data-id')!, inside: t.x >= r.x && t.x + t.width <= r.x + r.width};
    });
    return {style, boxes};
  }, Object.keys(inherited));
}

test('a styled ancestor that sets every inherited text property changes no text style of the drawing', async ({page}) => {
  const plain = await textStyle(page, '');
  const styled = await textStyle(page, Object.entries(inherited).map(([k, v]) => `${k}: ${v};`).join(' '));
  expect(styled.style).toEqual(plain.style);
  for (const b of styled.boxes) expect(b, JSON.stringify(b)).toMatchObject({inside: true});
});
