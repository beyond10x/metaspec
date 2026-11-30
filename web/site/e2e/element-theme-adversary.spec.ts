import {expect, test, type Page} from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import * as ui from '../../ui/dist/index.js';

// Adversary cases for story:graph-theme-tokens (D500 to D509), in a real browser's cascade. The
// element is web/ui/dist/element.js, built by `task ux`; scenes are stubs of invented `zz_` words.
// No network.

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

function rgb(hex: string): string {
  const n = (i: number) => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
  return `rgb(${n(0)}, ${n(1)}, ${n(2)})`;
}

/** Every colour of one theme's set in the committed palette (page variables, fills, strokes), as the browser writes them. */
function colours(dark: boolean): Set<string> {
  const body = dark ? /html\[data-theme='dark'\]\{([^}]*)\}/.exec(paletteCss)![1] : /:root\{([^}]*)\}/.exec(paletteCss)![1];
  const out = new Set([...body.matchAll(/(#[0-9a-f]{6})/g)].map((m) => rgb(m[1])));
  for (const m of paletteCss.matchAll(/^(html\[data-theme='dark'\] )?\.sa-c-[a-z]+\{--sa-fill:(#[0-9a-f]{6});--sa-stroke:(#[0-9a-f]{6})/gm)) {
    if (Boolean(m[1]) === dark) {
      out.add(rgb(m[2]));
      out.add(rgb(m[3]));
    }
  }
  return out;
}
const only = (a: Set<string>, b: Set<string>) => new Set([...a].filter((c) => !b.has(c)));

async function open(page: Page, body: string, head = '', html = '<html lang="en">'): Promise<void> {
  await page.setContent(`<!doctype html>${html}<head><title>zz</title><style>${head}</style></head><body>${body}</body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((s) => {
    for (const el of document.querySelectorAll('metaspec-graph')) (el as HTMLElement & {scene: unknown}).scene = s;
  }, scene);
  await expect(page.locator('metaspec-graph g[data-id="zz_alpha"] > rect.sa-scene__body').first()).toHaveCount(1);
}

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

/** The element on a page, its shadow root holding GraphView's drawing with a live status, a selected part, a finding and an inactive part. */
async function openFour(page: Page, attrs: string, head = '', html = '<html lang="en">'): Promise<void> {
  await page.setContent(`<!doctype html>${html}<head><title>zz</title><style>${head}</style></head><body><main><metaspec-graph ${attrs}></metaspec-graph></main></body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
  await page.evaluate((markup) => {
    const root = document.querySelector('metaspec-graph')!.shadowRoot!;
    root.querySelector('div')!.innerHTML = markup;
  }, fourStates());
  await expect(page.locator('metaspec-graph .sa-scene__live-dot')).toHaveCount(1);
}

const paint = (page: Page, id: string) =>
  page.locator(`metaspec-graph g[data-id="${id}"] > rect.sa-scene__body`).first().evaluate((e) => {
    const s = getComputedStyle(e);
    return {fill: s.fill, stroke: s.stroke};
  });
const LIGHT_BLUE = {fill: 'rgb(219, 234, 254)', stroke: 'rgb(29, 78, 216)'};
const DARK_BLUE = {fill: 'rgb(23, 37, 84)', stroke: 'rgb(96, 165, 250)'};

/** Every colour the shadow root paints: fills and strokes of SVG shapes and text, the text colour, backgrounds and borders of HTML boxes, and the host's backdrop. */
const painted = (page: Page) =>
  page.locator('metaspec-graph').first().evaluate((host) => {
    const out: string[] = [];
    const shapes = new Set(['rect', 'path', 'circle', 'ellipse', 'line', 'polyline', 'polygon', 'text', 'tspan']);
    const name = (e: Element) => `${e.localName}.${(e.getAttribute('class') ?? '').split(' ').join('.')}`;
    const clear = (c: string) => c === 'none' || c === 'transparent' || c === 'rgba(0, 0, 0, 0)' || c.startsWith('url(');
    const hostBg = getComputedStyle(host).backgroundColor;
    if (!clear(hostBg)) out.push(`host background ${hostBg}`);
    for (const e of host.shadowRoot!.querySelectorAll('*')) {
      const s = getComputedStyle(e);
      if (s.display === 'none' || s.visibility === 'hidden') continue;
      if (e instanceof SVGElement) {
        if (!shapes.has(e.localName)) continue;
        if (!clear(s.fill)) out.push(`${name(e)} fill ${s.fill}`);
        if (!clear(s.stroke) && parseFloat(s.strokeWidth) > 0) out.push(`${name(e)} stroke ${s.stroke}`);
      } else if (e instanceof HTMLElement) {
        if ([...e.childNodes].some((n) => n.nodeType === 3 && (n.textContent ?? '').trim())) out.push(`${name(e)} color ${s.color}`);
        if (!clear(s.backgroundColor)) out.push(`${name(e)} background ${s.backgroundColor}`);
        for (const side of ['Top', 'Right', 'Bottom', 'Left'] as const) {
          const k = `border${side}`;
          if (parseFloat(s.getPropertyValue(`border-${side.toLowerCase()}-width`)) > 0 && s.getPropertyValue(`border-${side.toLowerCase()}-style`) !== 'none')
            out.push(`${name(e)} ${k} ${s.getPropertyValue(`border-${side.toLowerCase()}-color`)}`);
        }
      }
    }
    return out;
  });

test('adv:ancestor-opacity: --sa-inactive-opacity set on an ancestor does not reach the element (D507, README "It reads no variable an ancestor sets")', async ({page}) => {
  for (const theme of ['light', 'dark']) {
    await openFour(page, `theme="${theme}"`, 'body{--sa-inactive-opacity:0.2}');
    const opacity = await page
      .locator('metaspec-graph')
      .evaluate((host) => getComputedStyle(host.shadowRoot!.querySelector('g.sa-scene__box--inactive[data-id="zz_charlie"]')!).opacity);
    expect(opacity, theme).toBe('0.7');
  }
});

test('adv:light-scheme: theme="light" keeps light scrollbars on a page whose color-scheme is dark (D501: prefers-color-scheme and the page theme are not read)', async ({page}) => {
  await page.emulateMedia({colorScheme: 'dark'});
  for (const [what, head, html] of [
    ['page color-scheme light dark, system dark', ':root{color-scheme:light dark}', '<html lang="en">'],
    ["page html[data-theme='dark'] color-scheme dark", "html[data-theme='dark']{color-scheme:dark}", '<html lang="en" data-theme="dark">'],
  ] as const) {
    await open(page, '<metaspec-graph theme="light"></metaspec-graph>', head, html);
    expect(await paint(page, 'zz_alpha'), what).toEqual(LIGHT_BLUE);
    const scheme = await page.locator('metaspec-graph').evaluate((host) => ({
      host: getComputedStyle(host).colorScheme,
      frame: getComputedStyle(host.shadowRoot!.querySelector('.sa-graph__frame')!).colorScheme,
    }));
    expect(scheme, what).toEqual({host: expect.not.stringMatching(/dark/), frame: expect.not.stringMatching(/dark/)});
  }
});

test('adv:every-colour: a dark element on a light page paints no colour of the light set only, and a light element on a dark page none of the dark set only', async ({page}) => {
  const light = colours(false);
  const dark = colours(true);
  await openFour(page, 'theme="dark"', `${paletteCss}\nbody{color:#111827;fill:#111827;background:#ffffff}`);
  const inDark = await painted(page);
  expect(inDark.length).toBeGreaterThan(10);
  expect(inDark.filter((p) => only(light, dark).has(p.slice(p.indexOf('rgb'))))).toEqual([]);
  await openFour(page, 'theme="light"', `${paletteCss}\nbody{color:#e5e7eb;fill:#e5e7eb;background:#0f1115}`, '<html lang="en" data-theme="dark">');
  const inLight = await painted(page);
  expect(inLight.filter((p) => only(dark, light).has(p.slice(p.indexOf('rgb'))))).toEqual([]);
});

test('adv:switch-after-draw: a light drawing switched to dark in place takes the dark set for every mark, and back', async ({page}) => {
  const light = colours(false);
  const dark = colours(true);
  await openFour(page, 'theme="light"');
  const before = await painted(page);
  await page.evaluate(() => document.querySelector('metaspec-graph')!.setAttribute('theme', 'dark'));
  const after = await painted(page);
  expect(after.length).toBe(before.length);
  expect(after.filter((p) => only(light, dark).has(p.slice(p.indexOf('rgb'))))).toEqual([]);
  await page.evaluate(() => ((document.querySelector('metaspec-graph') as HTMLElement & {theme: string}).theme = 'light'));
  expect(await painted(page)).toEqual(before);
});

test('adv:values: Dark, DARK, empty, auto and padded values draw light, and the getter agrees with the paint', async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph>');
  for (const value of ['Dark', 'DARK', '', 'auto', ' dark', 'dark ', 'zz_dark', 'light']) {
    await page.evaluate((v) => document.querySelector('metaspec-graph')!.setAttribute('theme', v), value);
    expect(await paint(page, 'zz_alpha'), JSON.stringify(value)).toEqual(LIGHT_BLUE);
    expect(await page.locator('metaspec-graph').evaluate((e) => (e as HTMLElement & {theme: string}).theme), JSON.stringify(value)).toBe('light');
    expect(await page.locator('metaspec-graph').evaluate((e) => getComputedStyle(e).colorScheme), JSON.stringify(value)).not.toMatch(/dark/);
  }
  await page.evaluate(() => ((document.querySelector('metaspec-graph') as HTMLElement & {theme: string}).theme = 'dark'));
  expect(await paint(page, 'zz_alpha')).toEqual(DARK_BLUE);
  await page.evaluate(() => document.querySelector('metaspec-graph')!.setAttribute('theme', 'light'));
  expect(await paint(page, 'zz_alpha'), 'property then attribute').toEqual(LIGHT_BLUE);
  await page.evaluate(() => ((document.querySelector('metaspec-graph') as HTMLElement & {theme: string}).theme = 'dark'));
  await page.evaluate(() => document.querySelector('metaspec-graph')!.removeAttribute('theme'));
  expect(await paint(page, 'zz_alpha'), 'attribute removed').toEqual(LIGHT_BLUE);
});

test('adv:prefers-dark: a system in dark with no page styles leaves an element without theme, and with theme="light", light', async ({page}) => {
  await page.emulateMedia({colorScheme: 'dark'});
  await open(page, '<metaspec-graph></metaspec-graph><metaspec-graph theme="light"></metaspec-graph>');
  for (const nth of [0, 1]) {
    const got = await page
      .locator(`metaspec-graph >> nth=${nth}`)
      .evaluate((e) => ({bg: getComputedStyle(e).getPropertyValue('--sa-bg').trim(), fill: getComputedStyle(e.shadowRoot!.querySelector('g[data-id="zz_alpha"] > rect.sa-scene__body')!).fill}));
    expect(got, `element ${nth}`).toEqual({bg: '#ffffff', fill: LIGHT_BLUE.fill});
  }
});

test('adv:partial-override: one variable set on a dark element changes its marks only, the rest stays dark', async ({page}) => {
  await open(page, '<metaspec-graph theme="dark" style="--sa-line:rgb(1, 2, 3);--sa-live-ok:rgb(4, 5, 6)"></metaspec-graph>');
  const got = await page.locator('metaspec-graph').evaluate((host) => {
    const root = host.shadowRoot!;
    const s = (sel: string) => getComputedStyle(root.querySelector(sel)!);
    return {edge: s('.sa-scene__edge > path').stroke, pill: s('.sa-scene__pill').fill, pillStroke: s('.sa-scene__pill').stroke, label: s('.sa-scene__label').fill, live: getComputedStyle(host).getPropertyValue('--sa-live-ok').trim()};
  });
  expect(got).toEqual({edge: 'rgb(1, 2, 3)', pill: 'rgb(15, 17, 21)', pillStroke: 'rgb(1, 2, 3)', label: 'rgb(229, 231, 235)', live: 'rgb(4, 5, 6)'});
  expect(await paint(page, 'zz_alpha')).toEqual(DARK_BLUE);
});
