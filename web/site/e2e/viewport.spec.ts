import AxeBuilder from '@axe-core/playwright';
import {expect, test, type Locator, type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
import path from 'node:path';
import {viewKey} from '../../ui/src/anchor';

// story:graph-viewport in a browser: the widest drawing of the committed docs site of the fixture
// packs (found by scanning fixtures/expected/site, so no pack is named here) opens fitted, never
// below the floor of 12 px for 11 px text; ctrl and the wheel zoom about the pointer, a drag pans,
// the keys move between parts and pan them into view; and <metaspec-graph> (web/ui/dist/element.js,
// built by `task ux`) draws a stub scene of 45 parts of invented words the same way, with a pinch
// and with follow. No network.

const site = path.resolve(__dirname, '../../../fixtures/expected/site');
const element = path.resolve(__dirname, '../../ui/dist/element.js');
const FLOOR = 12 / 11;

interface SceneLike {
  view: {id: string};
  width: number;
  height: number;
}

/** The widest drawn scene of the site: a view of its own or the first view of a switch, with its page's route. */
function widest(): {route: string; view: string; width: number} {
  const index = JSON.parse(readFileSync(path.join(site, 'index.json'), 'utf8')) as {packs: {pack: string}[]};
  let best = {route: '', view: '', width: 0};
  for (const {pack} of index.packs) {
    const pages = (JSON.parse(readFileSync(path.join(site, pack, 'site.json'), 'utf8')) as {pages: {id: string; slug: string}[]}).pages;
    for (const entry of pages) {
      const data = (JSON.parse(readFileSync(path.join(site, pack, 'pages', `${entry.id}.json`), 'utf8')) as {data: Record<string, unknown>}).data;
      for (const [key, value] of Object.entries(data)) {
        if (!key.startsWith('scene-')) continue;
        const v = value as SceneLike & {views?: SceneLike[]; matrix?: unknown};
        const scene = v.views ? v.views[0] : v;
        if (v.matrix || typeof scene.width !== 'number') continue;
        if (scene.width > best.width) best = {route: entry.slug.replace(/^\//, ''), view: scene.view.id, width: scene.width};
      }
    }
  }
  return best;
}

const wide = widest();

interface View {
  s: number;
  x: number;
  y: number;
}

async function viewOf(world: Locator): Promise<View> {
  const t = (await world.getAttribute('transform')) ?? '';
  const m = /^translate\((-?[\d.]+) (-?[\d.]+)\) scale\(([\d.]+)\)$/.exec(t);
  expect(m, `transform ${t}`).not.toBeNull();
  return {x: Number(m![1]), y: Number(m![2]), s: Number(m![3])};
}

/** The least on-screen size of the text of `svg` that is 11 px or more in CSS (finding marks and live text are 10 px). */
async function smallestLabel(svg: Locator): Promise<number> {
  return svg.evaluate((root) => {
    let least = Infinity;
    for (const t of root.querySelectorAll('text')) {
      const size = parseFloat(getComputedStyle(t).fontSize);
      if (!(size >= 11)) continue;
      const m = (t as SVGTextElement).getScreenCTM()!;
      least = Math.min(least, size * Math.hypot(m.a, m.b));
    }
    return least;
  });
}

async function openWide(page: Page) {
  await page.setViewportSize({width: 1440, height: 900});
  await page.goto(wide.route, {waitUntil: 'load'});
  const figure = page.locator(`figure[id="view-${viewKey(wide.view)}"]`);
  const frame = figure.locator('.sa-graph__frame--view');
  await expect(frame).toHaveCount(1);
  await frame.scrollIntoViewIfNeeded();
  return {figure, frame, world: frame.locator('g.sa-scene__world'), svg: frame.locator('svg.sa-scene')};
}

/** A grid of 45 parts of invented words, 9 by 5, each linked to the next in its row: 1640 px wide. */
function stub45() {
  const boxes = [];
  const edges = [];
  for (let r = 0; r < 5; r += 1) {
    for (let c = 0; c < 9; c += 1) {
      const id = `zz_p${r * 9 + c}`;
      boxes.push({id, label: id, lines: ['zz line'], colour: 'blue', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x: 20 + c * 180, y: 40 + r * 100, w: 140, h: 48});
      if (c > 0) {
        const from = `zz_p${r * 9 + c - 1}`;
        const x = c * 180 - 20;
        edges.push({id: `${from}->${id}`, from, to: id, label: 'zz', points: [[x, 64 + r * 100], [x + 40, 64 + r * 100]], label_at: {x: x + 2, y: 55 + r * 100, w: 36, h: 18}, findings: [], title: `${from}->${id}`});
      }
    }
  }
  return {format: 'metaspec-scene/1', document: 'zz/doc.yaml', view: {id: 'zz_v', title: 'zz View', layout: 'layers', implicit: false}, width: 1640, height: 540, rows: [], boxes, edges, marks: [], legend: []};
}

/** A page with <metaspec-graph> on the 45 parts in a host 900 px wide, between two buttons; it counts `metaspec-select`. */
async function openEmbed(page: Page) {
  await page.setViewportSize({width: 1440, height: 900});
  await page.setContent(
    '<!doctype html><html lang="en"><head><title>zz embed</title></head><body><main><button id="zz-before">before</button><metaspec-graph style="display:block;width:900px"></metaspec-graph><button id="zz-after">after</button></main></body></html>',
  );
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    const el = document.querySelector('metaspec-graph') as HTMLElement & {scene: unknown};
    (window as unknown as {picked: unknown[]}).picked = [];
    el.addEventListener('metaspec-select', (e) => (window as unknown as {picked: unknown[]}).picked.push((e as CustomEvent).detail));
    el.scene = s;
  }, stub45());
  const frame = page.locator('metaspec-graph .sa-graph__frame--view');
  await expect(frame).toHaveCount(1);
  return {frame, world: frame.locator('g.sa-scene__world'), svg: frame.locator('svg.sa-scene')};
}

const picked = (page: Page) => page.evaluate(() => (window as unknown as {picked: unknown[]}).picked.length);

test('ux:wide-fits: the widest docs drawing fits its frame with no scrollbar, and every label is 12 px or more', async ({page}) => {
  expect(wide.width).toBeGreaterThan(823);
  const {frame, world, svg} = await openWide(page);
  const v = await viewOf(world);
  expect(v.s).toBeCloseTo(FLOOR, 3);
  const box = await frame.evaluate((f) => ({sw: f.scrollWidth, cw: f.clientWidth, oh: f.offsetHeight, ch: f.clientHeight, overflow: getComputedStyle(f).overflowX, border: parseFloat(getComputedStyle(f).borderTopWidth) * 2}));
  expect(box.sw, 'the frame scrolls sideways').toBeLessThanOrEqual(box.cw);
  expect(box.oh - box.ch - box.border, 'a scrollbar under the frame').toBe(0);
  expect(['clip', 'hidden']).toContain(box.overflow);
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(sideways).toBeLessThanOrEqual(0);
  expect(await smallestLabel(svg)).toBeGreaterThanOrEqual(11.99);
  // Every drawing of the page with a viewport keeps its labels at 12 px or more too.
  for (const other of await page.locator('.sa-graph__frame--view svg.sa-scene').all()) expect(await smallestLabel(other)).toBeGreaterThanOrEqual(11.99);
});

test('ux:wheel-drag: ctrl and the wheel zoom about the pointer down to the floor; a drag pans by its length and clicks nothing', async ({page}) => {
  const {figure, frame, world} = await openWide(page);
  const r = (await frame.boundingBox())!;
  const at = {x: r.x + 300, y: r.y + 60};
  const scrolled = await page.evaluate(() => window.scrollY);
  const v0 = await viewOf(world);
  await page.mouse.move(at.x, at.y);
  await page.keyboard.down('Control');
  await page.mouse.wheel(0, -100);
  await expect.poll(async () => (await viewOf(world)).s).toBeGreaterThan(v0.s);
  const v1 = await viewOf(world);
  expect(v1.s).toBeCloseTo(v0.s * 1.25, 2);
  expect((300 - v1.x) / v1.s).toBeCloseTo((300 - v0.x) / v0.s, 0);
  expect((60 - v1.y) / v1.s).toBeCloseTo((60 - v0.y) / v0.s, 0);
  for (let i = 0; i < 8; i += 1) await page.mouse.wheel(0, 100);
  await page.keyboard.up('Control');
  await expect.poll(async () => (await viewOf(world)).s).toBeCloseTo(FLOOR, 3);
  expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);
  await figure.getByRole('button', {name: 'Fit'}).click();
  const start = await viewOf(world);
  expect([start.x, start.y]).toEqual([0, 0]);
  // A drag that starts on a part's link pans and opens nothing.
  const link = frame.locator('svg a[href]').first();
  const lb = (await link.boundingBox())!;
  const from = {x: lb.x + Math.min(lb.width, 40) / 2, y: lb.y + lb.height / 2};
  const url = page.url();
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  for (let i = 1; i <= 5; i += 1) await page.mouse.move(from.x + i * 20, from.y);
  await page.mouse.up();
  const moved = await viewOf(world);
  expect(moved.x - start.x).toBeCloseTo(100, 0);
  expect(moved.y).toBe(start.y);
  await page.waitForTimeout(200);
  expect(page.url()).toBe(url);
});

