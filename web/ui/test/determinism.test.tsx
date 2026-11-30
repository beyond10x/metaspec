/**
 * story:graph-deterministic-embed (D510 to D519): the same input gives the same SVG bytes. The unit
 * of "same bytes" is the `outerHTML` of each `svg.sa-scene` (D511). The element's rows run with no
 * `act`: each waits on `updateComplete` (D512), the settled signal a host waits on. On hand-written
 * scenes of invented `zz_` words and on the committed pages of both fixture packs; no network.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import type {ComponentType} from 'react';
import {afterAll, afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {GraphSwitchData, LiveEvent, LiveLegend, Presentation, Scene, SceneBox, SceneEdge, SceneNested} from '../src/index.js';

beforeAll(() => {
  // A host's page is no act environment: the element's rows wait on `updateComplete` alone.
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = false;
});

afterEach(async () => {
  cleanup();
  document.body.replaceChildren();
  // A removal unmounts the element's root in a microtask; let it run before the next row.
  await new Promise((r) => setTimeout(r, 0));
});

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {
    id,
    label: id,
    lines: [],
    colour: 'blue',
    group: 'zz_group',
    container: false,
    on_border: false,
    ghost: false,
    findings: [],
    title: `${id} title`,
    x,
    y: 40,
    w: 120,
    h: 48,
    ...extra,
  };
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

/** `zz_v`: 3 boxes, 2 edges, 1 mark. */
function stub(id = 'zz_v', title = 'zz V'): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id, title, layout: 'layers', implicit: false},
    width: 480,
    height: 160,
    rows: [],
    boxes: [box('zz_alpha', 10, {icon: 'gate', findings: [1]}), box('zz_bravo', 180), box('zz_charlie', 350)],
    edges: [edge('zz_alpha', 'zz_bravo', 130), edge('zz_bravo', 'zz_charlie', 300)],
    marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_alpha', x: 120, y: 40, w: 22}],
    legend: [{label: 'zz Kilo', colour: 'blue', icon: 'gate', blocks: ['zz_kilo']}],
  };
}

function switchStub(): GraphSwitchData {
  return {views: [stub('zz_v', 'zz V'), stub('zz_v/edges', 'zz V edges')]};
}

/** A room of a nested drawing at (x, y): 2 boxes and 1 edge, and `inner` nested in its first box. */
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

/** `zz_nest`: a part that nests a document, which nests one in turn. */
function nestStub(): Scene {
  const s = stub('zz_nest', 'zz Nest');
  return {...s, width: 640, height: 320, boxes: [...s.boxes, box('zz_delta', 10, {y: 120, w: 420, h: 180, nested: room(20, 160, room(40, 200))})]};
}

function host(): HTMLElement {
  const el = document.createElement('metaspec-graph');
  return el;
}

/** An element given `scene`, attached to `parent`, drawn. */
async function mount(scene: Scene | GraphSwitchData, parent: ParentNode = document.body): Promise<MetaspecGraph> {
  const el = host() as MetaspecGraph;
  el.scene = scene;
  parent.append(el);
  await el.updateComplete;
  return el;
}

/** The drawing's bytes (D511): the `outerHTML` of the one `svg.sa-scene` in `root`. */
function bytes(root: ParentNode | null | undefined): string {
  const svgs = root ? [...root.querySelectorAll('svg.sa-scene')] : [];
  if (svgs.length !== 1) throw new Error(`${svgs.length} svg.sa-scene drawn, not 1`);
  return svgs[0].outerHTML;
}

function shadow(el: Element): ShadowRoot {
  if (!el.shadowRoot) throw new Error('no open shadow root');
  return el.shadowRoot;
}

