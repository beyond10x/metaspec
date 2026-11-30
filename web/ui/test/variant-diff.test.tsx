/**
 * story:graph-variant-diff: two variants of a document, only what differs is marked (D490 to
 * D499). `metaspec diff` writes the scenes of both documents with an optional `change` on a box,
 * an edge or a badge; GraphView draws a class, `data-change`, a word in the title and, on a box,
 * one outline rect, and moves nothing. Stub scenes of invented `zz_` words, and every committed
 * scene of fixtures/expected for the geometry and for the bytes of a scene without `change`. No
 * network.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {createHash} from 'node:crypto';
import {readdirSync, readFileSync, statSync, writeFileSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {LiveLegend, Scene, SceneBadge, SceneBox, SceneEdge} from '../src/index.js';

const fixtures = resolve(process.cwd(), '../../fixtures/expected');
const digests = resolve(process.cwd(), 'test/variant-diff.scenes.sha256');
const BLESS = process.env.METASPEC_BLESS === '1';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  cleanup();
  await act(async () => {
    document.body.replaceChildren();
  });
});

type Change = 'added' | 'removed' | 'changed' | 'inside';
const CHANGES: Change[] = ['added', 'removed', 'changed', 'inside'];

function box(id: string, x: number, y: number, w: number, h: number, more: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'blue', group: 'zz_group', container: false, on_border: false, ghost: false, findings: [], title: `${id} title`, x, y, w, h, ...more};
}

function edge(from: string, to: string, y: number, more: Partial<SceneEdge> = {}): SceneEdge {
  return {
    id: `${from}->${to}:zz_op`,
    from,
    to,
    label: 'zz_op',
    points: [
      [140, y],
      [200, y],
    ],
    label_at: {x: 150, y: y - 9, w: 40, h: 18},
    findings: [],
    title: `${from} to ${to}`,
    ...more,
  };
}

function badge(from: string, to: string, x: number, y: number): SceneBadge {
  return {id: `${from}->${to}:zz_call`, from, to, label: `${to} zz_call`, at: {x, y, w: 90, h: 18}, findings: [], title: `${from} calls ${to}`};
}

/**
 * zz_outer nests a document whose zz_inner changed: zz_inner is `changed`, zz_outer `inside`.
 * zz_plain and zz_other carry no change, and neither do the edges and the badge.
 */
function marked(): Scene {
  const inner = box('zz_inner', 30, 90, 120, 40, {change: 'changed'});
  const sibling = box('zz_sibling', 170, 90, 120, 40);
  const outer = box('zz_outer', 10, 10, 300, 140, {
    change: 'inside',
    nested: {
      digest: `sha256:${'ab'.repeat(32)}`,
      document: 'zz/inner.yaml',
      view: 'zz_v',
      layout: 'nested',
      x: 20,
      y: 70,
      w: 280,
      h: 70,
      boxes: [inner, sibling],
      edges: [edge('zz_inner', 'zz_sibling', 110)],
    },
  });
  return {
    format: 'metaspec-scene/1',
    document: 'zz/outer.yaml',
    view: {id: 'zz_v', title: 'zz V', layout: 'nested', implicit: false},
    width: 760,
    height: 200,
    rows: [],
    boxes: [outer, box('zz_plain', 360, 10, 140, 60), box('zz_other', 560, 10, 140, 60)],
    edges: [edge('zz_plain', 'zz_other', 40, {points: [[500, 40], [560, 40]], label_at: {x: 510, y: 31, w: 40, h: 18}})],
    badges: [badge('zz_plain', 'zz_other', 370, 44)],
    marks: [],
    legend: [],
  };
}

/** Every `change` dropped, at any depth. */
function unmarked<T>(value: T): T {
  return JSON.parse(JSON.stringify(value, (k, v) => (k === 'change' ? undefined : v))) as T;
}

/** Clicks every expand button until every nested drawing is shown. */
function expandAll(root: ParentNode): void {
  for (let round = 0; round < 8; round++) {
    const closed = [...root.querySelectorAll('[role="button"].sa-scene__expand[aria-expanded="false"]')];
    if (closed.length === 0) return;
    for (const b of closed) fireEvent.click(b);
  }
}

/** Every element of a drawing that carries a change: its tag, class and data-change. */
function changed(root: ParentNode): string[] {
  return [...root.querySelectorAll('[data-change]')].map((g) => `${g.getAttribute('data-id')} ${g.getAttribute('data-change')}`);
}

/** The geometry of every drawn shape: tag, class, and x, y, width, height or d. */
function geometry(root: ParentNode): string[] {
  return [...root.querySelectorAll('svg.sa-scene rect, svg.sa-scene path, svg.sa-scene text')]
    .filter((e) => !e.classList.contains('sa-scene__change'))
    .map((e) => [e.tagName, e.getAttribute('class') ?? '', ...['x', 'y', 'width', 'height', 'd'].map((a) => e.getAttribute(a) ?? '')].join(' '));
}

