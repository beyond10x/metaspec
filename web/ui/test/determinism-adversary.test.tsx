/**
 * Adversary cases for story:graph-deterministic-embed (D510 to D519): ids of two drawings of one
 * view in one document, nested drawings side by side, and the races of `updateComplete`. On
 * hand-written scenes of invented `zz_` words; no network.
 */
import {cleanup, render} from '@testing-library/react';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import {GraphView} from '../src/index.js';
import type {Scene, SceneBox, SceneEdge, SceneNested} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = false;
});

afterEach(async () => {
  cleanup();
  document.body.replaceChildren();
  await new Promise((r) => setTimeout(r, 0));
});

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'blue', group: 'zz_group', container: false, on_border: false, ghost: false, findings: [], title: `${id} title`, x, y: 40, w: 120, h: 48, ...extra};
}

function edge(from: string, to: string, x = 0): SceneEdge {
  return {
    id: `${from}->${to}:zz_op`,
    from,
    to,
    label: 'zz_op',
    points: [
      [x, 64],
      [x + 10, 64],
    ],
    label_at: {x, y: 56, w: 40, h: 18},
    findings: [],
    title: `${from} to ${to} title`,
  };
}

function stub(id = 'zz_v', title = 'zz V', document = 'zz/doc.yaml'): Scene {
  return {
    format: 'metaspec-scene/1',
    document,
    view: {id, title, layout: 'layers', implicit: false},
    width: 480,
    height: 160,
    rows: [],
    boxes: [box('zz_alpha', 10), box('zz_bravo', 180), box('zz_charlie', 350)],
    edges: [edge('zz_alpha', 'zz_bravo', 130), edge('zz_bravo', 'zz_charlie', 300)],
    marks: [],
    legend: [],
  };
}

function room(x: number, y: number, inner?: SceneNested): SceneNested {
  return {
    x,
    y,
    w: 200,
    h: 120,
    digest: 'sha256:zz',
    document: `zz/inner-${x}.yaml`,
    view: 'zz_inner',
    layout: 'nested',
    boxes: [box('zz_in_a', x + 10, {y: y + 20, w: 80, ...(inner ? {nested: inner} : {})}), box('zz_in_b', x + 110, {y: y + 20, w: 80})],
    edges: [edge('zz_in_a', 'zz_in_b', x + 90)],
  };
}

