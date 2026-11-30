import {expect, test, type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
import path from 'node:path';
import {viewKey} from '../../ui/src/anchor';

// story:graph-viewport, adversarial pass 1, in a browser: a touch tap on a part at the frame's
// edge, a link opened by Enter after a touch pan, the zoom buttons for a keyboard user at the end of
// the scale, and a plain wheel over a drawing. The element (web/ui/dist/element.js, built by
// `task ux`) on a stub scene of invented words, and the widest drawing of the committed docs site
// found by scanning fixtures/expected/site. No network.

const site = path.resolve(__dirname, '../../../fixtures/expected/site');
const element = path.resolve(__dirname, '../../ui/dist/element.js');

function widest(): {route: string; view: string} {
  const index = JSON.parse(readFileSync(path.join(site, 'index.json'), 'utf8')) as {packs: {pack: string}[]};
  let best = {route: '', view: '', width: 0};
  for (const {pack} of index.packs) {
    const pages = (JSON.parse(readFileSync(path.join(site, pack, 'site.json'), 'utf8')) as {pages: {id: string; slug: string}[]}).pages;
    for (const entry of pages) {
      const data = (JSON.parse(readFileSync(path.join(site, pack, 'pages', `${entry.id}.json`), 'utf8')) as {data: Record<string, unknown>}).data;
      for (const [key, value] of Object.entries(data)) {
        if (!key.startsWith('scene-')) continue;
        const v = value as {view: {id: string}; width: number; views?: {view: {id: string}; width: number}[]; matrix?: unknown};
        const scene = v.views ? v.views[0] : v;
        if (v.matrix || typeof scene.width !== 'number') continue;
        if (scene.width > best.width) best = {route: entry.slug.replace(/^\//, ''), view: scene.view.id, width: scene.width};
      }
    }
  }
  return best;
}

/** One row of 6 parts of invented words, 1100 px wide, each linked to the next. */
function row() {
  const boxes = [];
  const edges = [];
  for (let c = 0; c < 6; c += 1) {
    const id = `zz_p${c}`;
    boxes.push({id, label: id, lines: ['zz line'], colour: 'blue', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x: 20 + c * 180, y: 40, w: 140, h: 48});
    if (c > 0) {
      const x = c * 180 - 20;
      edges.push({id: `zz_p${c - 1}->${id}`, from: `zz_p${c - 1}`, to: id, label: 'zz', points: [[x, 64], [x + 40, 64]], label_at: {x: x + 2, y: 55, w: 36, h: 18}, findings: [], title: `zz_p${c - 1}->${id}`});
    }
  }
  return {format: 'metaspec-scene/1', document: 'zz/doc.yaml', view: {id: 'zz_v', title: 'zz View', layout: 'layers', implicit: false}, width: 1100, height: 140, rows: [], boxes, edges, marks: [], legend: []};
}

/** <metaspec-graph> on the row in a host 700 px wide. */
async function openEmbed(page: Page) {
  await page.setViewportSize({width: 1280, height: 800});
  await page.setContent('<!doctype html><html lang="en"><head><title>zz embed</title></head><body><main><metaspec-graph style="display:block;width:700px"></metaspec-graph></main></body></html>');
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    (document.querySelector('metaspec-graph') as HTMLElement & {scene: unknown}).scene = s;
  }, row());
  const frame = page.locator('metaspec-graph .sa-graph__frame--view');
  await expect(frame).toHaveCount(1);
  return {frame, world: frame.locator('g.sa-scene__world')};
}

test.describe('touch', () => {
  test.use({hasTouch: true});

  test('adv-ux:tap-focus: a tap on a part cut by the frame selects it and does not pan it into view (D523)', async ({page}) => {
    const {frame, world} = await openEmbed(page);
    const before = await world.getAttribute('transform');
    // zz_p3 spans 560 to 700 in the scene: 611 to 764 px at the floor, cut by the 700 px frame.
    const fr = (await frame.boundingBox())!;
    await page.touchscreen.tap(fr.x + 660, fr.y + 80);
    const focused = await page.evaluate(() => document.querySelector('metaspec-graph')!.shadowRoot!.activeElement?.getAttribute('data-id'));
    expect(focused).toBe('zz_p3');
    await page.waitForTimeout(100);
    expect(await world.getAttribute('transform'), 'the tap panned the view').toBe(before);
  });

  test('adv-ux:pan-then-enter: after a one-finger pan, Enter on a focused part link of the docs site opens its page', async ({page}) => {
    const wide = widest();
    await page.setViewportSize({width: 1440, height: 900});
    await page.goto(wide.route, {waitUntil: 'load'});
    const frame = page.locator(`figure[id="view-${viewKey(wide.view)}"] .sa-graph__frame--view`);
    await expect(frame).toHaveCount(1);
    await frame.scrollIntoViewIfNeeded();
    const world = frame.locator('g.sa-scene__world');
    const before = await world.getAttribute('transform');
    const fr = (await frame.boundingBox())!;
    const cdp = await page.context().newCDPSession(page);
    const at = (x: number) => [{x: fr.x + x, y: fr.y + fr.height / 2, id: 1}];
    await cdp.send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: at(400)});
    for (const x of [380, 350, 320, 300]) await cdp.send('Input.dispatchTouchEvent', {type: 'touchMove', touchPoints: at(x)});
    await cdp.send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
    await expect.poll(() => world.getAttribute('transform')).not.toBe(before);
    const link = frame.locator('svg a[href]').first();
    const href = (await link.getAttribute('href'))!;
    await link.focus();
    await page.keyboard.press('Enter');
    await expect.poll(() => new URL(page.url()).pathname + new URL(page.url()).hash, {timeout: 3000}).toContain(href);
  });
});