function walk(dir: string): string[] {
  return readdirSync(dir)
    .sort()
    .flatMap((n) => {
      const p = join(dir, n);
      return statSync(p).isDirectory() ? walk(p) : [p];
    });
}

function scenesIn(o: unknown, out: Scene[]): void {
  if (!o || typeof o !== 'object') return;
  const s = o as Scene;
  if (s.format === 'metaspec-scene/1' && Array.isArray(s.boxes)) {
    out.push(s);
    return;
  }
  for (const v of Object.values(o)) scenesIn(v, out);
}

/** Every committed scene of fixtures/expected, by its file and its place in it. */
function committed(): [string, Scene][] {
  const out: [string, Scene][] = [];
  for (const f of walk(fixtures).filter((p) => p.endsWith('.json'))) {
    const found: Scene[] = [];
    scenesIn(JSON.parse(readFileSync(f, 'utf8')), found);
    found.forEach((s, i) => out.push([`${relative(fixtures, f)}#${i}`, s]));
  }
  return out;
}

/** Every box, edge and badge of a scene, nested drawings included, each given a change in turn. */
function markEverything(scene: Scene): Scene {
  const s = JSON.parse(JSON.stringify(scene)) as Scene;
  let n = 0;
  const next = () => CHANGES[n++ % CHANGES.length];
  const walkBoxes = (boxes: SceneBox[], edges: SceneEdge[], badges: SceneBadge[] | undefined) => {
    for (const b of boxes) {
      b.change = next();
      if (b.nested) walkBoxes(b.nested.boxes, b.nested.edges, b.nested.badges);
    }
    for (const e of edges) e.change = next();
    for (const h of badges ?? []) h.change = next();
  };
  walkBoxes(s.boxes, s.edges, s.badges);
  return s;
}

/** The markup of a drawing with every nested drawing shown, its per-render id prefix replaced. */
function markup(scene: Scene): string {
  const {container, unmount} = render(<ui.GraphView data={scene} />);
  expandAll(container);
  const html = container.innerHTML;
  unmount();
  const svg = /aria-labelledby="([^" ]+)-t /.exec(html);
  return svg ? html.split(svg[1]).join('P') : html;
}