/** Two parts side by side that each nest a document, which nests one in turn. */
function twinNest(): Scene {
  const s = stub('zz_twin', 'zz Twin');
  return {
    ...s,
    width: 900,
    height: 360,
    boxes: [...s.boxes, box('zz_left', 10, {y: 120, w: 420, h: 220, nested: room(20, 160, room(40, 200))}), box('zz_right', 450, {y: 120, w: 420, h: 220, nested: room(460, 160, room(480, 200))})],
  };
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** `'settled'` when `p` settles within `ms`, else `'hung'`. */
async function within(p: Promise<unknown>, ms = 500): Promise<'settled' | 'hung'> {
  return Promise.race([p.then(() => 'settled' as const), sleep(ms).then(() => 'hung' as const)]);
}

function svgs(root: ParentNode): Element[] {
  return [...root.querySelectorAll('svg.sa-scene')];
}

/** Each id-reference of `svg` (aria-labelledby tokens, url(#…)) and the element the scope resolves it to. */
function resolvedRefs(svg: Element, scope: Document | ShadowRoot): {ref: string; inside: boolean}[] {
  const out: {ref: string; inside: boolean}[] = [];
  for (const e of [svg, ...svg.querySelectorAll('*')]) {
    for (const a of e.getAttributeNames()) {
      const v = e.getAttribute(a)!;
      const refs = a === 'aria-labelledby' ? v.split(/\s+/).filter(Boolean) : [...v.matchAll(/url\(#([^)]+)\)/g)].map((m) => m[1]);
      for (const ref of refs) {
        const target = scope.getElementById(ref);
        out.push({ref, inside: target !== null && svg.contains(target)});
      }
    }
  }
  return out;
}

function ids(root: ParentNode): string[] {
  return [...root.querySelectorAll('[id]')].map((e) => e.id);
}

async function mount(scene: Scene): Promise<MetaspecGraph> {
  const el = document.createElement('metaspec-graph') as MetaspecGraph;
  el.scene = scene;
  document.body.append(el);
  await el.updateComplete;
  return el;
}

async function click(el: MetaspecGraph, target: Element): Promise<void> {
  target.dispatchEvent(new MouseEvent('click', {bubbles: true, composed: true}));
  await el.updateComplete;
}

describe('adversary: ids of two drawings of one view in one document (D510, D517)', () => {
  it('two GraphViews of one view id in one React page share no id, and each resolves its references inside itself', () => {
    // A host page draws a stored and a current version of one view side by side (D450: a host page
    // outside metaspec draws a scene with GraphView). It gives one of the two an id prefix of its
    // own (D517); the other keeps the view's.
    const {container} = render(
      <>
        <GraphView data={stub('zz_v', 'zz V', 'zz/stored.yaml')} />
        <GraphView data={stub('zz_v', 'zz V', 'zz/current.yaml')} idPrefix="zz_current" />
      </>,
    );
    // The drawings' ids only: the figure's `view-<key>` anchor was the same in both before D510 too.
    const all = svgs(container).flatMap((s) => ids(s));
    expect(
      all.filter((id, i) => all.indexOf(id) !== i),
      'ids of the two drawings that occur twice in the document',
    ).toEqual([]);
    const [, second] = svgs(container);
    const outside = resolvedRefs(second, document).filter((r) => !r.inside);
    expect(outside, 'references of the second drawing that resolve outside it').toEqual([]);
  });
});

describe('adversary: nested drawings side by side (D513)', () => {
  it('two sibling parts expanded down to the second level draw four markers with ids of their own', async () => {
    const el = await mount(twinNest());
    const root = el.shadowRoot!;
    const expand = async (id: string, depth: number, nth = 0) => {
      const all = [...root.querySelectorAll(`[role="button"].sa-scene__expand[data-id="${id}"]`)].filter((e) => {
        let n = 0;
        for (let p = e.parentElement; p; p = p.parentElement) if (p.classList.contains('sa-scene__nested')) n += 1;
        return n === depth;
      });
      await click(el, all[nth]);
    };
    await expand('zz_left', 0);
    await expand('zz_right', 0);
    await expand('zz_in_a', 1, 0);
    await expand('zz_in_a', 1, 1);
    expect(root.querySelectorAll('g.sa-scene__nested').length).toBe(4);
    const markers = [...root.querySelectorAll('marker')].map((m) => m.id).sort();
    expect(markers).toEqual(['v-zz_twin-arrow', 'v-zz_twin-n0arrow', 'v-zz_twin-n0n0arrow', 'v-zz_twin-n1arrow', 'v-zz_twin-n1n0arrow']);
    // Each nested edge points at the marker of its own drawing.
    for (const nested of root.querySelectorAll('g.sa-scene__nested')) {
      const own = nested.querySelector(':scope > defs > marker')!.id;
      for (const path of nested.querySelectorAll(':scope > g > g.sa-scene__edge > path')) expect(path.getAttribute('marker-end')).toBe(`url(#${own})`);
    }
  });
});

describe('adversary: updateComplete races (D512)', () => {
  it('a scene set, attached and removed in one task: updateComplete settles, nothing is drawn, and a re-add draws the bytes of a fresh mount', async () => {
    const want = svgs((await mount(stub())).shadowRoot!)[0].outerHTML;
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    el.scene = stub();
    document.body.append(el);
    el.remove();
    expect(await within(el.updateComplete)).toBe('settled');
    expect(svgs(el.shadowRoot!)).toEqual([]);
    document.body.append(el);
    expect(await within(el.updateComplete)).toBe('settled');
    expect(svgs(el.shadowRoot!)[0].outerHTML).toBe(want);
  });

  it('a promise taken before a further set settles, once the last scene is drawn', async () => {
    const el = await mount(stub());
    el.scene = stub('zz_w', 'zz W');
    const early = el.updateComplete;
    el.scene = stub('zz_x', 'zz X');
    expect(await within(early)).toBe('settled');
    expect(svgs(el.shadowRoot!)[0].outerHTML).toContain('zz X of zz/doc.yaml');
  });

  it('a drawn scene set to none, or to text that is no JSON, is gone once updateComplete settles', async () => {
    const el = await mount(stub());
    el.scene = undefined;
    await el.updateComplete;
    expect(svgs(el.shadowRoot!)).toEqual([]);
    el.scene = stub();
    await el.updateComplete;
    expect(svgs(el.shadowRoot!).length).toBe(1);
    el.scene = '{zz';
    await el.updateComplete;
    expect(svgs(el.shadowRoot!)).toEqual([]);
  });

  it('a host that answers metaspec-error of a scene that fails to draw with a fallback scene sees the fallback once updateComplete settles', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    document.body.append(el);
    el.addEventListener('metaspec-error', () => {
      el.scene = stub('zz_fallback', 'zz Fallback');
    });
    // The right shape, so the reader takes it; a box without `lines` throws while drawing (D478).
    const broken = stub();
    delete (broken.boxes[0] as Partial<SceneBox>).lines;
    const quiet = console.error;
    console.error = () => {};
    try {
      el.scene = broken;
      await el.updateComplete;
    } finally {
      console.error = quiet;
    }
    const drawn = svgs(el.shadowRoot!);
    expect(drawn.length).toBe(1);
    expect(drawn[0].outerHTML).toContain('zz Fallback of zz/doc.yaml');
  });

  it('after updateComplete the shadow root holds what is drawn: a frame that scrolls is a region at once, with no later change', async () => {
    // A narrow host: the frame's content is wider than the frame (jsdom lays nothing out).
    const proto = HTMLElement.prototype as unknown as Record<string, unknown>;
    Object.defineProperty(proto, 'scrollWidth', {configurable: true, get: () => 1000});
    Object.defineProperty(proto, 'clientWidth', {configurable: true, get: () => 200});
    try {
      const el = await mount(stub());
      const settled = el.shadowRoot!.innerHTML;
      await sleep(50);
      expect(await within(el.updateComplete)).toBe('settled');
      expect(el.shadowRoot!.innerHTML, 'the shadow root after updateComplete and 50 ms later').toBe(settled);
    } finally {
      delete proto.scrollWidth;
      delete proto.clientWidth;
    }
  });
});
