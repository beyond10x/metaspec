import AxeBuilder from '@axe-core/playwright';
import {expect, test, type Page} from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import * as ui from '../../ui/dist/index.js';

// story:graph-theme-tokens (D500 to D509): the host sets light or dark on <metaspec-graph> with the
// attribute `theme`, and overrides the page and live variables on the element. The browser's own
// cascade decides each row here: colours, layout, the override, the limits, axe. The element is
// web/ui/dist/element.js, built by `task ux`; scenes are stubs of invented words. No network.

const element = path.resolve(__dirname, '../../ui/dist/element.js');
const paletteCss = fs.readFileSync(path.resolve(__dirname, '../../../fixtures/expected/site/palette.css'), 'utf8');

type Box = Record<string, unknown>;
const box = (id: string, colour: string, x: number, more: Box = {}): Box => ({
  id,
  label: id,
  lines: [],
  colour,
  group: 'zz',
  container: false,
  on_border: false,
  ghost: false,
  findings: [],
  title: id,
  x,
  y: 40,
  w: 120,
  h: 48,
  ...more,
});

/** Three boxes, the second with a finding mark, one edge with a label pill. */
const scene = {
  format: 'metaspec-scene/1',
  document: 'zz/doc.yaml',
  view: {id: 'zz_v', title: 'zz V', layout: 'layers', implicit: false},
  width: 520,
  height: 140,
  rows: [],
  boxes: [box('zz_alpha', 'blue', 10), box('zz_bravo', 'green', 200, {findings: [1]}), box('zz_charlie', 'amber', 390)],
  edges: [
    {
      id: 'zz_alpha->zz_bravo:zz_op',
      from: 'zz_alpha',
      to: 'zz_bravo',
      label: 'zz_op',
      points: [
        [130, 64],
        [200, 64],
      ],
      label_at: {x: 140, y: 56, w: 44, h: 18},
      findings: [],
      title: 'zz_alpha to zz_bravo',
    },
  ],
  marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_bravo', x: 298, y: 32, w: 22}],
  legend: [{label: 'zz Kilo', colour: 'blue', blocks: ['zz_kilo']}],
};

