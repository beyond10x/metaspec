import {expect, test} from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

// Adversarial cases of <metaspec-graph> (web/ui/dist/element.js) in a page that is not the docs
// site: the README says the page's styles do not reach the drawing. Inherited properties pass
// the shadow boundary through the host; these pages set them on an ancestor of the element, as
// a right-to-left page or a styled container does. On a hand-written scene of invented words.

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

async function draw(page: import('@playwright/test').Page, html: string): Promise<void> {
  await page.setContent(html);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    (document.querySelector('metaspec-graph') as HTMLElement & {scene: unknown}).scene = s;
  }, scene);
  await expect(page.locator('metaspec-graph g[data-id="zz_alpha"] text.sa-scene__label')).toHaveCount(1);
}

/** Each box label's horizontal extent against its box body, in the scene's units. */
async function labelsInBoxes(page: import('@playwright/test').Page): Promise<{id: string; inside: boolean; label: [number, number]; body: [number, number]}[]> {
  return page.evaluate(() => {
    const root = document.querySelector('metaspec-graph')!.shadowRoot!;
    return [...root.querySelectorAll('g.sa-scene__box')].map((g) => {
      const t = (g.querySelector('text.sa-scene__label') as SVGGraphicsElement).getBBox();
      const r = (g.querySelector('rect.sa-scene__body') as SVGGraphicsElement).getBBox();
      return {id: g.getAttribute('data-id')!, inside: t.x >= r.x && t.x + t.width <= r.x + r.width, label: [t.x, t.x + t.width], body: [r.x, r.x + r.width]};
    });
  });
}

test('a right-to-left page: each box label stays inside its box', async ({page}) => {
  await draw(page, '<!doctype html><html dir="rtl" lang="ar"><body><metaspec-graph></metaspec-graph></body></html>');
  const got = await labelsInBoxes(page);
  expect(got.length).toBe(2);
  for (const b of got) expect(b, JSON.stringify(b)).toMatchObject({inside: true});
});

test('the plain HTML page of web/ui/README.md, with no bundler, defines the element', async ({page}) => {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  // The page as the README's text stands (its first html block), not a copy of an older text.
  const readme = fs.readFileSync(path.resolve(__dirname, '../../ui/README.md'), 'utf8');
  const html = /```html\n([\s\S]*?)```/.exec(readme)![1];
  const origin = 'http://metaspec-readme-adversary.test';
  await page.route(`${origin}/**`, (route) => {
    const url = new URL(route.request().url());
    if (url.pathname === '/') return route.fulfill({contentType: 'text/html', body: `<!doctype html><html><body>${html}</body></html>`});
    if (url.pathname.endsWith('/dist/element.js')) return route.fulfill({contentType: 'text/javascript', path: element});
    if (url.pathname.endsWith('.json')) return route.fulfill({contentType: 'application/json', body: JSON.stringify({data: {'scene-1': scene}, presentation: {blocks: {}, groups: [], icons: {}, vocabulary: {}}})});
    return route.fulfill({status: 404, body: ''});
  });
  await page.goto(`${origin}/`);
  await page.waitForTimeout(500);
  expect(errors).toEqual([]);
  expect(await page.evaluate(() => customElements.get('metaspec-graph') !== undefined)).toBe(true);
});

test('a styled container and a hostile * rule: the label keeps the text style of the drawing', async ({page}) => {
  await draw(
    page,
    '<!doctype html><html><head><style>* { fill: rgb(255, 0, 0) !important; stroke: rgb(255, 0, 0) !important; } .card { letter-spacing: 6px; text-transform: uppercase; font-style: italic; word-spacing: 20px; }</style></head><body><div class="card"><metaspec-graph></metaspec-graph></div></body></html>',
  );
  const style = await page.locator('metaspec-graph g[data-id="zz_alpha"] text.sa-scene__label').evaluate((e) => {
    const s = getComputedStyle(e);
    return {letterSpacing: s.letterSpacing, textTransform: s.textTransform, fontStyle: s.fontStyle};
  });
  expect(style).toEqual({letterSpacing: 'normal', textTransform: 'none', fontStyle: 'normal'});
  const fill = await page.locator('metaspec-graph g[data-id="zz_alpha"] > rect.sa-scene__body').evaluate((e) => getComputedStyle(e).fill);
  expect(fill).toBe('rgb(219, 234, 254)');
  for (const b of await labelsInBoxes(page)) expect(b, JSON.stringify(b)).toMatchObject({inside: true});
});
