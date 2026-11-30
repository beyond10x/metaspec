import {expect, test, type Page} from '@playwright/test';
import path from 'node:path';

// story:graph-deterministic-embed (D510 to D519): <metaspec-graph> (web/ui/dist/element.js, built
// by `task ux`) draws the same bytes for the same input in a browser. The bytes are the
// `outerHTML` of the drawing's `svg.sa-scene`, read after `await el.updateComplete`. On a
// hand-written scene of invented words; no network.

const element = path.resolve(__dirname, '../../ui/dist/element.js');

function box(id: string, x: number, colour: string) {
  return {id, label: id, lines: [], colour, group: 'zz', container: false, on_border: false, ghost: false, findings: [] as number[], title: `${id} title`, x, y: 40, w: 120, h: 48};
}

function edge(from: string, to: string, x: number) {
  return {id: `${from}->${to}:zz_op`, from, to, label: 'zz_op', points: [[x, 64], [x + 40, 64]], label_at: {x, y: 56, w: 40, h: 18}, findings: [] as number[], title: `${from} to ${to}`};
}

/** `zz_v`: 3 boxes, 2 edges, 1 mark. */
const scene = {
  format: 'metaspec-scene/1',
  document: 'zz/doc.yaml',
  view: {id: 'zz_v', title: 'zz V', layout: 'layers', implicit: false},
  width: 480,
  height: 160,
  rows: [],
  boxes: [{...box('zz_alpha', 10, 'blue'), findings: [1]}, box('zz_bravo', 180, 'green'), box('zz_charlie', 350, 'blue')],
  edges: [edge('zz_alpha', 'zz_bravo', 130), edge('zz_bravo', 'zz_charlie', 300)],
  marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_alpha', x: 120, y: 40, w: 22}],
  legend: [],
};

type Graph = HTMLElement & {scene: unknown; updateComplete: Promise<void>};

/** A page with `body`, the element's script loaded. */
async function open(page: Page, body: string): Promise<void> {
  await page.setContent(`<!doctype html><html><body>${body}</body></html>`);
  await page.addScriptTag({path: element, type: 'module'});
  await page.waitForFunction(() => customElements.get('metaspec-graph') !== undefined);
}

/** Gives the scene to each element `selector` finds (in the document), waits for each, and returns each drawing's bytes. */
async function drawAll(page: Page, selector: string): Promise<string[]> {
  return page.evaluate(
    async ({selector, scene}) => {
      const els = [...document.querySelectorAll(selector)] as Graph[];
      for (const el of els) el.scene = scene;
      const out: string[] = [];
      for (const el of els) {
        await el.updateComplete;
        const svg = el.shadowRoot!.querySelectorAll('svg.sa-scene');
        if (svg.length !== 1) throw new Error(`${svg.length} svg.sa-scene drawn`);
        out.push(svg[0].outerHTML);
      }
      return out;
    },
    {selector, scene},
  );
}

test('rows 1 and 2: two elements of one scene, and a second page load, draw the same bytes', async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph><metaspec-graph></metaspec-graph>');
  const [a, b] = await drawAll(page, 'metaspec-graph');
  expect(b).toBe(a);
  expect(a).toContain('id="v-zz_v-t"');
  await page.reload();
  await open(page, '<metaspec-graph></metaspec-graph>');
  const [again] = await drawAll(page, 'metaspec-graph');
  expect(again).toBe(a);
});

test('row 3: elements constructed and discarded before the first mount change no byte', async ({page}) => {
  await open(page, '<metaspec-graph></metaspec-graph>');
  const [want] = await drawAll(page, 'metaspec-graph');
  await page.reload();
  await open(page, '<div id="later"></div>');
  const got = await page.evaluate(async (scene) => {
    for (let i = 0; i < 3; i += 1) document.createElement('metaspec-graph');
    const el = document.createElement('metaspec-graph') as Graph;
    el.scene = scene;
    document.getElementById('later')!.append(el);
    await el.updateComplete;
    return el.shadowRoot!.querySelector('svg.sa-scene')!.outerHTML;
  }, scene);
  expect(got).toBe(want);
});