/** The page variables and fills of the committed palette, per theme, as the browser writes them. */
function rgb(hex: string): string {
  const n = (i: number) => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
  return `rgb(${n(0)}, ${n(1)}, ${n(2)})`;
}
function themeSet(dark: boolean): {page: Record<string, string>; fill: Record<string, string>} {
  const body = dark ? /html\[data-theme='dark'\]\{([^}]*)\}/.exec(paletteCss)![1] : /:root\{([^}]*)\}/.exec(paletteCss)![1];
  const page = Object.fromEntries([...body.matchAll(/--sa-([a-z-]+):(#[0-9a-f]{6})/g)].map((m) => [m[1], rgb(m[2])]));
  const fill = Object.fromEntries(
    [...paletteCss.matchAll(/^(html\[data-theme='dark'\] )?\.sa-c-([a-z]+)\{--sa-fill:(#[0-9a-f]{6})/gm)].filter((m) => Boolean(m[1]) === dark).map((m) => [m[2], rgb(m[3])]),
  );
  return {page, fill};
}

/** A page with the given head styles and body, the element script loaded and every element given the stub scene. */
async function open(page: Page, body: string, head = '', html = '<html lang="en">'): Promise<void> {
  await page.setContent(`<!doctype html>${html}<head><title>zz</title><style>${head}</style></head><body>${body}</body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    for (const el of document.querySelectorAll('metaspec-graph')) (el as HTMLElement & {scene: unknown}).scene = s;
  }, scene);
  await expect(page.locator('metaspec-graph g[data-id="zz_alpha"] > rect.sa-scene__body').first()).toHaveCount(1);
}

const bodyOf = (page: Page, id: string, nth = 0) => page.locator(`metaspec-graph >> nth=${nth}`).locator(`g[data-id="${id}"] > rect.sa-scene__body`);
const paint = (page: Page, id: string, nth = 0) =>
  bodyOf(page, id, nth).evaluate((e) => {
    const s = getComputedStyle(e);
    return {fill: s.fill, stroke: s.stroke};
  });
const hostVar = (page: Page, name: string, nth = 0) => page.locator(`metaspec-graph >> nth=${nth}`).evaluate((e, n) => getComputedStyle(e).getPropertyValue(n).trim(), name);
const setTheme = (page: Page, theme: string | null) =>
  page.evaluate((t) => {
    const el = document.querySelector('metaspec-graph')!;
    if (t === null) el.removeAttribute('theme');
    else el.setAttribute('theme', t);
  }, theme);

const LIGHT_BLUE = {fill: 'rgb(219, 234, 254)', stroke: 'rgb(29, 78, 216)'};
const DARK_BLUE = {fill: 'rgb(23, 37, 84)', stroke: 'rgb(96, 165, 250)'};

test('theme:dark-colours: theme="dark" draws the blue box in the dark set, no theme and theme="light" in the light set', async ({page}) => {
  await open(page, '<metaspec-graph theme="dark"></metaspec-graph>');
  expect(await paint(page, 'zz_alpha')).toEqual(DARK_BLUE);
  expect(await page.locator('metaspec-graph').evaluate((e) => getComputedStyle(e).colorScheme)).toBe('dark');
  await setTheme(page, 'light');
  expect(await paint(page, 'zz_alpha')).toEqual(LIGHT_BLUE);
  await setTheme(page, null);
  expect(await paint(page, 'zz_alpha')).toEqual(LIGHT_BLUE);
  await page.evaluate(() => {
    (document.querySelector('metaspec-graph') as HTMLElement & {theme: string}).theme = 'dark';
  });
  expect(await paint(page, 'zz_alpha')).toEqual(DARK_BLUE);
});

test('theme:no-layout-change: every body rect, the svg and the host keep their boxes in light, dark and with a page variable overridden', async ({page}) => {
  await open(page, '<metaspec-graph theme="light"></metaspec-graph>');
  const measure = () =>
    page.locator('metaspec-graph').evaluate((host) => {
      const root = host.shadowRoot!;
      const r = (e: Element) => {
        const b = e.getBoundingClientRect();
        return [b.x, b.y, b.width, b.height];
      };
      const svg = root.querySelector('svg.sa-scene')!;
      return {
        bodies: [...root.querySelectorAll('g[data-id] > rect.sa-scene__body')].map((e) => [e.parentElement!.getAttribute('data-id'), ...r(e)]),
        svg: [svg.getAttribute('width'), svg.getAttribute('height'), ...r(svg)],
        host: r(host),
      };
    });
  const light = await measure();
  expect(light.bodies.length).toBe(3);
  await setTheme(page, 'dark');
  expect(await paint(page, 'zz_alpha')).toEqual(DARK_BLUE);
  expect(await measure(), 'dark').toEqual(light);
  await page.evaluate(() => document.querySelector<HTMLElement>('metaspec-graph')!.style.setProperty('--sa-bg', 'rgb(1, 2, 3)'));
  expect(await hostVar(page, '--sa-bg')).toBe('rgb(1, 2, 3)');
  expect(await measure(), 'dark, --sa-bg overridden').toEqual(light);
  await page.evaluate(() => document.querySelector<HTMLElement>('metaspec-graph')!.style.removeProperty('--sa-bg'));
  await setTheme(page, 'light');
  expect(await paint(page, 'zz_alpha')).toEqual(LIGHT_BLUE);
  expect(await measure(), 'back to light').toEqual(light);
});

test('theme:override: metaspec-graph{--sa-bg} on the page beats the element own sets, and --sa-card follows it, in both themes', async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph>', 'metaspec-graph{--sa-bg:rgb(1, 2, 3)}');
  for (const theme of ['light', 'dark']) {
    await setTheme(page, theme);
    expect(await hostVar(page, '--sa-bg'), theme).toBe('rgb(1, 2, 3)');
    expect(await hostVar(page, '--sa-card'), theme).toContain('rgb(1, 2, 3)');
    const pill = await page.locator('metaspec-graph .sa-scene__pill').first().evaluate((e) => getComputedStyle(e).fill);
    expect(pill, theme).toBe('rgb(1, 2, 3)');
  }
  // Without the override each theme has its own.
  await page.evaluate(() => document.head.querySelector('style')!.remove());
  expect(await hostVar(page, '--sa-bg'), 'dark').toBe('#0f1115');
  await setTheme(page, 'light');
  expect(await hostVar(page, '--sa-bg'), 'light').toBe('#ffffff');
});

test('theme:ancestor-is-not-read: --sa-bg set on body does not reach the element', async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph>', 'body{--sa-bg:rgb(4, 5, 6);--sa-fg:rgb(4, 5, 6)}');
  expect(await hostVar(page, '--sa-bg')).toBe('#ffffff');
  const pill = await page.locator('metaspec-graph .sa-scene__pill').first().evaluate((e) => getComputedStyle(e).fill);
  expect(pill).toBe('rgb(255, 255, 255)');
});

test("theme:page-theme-ignored: html[data-theme='dark'] with the dark palette on the page leaves an element on light light", async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph><metaspec-graph theme="light"></metaspec-graph>', paletteCss, '<html lang="en" data-theme="dark">');
  for (const nth of [0, 1]) {
    expect(await paint(page, 'zz_alpha', nth), `element ${nth}`).toEqual(LIGHT_BLUE);
    expect(await hostVar(page, '--sa-bg', nth), `element ${nth}`).toBe('#ffffff');
  }
});

test('theme:two-elements: a dark and a light element on one page keep their own colours', async ({page}) => {
  await open(page, '<metaspec-graph theme="dark"></metaspec-graph><metaspec-graph theme="light"></metaspec-graph>');
  expect(await paint(page, 'zz_alpha', 0)).toEqual(DARK_BLUE);
  expect(await paint(page, 'zz_alpha', 1)).toEqual(LIGHT_BLUE);
  expect(await paint(page, 'zz_bravo', 0)).toEqual(expect.objectContaining({fill: themeSet(true).fill.green}));
  expect(await paint(page, 'zz_bravo', 1)).toEqual(expect.objectContaining({fill: themeSet(false).fill.green}));
});

// The drawing GraphView makes with all four states (a live status, a selected part, a finding, an
// inactive part), rendered here by the built package and put in the element's shadow root, where
// its sheet and `theme` style it. The element takes no live store of its own, so the four states
// are drawn by GraphView here.
const legend: ui.LiveLegend = {status: {kind: 'zz_state', values: [{value: 'zz_up', tone: 'ok', word: 'zz running'}]}};
function fourStates(): string {
  const store = ui.createLiveStore({legend, scenes: scene as never});
  store.apply({part_id: 'zz_bravo', kind: 'zz_state', value: 'zz_up', at: 1});
  return renderToStaticMarkup(
    createElement(ui.GraphView, {
      data: scene as never,
      live: store,
      interaction: 'select',
      selected: [{kind: 'part', id: 'zz_bravo'}],
      inactive: ['zz_charlie'],
    } as never),
  );
}

async function openFour(page: Page, theme: string, head = ''): Promise<void> {
  await page.setContent(`<!doctype html><html lang="en"><head><title>zz</title><style>${head}</style></head><body><main><metaspec-graph theme="${theme}"></metaspec-graph></main></body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((markup) => {
    const root = document.querySelector('metaspec-graph')!.shadowRoot!;
    root.querySelector('div')!.innerHTML = markup;
  }, fourStates());
}

test('theme:live-selected-dimmed: the live dot, the selected stroke, the finding mark and the dimmed part take the colours of the current theme', async ({page}) => {
  for (const [theme, dark] of [
    ['light', false],
    ['dark', true],
  ] as const) {
    const set = themeSet(dark);
    await openFour(page, theme);
    const got = await page.locator('metaspec-graph').evaluate((host) => {
      const root = host.shadowRoot!;
      const style = (sel: string) => getComputedStyle(root.querySelector(sel)!);
      return {
        dot: style('g.sa-scene__live.sa-live--ok .sa-scene__live-dot').fill,
        selected: style('g.sa-scene__box--selected[data-id="zz_bravo"] > rect.sa-scene__body').stroke,
        finding: style('.sa-scene__mark rect').fill,
        inactiveFill: style('g.sa-scene__box--inactive[data-id="zz_charlie"] > rect.sa-scene__body').fill,
        inactiveOpacity: style('g.sa-scene__box--inactive[data-id="zz_charlie"]').opacity,
      };
    });
    expect(got, theme).toEqual({dot: set.page['live-ok'], selected: set.page.link, finding: set.page.finding, inactiveFill: set.fill.amber, inactiveOpacity: '0.7'});
  }
  expect(themeSet(true).page['live-ok']).not.toBe(themeSet(false).page['live-ok']);
});

/** The colour the screen shows at a point of the page, read from a screenshot of one pixel. */
async function pixel(page: Page, x: number, y: number): Promise<string> {
  const png = (await page.screenshot({clip: {x, y, width: 1, height: 1}})).toString('base64');
  return page.evaluate(async (b64) => {
    const img = new Image();
    img.src = `data:image/png;base64,${b64}`;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = c.height = 1;
    const g = c.getContext('2d')!;
    g.drawImage(img, 0, 0);
    const [r, gr, b] = g.getImageData(0, 0, 1, 1).data;
    return `rgb(${r}, ${gr}, ${b})`;
  }, png);
}

test('theme:backdrop: with theme set the drawing lies on the theme page colour, on a page of the other colour; without theme it lies on the page', async ({page}) => {
  for (const [theme, under, want] of [
    ['light', 'rgb(0, 0, 0)', 'rgb(255, 255, 255)'],
    ['dark', 'rgb(255, 255, 255)', 'rgb(15, 17, 21)'],
    [null, 'rgb(0, 0, 0)', 'rgb(0, 0, 0)'],
  ] as const) {
    await open(page, theme ? `<metaspec-graph theme="${theme}"></metaspec-graph>` : '<metaspec-graph></metaspec-graph>', `body{margin:0;background:${under}}`);
    // A point of the drawing where nothing is drawn: left of the first box, below the boxes.
    const at = await page.locator('metaspec-graph').evaluate((host) => {
      const r = host.shadowRoot!.querySelector('svg.sa-scene')!.getBoundingClientRect();
      return {x: Math.round(r.x + 4), y: Math.round(r.bottom - 6)};
    });
    expect(await pixel(page, at.x, at.y), String(theme)).toBe(want);
  }
});

test('theme:axe: axe (wcag2aa) finds no colour contrast violation with all four states, light and dark, on a page of the other colour', async ({page}) => {
  for (const [theme, under] of [
    ['light', 'rgb(0, 0, 0)'],
    ['dark', 'rgb(255, 255, 255)'],
  ] as const) {
    await openFour(page, theme, `body{background:${under}}`);
    await expect(page.locator('metaspec-graph .sa-scene__live-dot')).toHaveCount(1);
    const result = await new AxeBuilder({page}).withTags(['wcag2aa']).options({resultTypes: ['violations']}).setLegacyMode().analyze();
    const contrast = result.violations.filter((v) => v.id === 'color-contrast').flatMap((v) => v.nodes.map((n) => `${n.target.join(' ')}: ${n.failureSummary}`));
    expect(contrast, theme).toEqual([]);
  }
});