test('ux:keys-focus: Tab reaches a large drawing once; the arrows move along its parts and pan them into view, the frame never scrolls', async ({page}) => {
  const {frame} = await openEmbed(page);
  await page.locator('#zz-before').focus();
  const inSvg: boolean[] = [];
  for (let i = 0; i < 8; i += 1) {
    await page.keyboard.press('Tab');
    const where = await page.evaluate(() => {
      const host = document.querySelector('metaspec-graph')!;
      const a = host.shadowRoot!.activeElement;
      return {svg: Boolean(a?.closest('svg')), after: document.activeElement?.id === 'zz-after'};
    });
    inSvg.push(where.svg);
    if (where.after) break;
  }
  expect(inSvg.filter(Boolean).length, `Tab stops ${JSON.stringify(inSvg)}`).toBe(1);
  await page.keyboard.press('Shift+Tab');
  const active = () => page.evaluate(() => document.querySelector('metaspec-graph')!.shadowRoot!.activeElement?.getAttribute('data-id'));
  expect(await active()).toBe('zz_p0');
  const fr = (await frame.boundingBox())!;
  for (let i = 0; i < 24 && (await active()) !== 'zz_p8'; i += 1) {
    await page.keyboard.press('ArrowRight');
    const r = await page.evaluate(() => {
      const a = document.querySelector('metaspec-graph')!.shadowRoot!.activeElement as SVGGraphicsElement;
      const b = a.getBoundingClientRect();
      return {left: b.left, right: b.right, id: a.getAttribute('data-id')};
    });
    expect(r.left, `${r.id} left of the frame`).toBeGreaterThanOrEqual(fr.x - 0.5);
    expect(r.right, `${r.id} right of the frame`).toBeLessThanOrEqual(fr.x + fr.width + 0.5);
  }
  expect(await active()).toBe('zz_p8');
  expect(await frame.evaluate((f) => [f.scrollLeft, f.scrollTop])).toEqual([0, 0]);
  // On the docs site the arrows move along the widest drawing's parts too, and Enter opens a part's page.
  const docs = await openWide(page);
  const first = docs.frame.locator('svg a[href]').first();
  await first.focus();
  const dr = (await docs.frame.boundingBox())!;
  let last = '';
  for (let i = 0; i < 12; i += 1) {
    await page.keyboard.press('ArrowRight');
    const r = await page.evaluate(() => {
      const a = document.activeElement as Element;
      const b = a.getBoundingClientRect();
      return {left: b.left, right: b.right, href: a.getAttribute('href') ?? ''};
    });
    expect(r.right).toBeLessThanOrEqual(dr.x + dr.width + 0.5);
    expect(r.left).toBeGreaterThanOrEqual(dr.x - 0.5);
    last = r.href;
  }
  expect(await docs.frame.evaluate((f) => f.scrollLeft)).toBe(0);
  expect(last).not.toBe('');
  await page.keyboard.press('Enter');
  await expect.poll(() => new URL(page.url()).pathname + new URL(page.url()).hash).toContain(last);
});