test('row 6: two elements in shadow roots of their own resolve every reference inside their own root', async ({page}) => {
  // The second element lies inside the shadow root of another host, so the two roots nest apart.
  await open(page, '<metaspec-graph id="a"></metaspec-graph><div id="outer"></div>');
  const report = await page.evaluate(async (scene) => {
    const outer = document.getElementById('outer')!.attachShadow({mode: 'open'});
    const b = document.createElement('metaspec-graph') as Graph;
    outer.append(b);
    const a = document.getElementById('a') as Graph;
    a.scene = scene;
    b.scene = scene;
    await a.updateComplete;
    await b.updateComplete;
    return [a, b].map((el) => {
      const root = el.shadowRoot!;
      const all = [...root.querySelectorAll('*')];
      const ids = all.filter((e) => e.id).map((e) => e.id);
      const refs: string[] = [];
      for (const e of all) {
        for (const name of e.getAttributeNames()) {
          const v = e.getAttribute(name)!;
          if (name === 'aria-labelledby') refs.push(...v.split(/\s+/));
          for (const m of v.matchAll(/url\(#([^)]+)\)/g)) refs.push(m[1]);
        }
      }
      // The accessible name the browser computes from aria-labelledby inside the root.
      const svg = root.querySelector('svg.sa-scene')!;
      return {
        twice: ids.filter((id, i) => ids.indexOf(id) !== i),
        refs: refs.length,
        unresolved: refs.filter((r) => !root.getElementById(r)),
        outside: ids.filter((id) => document.getElementById(id) !== null),
        markerEnd: getComputedStyle(root.querySelector('g.sa-scene__edge path')!).markerEnd,
        title: svg.querySelector('title')!.textContent,
        bytes: svg.outerHTML,
      };
    });
  }, scene);
  for (const r of report) {
    expect(r.twice).toEqual([]);
    expect(r.refs).toBeGreaterThan(3);
    expect(r.unresolved).toEqual([]);
    expect(r.outside).toEqual([]);
    expect(r.markerEnd).toContain('#v-zz_v-arrow');
  }
  expect(report[1].bytes).toBe(report[0].bytes);
  const name = await page.locator('#a').locator('svg.sa-scene').getAttribute('aria-labelledby');
  expect(name).toBe('v-zz_v-t v-zz_v-d');
});

test('row 12: a narrow host and a wide host draw the same svg, measured once updateComplete settles', async ({page}) => {
  await open(page, '<div style="width: 200px"><metaspec-graph id="narrow"></metaspec-graph></div><div style="width: 1200px"><metaspec-graph id="wide"></metaspec-graph></div>');
  const [narrow, wide] = await drawAll(page, 'metaspec-graph');
  // Each frame is a viewport (story:graph-viewport, D522): it clips and does not scroll. The frame
  // measurement is in the bytes once `updateComplete` settles (D518): both hosts open at the floor
  // of 12 px labels (12 / 11, D520), above the fit of the 480 px scene to either width.
  const world = (svg: string) => /<g class="sa-scene__world" transform="([^"]*)"/.exec(svg)?.[1];
  expect(world(narrow)).toBe('translate(0 0) scale(1.0909)');
  expect(world(wide)).toBe('translate(0 0) scale(1.0909)');
  const frames = await page.evaluate(() =>
    ['narrow', 'wide'].map((id) => {
      const f = document.getElementById(id)!.shadowRoot!.querySelector('.sa-graph__frame')!;
      return {attrs: f.getAttributeNames().map((n) => `${n}=${f.getAttribute(n)}`).join(' '), svg: f.querySelector('svg.sa-scene')!.outerHTML};
    }),
  );
  for (const f of frames) {
    expect(f.attrs).toContain('sa-graph__frame--view');
    expect(f.attrs).toContain('--sa-graph-open-height: 175px');
  }
  // Nothing changes after `updateComplete`, and the two hosts draw the same bytes.
  expect(frames[0].svg).toBe(narrow);
  expect(frames[1].svg).toBe(wide);
  expect(narrow).toBe(wide);
});