test('adv-ux:zoom-in-keyboard: Enter on Zoom in up to the largest scale leaves the keyboard focus in the toolbar', async ({page}) => {
  await openEmbed(page);
  const zin = page.locator('metaspec-graph').getByRole('button', {name: 'Zoom in'});
  await zin.focus();
  for (let i = 0; i < 12; i += 1) await page.keyboard.press('Enter');
  await expect(zin).toBeDisabled();
  const where = await page.evaluate(() => {
    const a = document.querySelector('metaspec-graph')!.shadowRoot!.activeElement;
    return a ? `${a.tagName.toLowerCase()} ${a.getAttribute('aria-label') ?? ''}`.trim() : `none (document: ${document.activeElement?.tagName.toLowerCase()})`;
  });
  expect(where, 'where the keyboard focus went').toMatch(/^button /);
  // The next Tab goes on from the toolbar, not from the top of the page.
  await page.keyboard.press('Tab');
  const next = await page.evaluate(() => document.querySelector('metaspec-graph')!.shadowRoot!.activeElement?.getAttribute('aria-label'));
  expect(next).toBe('Zoom out');
});

test('adv-ux:plain-wheel: a plain wheel over a docs drawing scrolls the page and zooms nothing', async ({page}) => {
  const wide = widest();
  await page.setViewportSize({width: 1440, height: 900});
  await page.goto(wide.route, {waitUntil: 'load'});
  const frame = page.locator(`figure[id="view-${viewKey(wide.view)}"] .sa-graph__frame--view`);
  await expect(frame).toHaveCount(1);
  const world = frame.locator('g.sa-scene__world');
  const before = await world.getAttribute('transform');
  const fr = (await frame.boundingBox())!;
  await page.evaluate((top) => window.scrollTo(0, Math.max(0, top - 100)), fr.y + (await page.evaluate(() => window.scrollY)));
  const box = (await frame.boundingBox())!;
  const y0 = await page.evaluate(() => window.scrollY);
  await page.mouse.move(box.x + 200, box.y + Math.min(60, box.height / 2));
  await page.mouse.wheel(0, 200);
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(y0);
  expect(await world.getAttribute('transform')).toBe(before);
});