test('ux:embed-45: <metaspec-graph> of 45 parts in 900 px opens with labels of 12 px or more, zooms, pans and follows', async ({page}) => {
  const {frame, world, svg} = await openEmbed(page);
  const open = await viewOf(world);
  expect(open.s).toBeCloseTo(FLOOR, 3);
  expect(await smallestLabel(svg)).toBeGreaterThanOrEqual(11.99);
  await page.locator('metaspec-graph').getByRole('button', {name: 'Zoom in'}).click();
  expect((await viewOf(world)).s).toBeCloseTo(open.s * 1.25, 2);
  await page.locator('metaspec-graph').getByRole('button', {name: 'Fit'}).click();
  const part = frame.locator('g.sa-scene__box[data-id="zz_p1"]');
  const pb = (await part.boundingBox())!;
  await page.mouse.move(pb.x + 20, pb.y + 20);
  await page.mouse.down();
  for (let i = 1; i <= 4; i += 1) await page.mouse.move(pb.x + 20 - i * 25, pb.y + 20 - i * 5);
  await page.mouse.up();
  const moved = await viewOf(world);
  expect(moved.x).toBeCloseTo(-100, 0);
  expect(moved.y).toBeCloseTo(-20, 0);
  expect(await picked(page), 'a click after a drag').toBe(0);
  await part.click();
  expect(await picked(page)).toBe(1);
  await page.evaluate(() => {
    const el = document.querySelector('metaspec-graph') as HTMLElement & {selected: unknown};
    el.setAttribute('follow', '');
    el.selected = {kind: 'part', id: 'zz_p10'};
  });
  const dim = frame.locator('.sa-scene__box--dim');
  await expect(dim).toHaveCount(42);
  for (const id of ['zz_p9', 'zz_p10', 'zz_p11']) await expect(frame.locator(`g.sa-scene__box[data-id="${id}"]`)).not.toHaveClass(/--dim/);
  expect(await dim.first().evaluate((g) => getComputedStyle(g).opacity)).toBe('0.35');
});