/** Every id in `root`, every `aria-labelledby` token and every `url(#…)` it names. */
function references(root: ParentNode): {ids: string[]; refs: string[]} {
  const all = [...root.querySelectorAll('*')];
  const ids = all.filter((e) => e.id !== '').map((e) => e.id);
  const refs: string[] = [];
  for (const e of all) {
    for (const a of e.getAttributeNames()) {
      const v = e.getAttribute(a)!;
      if (a === 'aria-labelledby' || a === 'aria-describedby') refs.push(...v.split(/\s+/).filter(Boolean));
      for (const m of v.matchAll(/url\(#([^)]+)\)/g)) refs.push(m[1]);
    }
  }
  return {ids, refs};
}

/** No id twice in `root`, and every reference found in it; the number of references. */
function expectResolved(root: Document | ShadowRoot, where: string): number {
  const {ids, refs} = references(root);
  const twice = ids.filter((id, i) => ids.indexOf(id) !== i);
  expect(twice, `${where}: ids that occur twice`).toEqual([]);
  for (const ref of refs) expect(root.getElementById(ref), `${where}: ${ref}`).not.toBeNull();
  return refs.length;
}

/** A reader's click, outside `act`, and the wait a host makes for its drawing. */
async function click(el: MetaspecGraph, target: Element): Promise<void> {
  target.dispatchEvent(new MouseEvent('click', {bubbles: true, composed: true}));
  await el.updateComplete;
}

function expander(root: ParentNode, id: string, depth = 0): Element {
  const all = [...root.querySelectorAll(`[role="button"].sa-scene__expand[data-id="${id}"]`)];
  const b = all.find((e) => {
    let n = 0;
    for (let p = e.parentElement; p; p = p.parentElement) if (p.classList.contains('sa-scene__nested')) n += 1;
    return n === depth;
  });
  if (!b) throw new Error(`no expand button of ${id} at depth ${depth}`);
  return b;
}

describe('the embedded graph draws the same bytes for the same input (story:graph-deterministic-embed)', () => {
  it('row 1: two elements of one stub mounted one after the other give byte-equal svg', async () => {
    const a = await mount(stub());
    const b = await mount(stub());
    expect(bytes(shadow(b))).toBe(bytes(shadow(a)));
  });

  it('row 3: a detached element constructed and discarded before the first mount changes no byte', async () => {
    const first = await mount(stub());
    const want = bytes(shadow(first));
    first.remove();
    await new Promise((r) => setTimeout(r, 0));
    for (let i = 0; i < 3; i += 1) host();
    const discarded = host() as MetaspecGraph;
    discarded.scene = stub();
    const after = await mount(stub());
    expect(bytes(shadow(after))).toBe(want);
  });

  it('row 4: removed and added again, and moved to another parent, the element draws the same bytes', async () => {
    const el = await mount(stub());
    const root = shadow(el);
    const want = bytes(root);
    el.remove();
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('svg.sa-scene')).toBeNull();
    document.body.append(el);
    await el.updateComplete;
    expect(bytes(root)).toBe(want);
    const other = document.createElement('section');
    document.body.append(other);
    other.append(el);
    await el.updateComplete;
    expect(bytes(root)).toBe(want);
  });

  it('row 5: a switch shown with its edges view and back draws the bytes of a fresh mount of the first view', async () => {
    const el = await mount(switchStub());
    const root = shadow(el);
    const first = bytes(root);
    const buttons = [...root.querySelectorAll('button.sa-switch__choice')];
    await click(el, buttons[1]);
    expect(bytes(root)).not.toBe(first);
    await click(el, root.querySelectorAll('button.sa-switch__choice')[0]);
    expect(bytes(root)).toBe(first);
    expect(bytes(shadow(await mount(switchStub())))).toBe(first);
    expect(bytes(shadow(await mount(switchStub().views[0])))).toBe(first);
  });

  it('row 6: two elements in separate shadow roots each resolve every reference inside their own root, no id twice', async () => {
    const a = await mount(nestStub());
    const b = await mount(nestStub());
    // Expanded down to the second level, so the nested drawings' markers are in the roots too.
    for (const el of [a, b]) {
      await click(el, expander(shadow(el), 'zz_delta'));
      await click(el, expander(shadow(el), 'zz_in_a', 1));
    }
    for (const [name, el] of [['a', a], ['b', b]] as const) {
      const root = shadow(el);
      expect(root.querySelectorAll('g.sa-scene__nested').length, name).toBe(2);
      expect(expectResolved(root, name)).toBeGreaterThan(4);
      // Nothing an element draws is found from the document or from the other element's root.
      for (const id of references(root).ids) expect(document.getElementById(id), id).toBeNull();
    }
    expect(bytes(shadow(b))).toBe(bytes(shadow(a)));
  });

  it('row 7: the same refs in two orders give the same bytes; an unknown ref changes nothing', async () => {
    const refs = [
      {kind: 'part', id: 'zz_charlie'},
      {kind: 'link', id: 'zz_alpha->zz_bravo:zz_op'},
      {kind: 'part', id: 'zz_alpha'},
    ] as const;
    const el = await mount(stub());
    const root = shadow(el);
    const none = bytes(root);
    el.selected = [...refs];
    await el.updateComplete;
    const one = bytes(root);
    expect(one).not.toBe(none);
    el.selected = [...refs].reverse();
    await el.updateComplete;
    expect(bytes(root)).toBe(one);
    el.selected = [refs[1], {kind: 'part', id: 'zz_nowhere'}, refs[0], refs[2]];
    await el.updateComplete;
    expect(bytes(root)).toBe(one);
    el.selected = {kind: 'link', id: 'zz_nowhere'};
    await el.updateComplete;
    expect(bytes(root)).toBe(none);
    const other = await mount(stub());
    other.selected = [refs[2], refs[0], refs[1]];
    await other.updateComplete;
    expect(bytes(shadow(other))).toBe(one);
  });

  it('row 8: after updateComplete a property set and set again to the same value give the same bytes', async () => {
    const scene = stub();
    const el = host() as MetaspecGraph;
    expect(el.updateComplete).toBeInstanceOf(Promise);
    el.scene = scene;
    document.body.append(el);
    await el.updateComplete;
    const root = shadow(el);
    const want = bytes(root);
    el.scene = scene;
    await el.updateComplete;
    expect(bytes(root)).toBe(want);
    el.scene = structuredClone(scene);
    await el.updateComplete;
    expect(bytes(root)).toBe(want);
    el.scene = JSON.stringify(scene);
    await el.updateComplete;
    expect(bytes(root)).toBe(want);
    el.setAttribute('selected', JSON.stringify({kind: 'part', id: 'zz_bravo'}));
    await el.updateComplete;
    const picked = bytes(root);
    expect(picked).not.toBe(want);
    el.selected = {kind: 'part', id: 'zz_bravo'};
    await el.updateComplete;
    expect(bytes(root)).toBe(picked);
    // A new scene is drawn by the time updateComplete settles.
    el.scene = stub('zz_w', 'zz W');
    await el.updateComplete;
    expect(bytes(root)).toContain('zz W of zz/doc.yaml');
  });

  it('row 10: a nested stub expanded and collapsed again draws the bytes of never expanded; one click sequence twice gives one result', async () => {
    const el = await mount(nestStub());
    const root = shadow(el);
    const never = bytes(root);
    await click(el, expander(root, 'zz_delta'));
    const open = bytes(root);
    expect(open).not.toBe(never);
    await click(el, expander(root, 'zz_in_a', 1));
    await click(el, expander(root, 'zz_in_a', 1));
    expect(bytes(root)).toBe(open);
    await click(el, expander(root, 'zz_delta'));
    expect(bytes(root)).toBe(never);
    const sequence = async (g: MetaspecGraph) => {
      const r = shadow(g);
      await click(g, expander(r, 'zz_delta'));
      await click(g, expander(r, 'zz_in_a', 1));
      await click(g, expander(r, 'zz_delta'));
      await click(g, expander(r, 'zz_delta'));
      return bytes(r);
    };
    const a = await sequence(await mount(nestStub()));
    const b = await sequence(await mount(nestStub()));
    expect(b).toBe(a);
    // Collapsing the outer part drops the state inside it: open again, its inner part is closed.
    expect(a.match(/class="sa-scene__nested"/g)?.length).toBe(1);
  });

  it('row 15 (story:inactive-nested): expanded at every depth, inactive absent, empty or naming no part draws the same bytes; one naming a nested part changes them, and removed again gives the first bytes', async () => {
    const el = await mount(nestStub());
    const root = shadow(el);
    await click(el, expander(root, 'zz_delta'));
    await click(el, expander(root, 'zz_in_a', 1));
    const never = bytes(root);
    expect(never).not.toContain('inactive');
    for (const value of ['[]', '["zz_none"]']) {
      el.setAttribute('inactive', value);
      await el.updateComplete;
      expect(bytes(root), value).toBe(never);
    }
    el.setAttribute('inactive', '["zz_in_b"]');
    await el.updateComplete;
    const dim = bytes(root);
    expect(dim).not.toBe(never);
    // zz_in_b is drawn at both depths: both are dimmed, with the edge to it.
    expect(dim.match(/sa-scene__box--inactive/g)?.length).toBe(2);
    expect(dim.match(/sa-scene__edge--inactive/g)?.length).toBe(2);
    el.removeAttribute('inactive');
    await el.updateComplete;
    expect(bytes(root)).toBe(never);
    (el as MetaspecGraph & {inactive: unknown}).inactive = [];
    await el.updateComplete;
    expect(bytes(root)).toBe(never);
  });

  it('row 11: the bytes hold no React id, no mg prefix, no timestamp; the ids come from the view id alone', async () => {
    const el = await mount(nestStub());
    await click(el, expander(shadow(el), 'zz_delta'));
    await click(el, expander(shadow(el), 'zz_in_a', 1));
    const views = await mount(switchStub());
    const odd = await mount(stub('zz v~', 'zz Odd'));
    for (const html of [bytes(shadow(el)), bytes(shadow(views)), bytes(shadow(odd))]) {
      expect(html).not.toMatch(/r_|«|»|:r[0-9a-z]+:/);
      expect(html).not.toMatch(/\bmg[0-9]/);
      expect(html).not.toMatch(/\b1[0-9]{12}\b|\d{4}-\d{2}-\d{2}T/);
    }
    // The static page's `view_prefix`: `v-` and the view key with `/` as `.`.
    expect(shadow(el).querySelector('svg.sa-scene')!.getAttribute('aria-labelledby')).toBe('v-zz_nest-t v-zz_nest-d');
    expect(shadow(views).querySelector('svg.sa-scene > title')!.id).toBe('v-zz_v-t');
    expect(shadow(odd).querySelector('svg.sa-scene > title')!.id).toBe('v-zz~20v~7e-t');
    const markers = [...shadow(el).querySelectorAll('marker')].map((m) => m.id);
    expect(markers).toEqual(['v-zz_nest-arrow', 'v-zz_nest-n0arrow', 'v-zz_nest-n0n0arrow']);
    await click(views, shadow(views).querySelectorAll('button.sa-switch__choice')[1]);
    expect(shadow(views).querySelector('svg.sa-scene > title')!.id).toBe('v-zz_v.edges-t');
  });

  it('row 14 (D517): one view drawn twice in one page, one of them with idPrefix, nested and switched, shares no svg id and resolves inside itself', () => {
    const plain = bytes(render(<ui.GraphView data={nestStub()} />).container);
    cleanup();
    expect(bytes(render(<ui.GraphView data={nestStub()} idPrefix={undefined} />).container), 'no idPrefix draws the bytes of D510').toBe(plain);
    cleanup();
    const {container} = render(
      <>
        <ui.GraphView data={nestStub()} />
        <ui.GraphView data={nestStub()} idPrefix="zz_other" />
        <ui.GraphSwitch data={switchStub()} />
        <ui.GraphSwitch data={switchStub()} idPrefix="zz_twin" />
      </>,
    );
    for (const b of container.querySelectorAll('[role="button"].sa-scene__expand[data-id="zz_delta"]')) fireEvent.click(b);
    for (const b of container.querySelectorAll('[role="button"].sa-scene__expand[data-id="zz_in_a"]')) fireEvent.click(b);
    const svgs = [...container.querySelectorAll('svg.sa-scene')];
    expect(svgs.length).toBe(4);
    expect(svgs[1].querySelector(':scope > title')!.id).toBe('zz_other-t');
    expect([...svgs[1].querySelectorAll('marker')].map((m) => m.id)).toEqual(['zz_other-arrow', 'zz_other-n0arrow', 'zz_other-n0n0arrow']);
    const check = () => {
      const all = [...container.querySelectorAll('svg.sa-scene')];
      const ids = all.flatMap((s) => references(s).ids);
      expect(ids.filter((id, i) => ids.indexOf(id) !== i), 'svg ids that occur twice in the page').toEqual([]);
      for (const s of all) for (const ref of references(s).refs) expect(s.contains(document.getElementById(ref)), ref).toBe(true);
    };
    check();
    for (const sw of container.querySelectorAll('.sa-switch')) fireEvent.click(sw.querySelectorAll('button.sa-switch__choice')[1]);
    expect(container.querySelectorAll('svg.sa-scene')[3].querySelector(':scope > title')!.id).toBe('zz_twin-t');
    check();
  });
});

const legend: LiveLegend = {
  status: {
    kind: 'zz_state',
    values: [
      {value: 'up', tone: 'ok', word: 'zz running'},
      {value: 'down', tone: 'bad', word: 'zz stopped'},
    ],
  },
  counters: [{kind: 'zz_errors', word: 'zz errors'}],
};

/** Live events whose `at` values are drawn nowhere. */
const events: LiveEvent[] = [
  {part_id: 'zz_alpha', kind: 'zz_state', value: 'up', at: 1764489600123},
  {part_id: 'zz_bravo', kind: 'zz_state', value: 'down', at: '2026-11-30T08:00:00.123456789Z'},
  {part_id: 'zz_bravo', kind: 'zz_errors', value: 7, at: 1764489600456},
  {part_id: 'zz_alpha', kind: 'zz_errors', value: 3, at: '2026-11-30T09:15:00+01:00'},
  {part_id: 'zz_charlie', kind: 'zz_state', value: 'up', at: 1764489600789},
];

function storeOf(list: readonly LiveEvent[]) {
  const store = ui.createLiveStore({legend, scenes: stub()});
  for (const e of list) store.apply(e);
  return store;
}

function drawLive(list: readonly LiveEvent[]): string {
  const {container} = render(<ui.GraphView data={stub()} live={storeOf(list)} />);
  const html = bytes(container);
  cleanup();
  return html;
}

describe('live state draws the same bytes for the same events (story:graph-deterministic-embed row 9, GraphView)', () => {
  it('row 9: one list applied twice, two orders of different at, and one by one against the final state give one result', () => {
    const once = drawLive(events);
    expect(once).toContain('zz stopped');
    expect(drawLive(events)).toBe(once);
    // The newest `at` of a part and kind wins, whichever arrives first.
    const older = {part_id: 'zz_bravo', kind: 'zz_state', value: 'up', at: 1764489600000};
    expect(drawLive([...events, older])).toBe(once);
    expect(drawLive([older, ...events])).toBe(once);
    // Events one by one into a drawn view equal a fresh view given the final state.
    const store = ui.createLiveStore({legend, scenes: stub()});
    const {container} = render(<ui.GraphView data={stub()} live={store} />);
    for (const e of events) {
      act(() => {
        store.apply(e);
      });
    }
    const stepped = bytes(container);
    cleanup();
    expect(stepped).toBe(once);
  });

  it('row 11: no at value of the events is drawn', () => {
    const html = drawLive(events);
    for (const e of events) expect(html, String(e.at)).not.toContain(String(e.at));
    expect(html).not.toMatch(/1764489600|2026-11-30|T0[89]:/);
  });
});

const expected = resolve(process.cwd(), '../../fixtures/expected/site');
const packs = (JSON.parse(readFileSync(join(expected, 'index.json'), 'utf8')) as {packs: {pack: string}[]}).packs
  .map((p) => p.pack)
  .filter((n) => existsSync(join(expected, n, 'site.json')))
  .sort();

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

// The fixture site holds a switch, so the check of the edges views checks something.
let switchesShown = 0;
afterAll(() => {
  expect(switchesShown).toBeGreaterThan(0);
});

const TAG = /<([A-Z][A-Za-z]*) data=\{(?:page\.data\["([^"]+)"\]|page\.data\.tables\[(\d+)\]|(null))\} presentation=\{site\.presentation\} \/>/g;

describe.each(packs)('the docs site of pack %s (story:graph-deterministic-embed rows 13 and 6)', (pack) => {
  const root = join(expected, pack);
  const site = JSON.parse(readFileSync(join(root, 'site.json'), 'utf8')) as {presentation: Presentation};
  const pages = walk(join(root, 'docs'))
    .filter((p) => p.endsWith('.mdx'))
    .map((file) => {
      const id = relative(join(root, 'docs'), file).replace(/\.mdx$/, '');
      const page = JSON.parse(readFileSync(join(root, 'pages', `${id}.json`), 'utf8')) as {data: Record<string, unknown>};
      const tags = [...readFileSync(file, 'utf8').matchAll(TAG)].map((m) => ({
        name: m[1],
        data: m[2] !== undefined ? page.data[m[2]] : m[3] !== undefined ? (page.data.tables as unknown[])[Number(m[3])] : null,
      }));
      return {id, tags};
    });
  const component = (name: string) => (ui as unknown as Record<string, ComponentType<{data: unknown; presentation: Presentation}>>)[name];

  it('row 13: every GraphView and GraphSwitch of every page draws the same bytes twice, with no normalising step', () => {
    let drawn = 0;
    for (const {id, tags} of pages) {
      for (const tag of tags.filter((t) => t.name === 'GraphView' || t.name === 'GraphSwitch')) {
        const Component = component(tag.name);
        const html = () => {
          const {container} = render(<Component data={tag.data} presentation={site.presentation} />);
          const out = container.innerHTML;
          cleanup();
          return out;
        };
        const first = html();
        expect(html(), `${id}: ${tag.name}`).toBe(first);
        drawn += 1;
      }
    }
    expect(drawn).toBeGreaterThan(5);
  });

  it('row 6 on the site: the components of one page share no id, and every reference resolves in the page', () => {
    let refs = 0;
    for (const {id, tags} of pages) {
      const {container} = render(
        <>
          {tags.map((t, i) => {
            const Component = component(t.name);
            return <Component key={i} data={t.data} presentation={site.presentation} />;
          })}
        </>,
      );
      refs += expectResolved(document, id);
      // Each switch shows its edges view too; its ids meet none of the page's.
      for (const s of container.querySelectorAll('.sa-switch')) {
        fireEvent.click(s.querySelectorAll('button.sa-switch__choice')[1]);
        switchesShown += 1;
      }
      refs += expectResolved(document, `${id}, edges views`);
      cleanup();
    }
    expect(refs, `${pack}: references checked`).toBeGreaterThan(50);
  });
});