describe('two variants of a document: only what differs is marked (story:graph-variant-diff)', () => {
  it('vdiff-web:one-marked: one changed box and its nesting box inside, every other part unmarked', () => {
    const {container} = render(<ui.GraphView data={marked()} />);
    expandAll(container);
    const changedBoxes = [...container.querySelectorAll('g.sa-scene__box--changed')];
    const insideBoxes = [...container.querySelectorAll('g.sa-scene__box--inside')];
    expect(changedBoxes.map((g) => g.getAttribute('data-id'))).toEqual(['zz_inner']);
    expect(insideBoxes.map((g) => g.getAttribute('data-id'))).toEqual(['zz_outer']);
    expect(changedBoxes[0].getAttribute('data-change')).toBe('changed');
    expect(insideBoxes[0].getAttribute('data-change')).toBe('inside');
    expect(changedBoxes[0].querySelector(':scope > title')!.textContent).toContain('changed');
    expect(insideBoxes[0].querySelector(':scope > title')!.textContent).toContain('changed inside');
    // One outline rect per marked box, none elsewhere.
    expect([...container.querySelectorAll('rect.sa-scene__change')].map((r) => r.closest('g')!.getAttribute('data-id'))).toEqual(['zz_outer', 'zz_inner']);
    expect(changed(container)).toEqual(['zz_outer inside', 'zz_inner changed']);
    for (const g of container.querySelectorAll('g.sa-scene__box, g.sa-scene__edge, g.sa-scene__badge')) {
      const id = g.getAttribute('data-id');
      if (id === 'zz_inner' || id === 'zz_outer') continue;
      expect(g.hasAttribute('data-change'), id ?? '').toBe(false);
      expect(g.getAttribute('class'), id ?? '').not.toMatch(/--(changed|inside|removed|new)\b/);
      expect(g.querySelector(':scope > title')!.textContent, id ?? '').not.toMatch(/changed|added|removed/);
    }
  });

  it('vdiff-web:one-marked: an added, a removed and a changed edge and badge carry their class, title and data-change', () => {
    const s = unmarked(marked());
    s.edges[0].change = 'added';
    s.badges![0].change = 'removed';
    s.boxes[1].change = 'added';
    s.boxes[2].change = 'removed';
    s.boxes[0].nested!.edges[0].change = 'changed';
    const {container} = render(<ui.GraphView data={s} />);
    expandAll(container);
    expect(changed(container)).toEqual(['zz_plain added', 'zz_other removed', 'zz_inner->zz_sibling:zz_op changed', 'zz_plain->zz_other:zz_call removed', 'zz_plain->zz_other:zz_op added']);
    const edgeG = container.querySelector('g.sa-scene__edge[data-id="zz_plain->zz_other:zz_op"]')!;
    expect(edgeG.classList.contains('sa-scene__edge--new')).toBe(true);
    // An added variant is not a link a refs field added (`--added`).
    expect(edgeG.classList.contains('sa-scene__edge--added')).toBe(false);
    expect(edgeG.querySelector(':scope > title')!.textContent).toContain('added');
    const badgeG = container.querySelector('g.sa-scene__badge[data-id="zz_plain->zz_other:zz_call"]')!;
    expect(badgeG.classList.contains('sa-scene__badge--removed')).toBe(true);
    expect(container.querySelector('g.sa-scene__box[data-id="zz_plain"]')!.classList.contains('sa-scene__box--new')).toBe(true);
    expect(container.querySelector('g.sa-scene__box[data-id="zz_other"]')!.classList.contains('sa-scene__box--removed')).toBe(true);
    expect(container.querySelector('g.sa-scene__nested g.sa-scene__edge[data-change="changed"]')!.classList.contains('sa-scene__edge--changed')).toBe(true);
  });

  it('vdiff-web:no-move: every box, edge, pill and text keeps its x, y, width, height and path with and without change', () => {
    const plain = render(<ui.GraphView data={unmarked(marked())} />);
    expandAll(plain.container);
    const before = geometry(plain.container);
    plain.unmount();
    const with_ = render(<ui.GraphView data={marked()} />);
    expandAll(with_.container);
    expect(geometry(with_.container)).toEqual(before);
    expect(before.length).toBeGreaterThan(10);
  });

  it('vdiff-web:no-move: on every committed scene, each box, edge and badge marked in turn moves nothing', () => {
    const all = committed().filter(([, s]) => !s.matrix);
    expect(all.length).toBeGreaterThan(100);
    let shapes = 0;
    for (const [file, s] of all) {
      const a = render(<ui.GraphView data={s} />);
      expandAll(a.container);
      const before = geometry(a.container);
      a.unmount();
      const b = render(<ui.GraphView data={markEverything(s)} />);
      expandAll(b.container);
      expect(geometry(b.container), file).toEqual(before);
      b.unmount();
      shapes += before.length;
    }
    expect(shapes).toBeGreaterThan(1000);
  });

  it('vdiff-web:old-scene: a scene without change renders byte for byte as before (variant-diff.scenes.sha256)', () => {
    const all = committed();
    expect(all.length).toBeGreaterThan(100);
    const lines = all.map(([file, s]) => `${createHash('sha256').update(markup(s)).digest('hex')}  ${file}`);
    const text = `${lines.join('\n')}\n`;
    if (BLESS) writeFileSync(digests, text);
    expect(text).toBe(readFileSync(digests, 'utf8'));
  });

  it('vdiff-web:embed: <metaspec-graph> given a marked scene draws the classes in its shadow root; select still picks a changed box', async () => {
    const s = marked();
    s.boxes[1].change = 'changed';
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = s;
      document.body.append(el);
    });
    const root = el.shadowRoot!;
    expect([...root.querySelectorAll('g.sa-scene__box--changed')].map((g) => g.getAttribute('data-id'))).toEqual(['zz_plain']);
    expect([...root.querySelectorAll('g.sa-scene__box--inside')].map((g) => g.getAttribute('data-id'))).toEqual(['zz_outer']);
    expect(document.body.querySelector('.sa-scene__box--changed')).toBeNull();
    const seen: CustomEvent[] = [];
    el.addEventListener('metaspec-select', (e) => seen.push(e as CustomEvent));
    await act(async () => {
      fireEvent.click(root.querySelector('g.sa-scene__box[data-id="zz_plain"]')!);
    });
    expect(seen.map((e) => e.detail)).toEqual([{kind: 'part', id: 'zz_plain'}]);
    await act(async () => {
      el.selected = {kind: 'part', id: 'zz_plain'};
    });
    const picked = root.querySelector('g.sa-scene__box[data-id="zz_plain"]')!;
    expect(picked.classList.contains('sa-scene__box--selected')).toBe(true);
    expect(picked.classList.contains('sa-scene__box--changed')).toBe(true);
  });

  it('vdiff-web:embed: the live layer draws over a changed box as over an unmarked one', () => {
    const legend: LiveLegend = {status: {kind: 'state', values: [{value: 'up', tone: 'ok', word: 'running'}]}};
    const draw = (s: Scene) => {
      const store = ui.createLiveStore({legend, scenes: s});
      const r = render(<ui.GraphView data={s} live={store} interaction="select" onSelect={() => {}} />);
      act(() => {
        store.apply({part_id: 'zz_plain', kind: 'state', value: 'up', at: 1});
      });
      const live = [...r.container.querySelectorAll('g.sa-scene__live[data-part="zz_plain"]')].map((g) => g.outerHTML);
      r.unmount();
      return live;
    };
    const s = marked();
    s.boxes[1].change = 'changed';
    const withChange = draw(s);
    expect(withChange.length).toBe(1);
    expect(withChange.join('')).toContain('sa-live--ok');
    expect(withChange).toEqual(draw(unmarked(s)));
  });

  it('vdiff-web:desc: the desc counts every marked box, edge and badge, those in nested drawings included (D546)', () => {
    const s = marked();
    s.boxes[0].nested!.edges[0].change = 'changed';
    s.boxes[0].nested!.badges = [{...badge('zz_inner', 'zz_sibling', 40, 120), change: 'removed'}];
    const {container} = render(<ui.GraphView data={s} />);
    // Counted whether the nested drawing is shown or not: zz_outer, then zz_inner, its edge and its badge.
    const desc = () => container.querySelector('svg.sa-scene > desc')!.textContent!;
    expect(desc()).toContain('; 4 boxes, edges and badges differ from the other variant');
    expandAll(container);
    expect(desc()).toContain('; 4 boxes, edges and badges differ from the other variant');
    expect(container.querySelectorAll('[data-change]').length).toBe(4);
  });

  it('vdiff-web:stray: a change word outside the four draws as no change on every box, edge, pill and badge, byte for byte (D545)', () => {
    /** Every box, edge and badge of a scene, nested drawings included, given a word GraphView does not know. */
    const stray = (scene: Scene): Scene =>
      JSON.parse(JSON.stringify(scene), (k, v) => (v && typeof v === 'object' && !Array.isArray(v) && 'id' in v && ('x' in v || 'points' in v || 'at' in v) ? {...v, change: 'zz_moved'} : v)) as Scene;
    const all = committed();
    // A direct scene with a finding on an edge draws its pill as a group of its own.
    const direct = JSON.parse(JSON.stringify(all.find(([f]) => f.startsWith('route-direct/'))![1])) as Scene;
    direct.edges[0].findings = [1];
    // A badge in a nested drawing.
    const nestedBadge = unmarked(marked());
    nestedBadge.boxes[0].nested!.badges = [badge('zz_inner', 'zz_sibling', 40, 120)];
    const stubs: [string, Scene][] = [['marked', unmarked(marked())], ['nested badge', nestedBadge], ['direct with a pill', direct]];
    // A committed scene is held to the digest of its markup without change (variant-diff.scenes.sha256),
    // so each is drawn once.
    const sha = (html: string) => createHash('sha256').update(html).digest('hex');
    const held = new Map(
      readFileSync(digests, 'utf8')
        .trim()
        .split('\n')
        .map((l) => [l.slice(66), l.slice(0, 64)] as const),
    );
    const scenes: [string, Scene][] = [...stubs, ...all];
    /** The boxes, edges and badges of a scene, nested drawings included. */
    const elements = (boxes: SceneBox[], edges: SceneEdge[], badges: SceneBadge[] = []): number =>
      boxes.reduce((n, b) => n + (b.nested ? elements(b.nested.boxes, b.nested.edges, b.nested.badges) : 0), boxes.length + edges.length + badges.length);
    let marks = 0;
    let wanted = 0;
    for (const [file, s] of scenes) {
      const odd = stray(s);
      marks += (JSON.stringify(odd).match(/"zz_moved"/g) ?? []).length;
      wanted += elements(s.boxes, s.edges, s.badges);
      const plain = held.get(file);
      if (plain === undefined) expect(markup(odd), file).toBe(markup(s));
      else expect(sha(markup(odd)), file).toBe(plain);
    }
    expect(held.size).toBe(all.length);
    // Every box, edge and badge got the word, and nothing else did.
    expect(marks).toBe(wanted);
    expect(marks).toBeGreaterThan(500);
    const {container} = render(<ui.GraphView data={stray(direct)} />);
    expect(container.querySelectorAll('g.sa-scene__edge[data-id]').length).toBeGreaterThan(direct.edges.length);
    // And for a place drawn later: GraphView reads `change` only through changeOf.
    const source = readFileSync(resolve(process.cwd(), 'src/GraphView.tsx'), 'utf8');
    const reads = source.match(/[\w)\]]\.change\b/g) ?? [];
    const through = source.match(/changeOf\(\w+\.change\)/g) ?? [];
    expect(reads.length).toBeGreaterThan(10);
    expect(through.length).toBe(reads.length);
  });
});