test('ux:pinch: two pointers moving apart scale the world by the ratio of their distances', async ({page}) => {
  const {frame, world} = await openEmbed(page);
  const r = (await frame.boundingBox())!;
  const cx = r.x + 400;
  const cy = r.y + 150;
  const v0 = await viewOf(world);
  const cdp = await page.context().newCDPSession(page);
  const touch = (type: string, d: number) =>
    cdp.send('Input.dispatchTouchEvent', {
      type,
      touchPoints:
        type === 'touchEnd'
          ? []
          : [
              {x: cx - d, y: cy, id: 1},
              {x: cx + d, y: cy, id: 2},
            ],
    });
  await touch('touchStart', 40);
  for (const d of [50, 60, 70, 80]) await touch('touchMove', d);
  await touch('touchEnd', 0);
  await expect.poll(async () => (await viewOf(world)).s).toBeGreaterThan(v0.s);
  const v1 = await viewOf(world);
  expect(v1.s / v0.s).toBeCloseTo(80 / 40, 1);
  // The point between the fingers keeps its scene point.
  expect((400 - v1.x) / v1.s).toBeCloseTo((400 - v0.x) / v0.s, 0);
  expect(await picked(page)).toBe(0);
});

test('ux:axe: the toolbar has no serious or critical violation, light and dark, on the docs site and in the element', async ({page}) => {
  const serious = (v: {impact?: string | null}) => v.impact === 'serious' || v.impact === 'critical';
  const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'];
  for (const theme of ['light', 'dark']) {
    await page.setViewportSize({width: 1440, height: 900});
    await page.goto(`${wide.route}?docusaurus-theme=${theme}`, {waitUntil: 'load'});
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    await expect(page.locator('.sa-graph__tools').first()).toBeVisible();
    // The toolbars, the frames and a Follow caption: what this story adds to the page.
    await page.locator('.sa-graph__tools').first().getByRole('button', {name: 'Follow'}).click();
    await expect(page.locator('.sa-graph__follow')).toHaveCount(1);
    const added = await new AxeBuilder({page}).include('.sa-graph__tools').include('.sa-graph__follow').withTags(tags).options({resultTypes: ['violations']}).setLegacyMode().analyze();
    expect(added.violations.filter(serious).map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`), theme).toEqual([]);
    // The whole page: nothing but the links around parts that the docs site already nests (story:scene-nested-interactive).
    const whole = await new AxeBuilder({page}).withTags(tags).options({resultTypes: ['violations']}).setLegacyMode().analyze();
    expect(whole.violations.filter(serious).map((v) => v.id).filter((id) => id !== 'nested-interactive'), theme).toEqual([]);
  }
  await openEmbed(page);
  const embed = await new AxeBuilder({page}).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).options({resultTypes: ['violations']}).setLegacyMode().analyze();
  expect(embed.violations.filter(serious).map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([]);
});
