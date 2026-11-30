/**
 * Adversary cases of story:inactive-nested (D600 to D608): nested drawings reopened after a change
 * of `inactive`, a nested id equal to the nesting part's own, a toggle inside a nested drawing
 * (D539), the contrast numbers D602 states, and the element's `inactive` input: precedence of the
 * attribute and the property, malformed JSON text, a switch, an input set before the scene.
 * Hand-written scenes of invented words; no network.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {GraphSwitchData, Scene, SceneBox, SceneEdge, SceneNested} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  cleanup();
  await act(async () => {
    document.body.replaceChildren();
  });
});

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'c1', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 80, h: 40, ...extra};
}

function edge(id: string, from: string, to: string): SceneEdge {
  return {id, from, to, label: id, points: [[40, 40], [40, 100]], label_at: {x: 20, y: 60, w: 40, h: 18}, findings: [], title: id};
}

function room(x: number, y: number, boxes: SceneBox[], edges: SceneEdge[]): SceneNested {
  return {x, y, w: 300, h: 160, digest: 'sha256:zz', document: 'inner.yaml', view: 'inner', layout: 'nested', boxes, edges};
}

function scene(boxes: SceneBox[], edges: SceneEdge[], id = 'zz_v'): Scene {
  return {format: 'metaspec-scene/1', document: 'zz/doc.yaml', view: {id, title: id, layout: 'rows', implicit: false}, width: 640, height: 360, rows: [], boxes, edges, marks: [], legend: []};
}

/** A, and P, which nests zz_n2, zz_n1 and a box named P itself; zz_n1 (second in the list) nests zz_m1. */
function nest(id = 'zz_v'): Scene {
  const inner = room(240, 90, [box('zz_m1', 250, 100)], []);
  const mid = room(210, 50, [box('zz_n2', 220, 60), box('zz_n1', 320, 60, {w: 200, h: 120, nested: inner}), box('P', 430, 140)], [edge('zz_n1->zz_n2', 'zz_n1', 'zz_n2'), edge('zz_n1->P', 'zz_n1', 'P')]);
  return scene([box('A', 20, 0), box('P', 200, 40, {w: 420, h: 260, nested: mid})], [edge('A->P', 'A', 'P')], id);
}

function nestedDepth(e: Element): number {
  let n = 0;
  for (let p = e.parentElement; p; p = p.parentElement) if (p.classList.contains('sa-scene__nested')) n += 1;
  return n;
}

function expander(root: ParentNode, id: string, depth = 0): Element {
  const b = [...root.querySelectorAll(`[role="button"].sa-scene__expand[data-id="${id}"]`)].find((e) => nestedDepth(e) === depth);
  if (!b) throw new Error(`no expand button of ${id} at depth ${depth}`);
  return b;
}

/** The ids of the dimmed groups of `kind` at nesting depth `depth`. */
function dimmedAt(root: ParentNode, kind: 'box' | 'edge', depth: number): string[] {
  return [...root.querySelectorAll(`g.sa-scene__${kind}.sa-scene__${kind}--inactive`)].filter((g) => nestedDepth(g) === depth).map((g) => g.getAttribute('data-id') ?? '');
}

describe('adversary: nested drawings (story:inactive-nested)', () => {
  it('adv:reopen: a nested drawing closed, then reopened after inactive changed, dims by the new list only', () => {
    const data = nest();
    const {container, rerender} = render(<ui.GraphView data={data} inactive={['zz_n2']} />);
    fireEvent.click(expander(container, 'P'));
    expect(dimmedAt(container, 'box', 1)).toEqual(['zz_n2']);
    fireEvent.click(expander(container, 'P'));
    expect(container.querySelector('.sa-scene__nested')).toBeNull();
    act(() => rerender(<ui.GraphView data={data} inactive={['zz_m1', 'zz_n1']} />));
    fireEvent.click(expander(container, 'P'));
    expect(dimmedAt(container, 'box', 1)).toEqual(['zz_n1']);
    expect(dimmedAt(container, 'edge', 1)).toEqual(['zz_n1->zz_n2', 'zz_n1->P']);
    // zz_n1 is the second box of P's document and its first nesting one: its button is dimmed.
    expect(expander(container, 'zz_n1', 1).getAttribute('data-inactive')).toBe('true');
    fireEvent.click(expander(container, 'zz_n1', 1));
    expect(dimmedAt(container, 'box', 2)).toEqual(['zz_m1']);
    act(() => rerender(<ui.GraphView data={data} inactive={undefined} />));
    expect(container.querySelector('[data-inactive], [class*="--inactive"]')).toBeNull();
    expect(container.innerHTML).not.toContain('inactive');
  });

  it('adv:own-id: the nesting part named, its own id inside its document dims there too, and nothing else of the open drawing (D600, D601)', () => {
    const {container} = render(<ui.GraphView data={nest()} inactive={['P']} />);
    fireEvent.click(expander(container, 'P'));
    expect(dimmedAt(container, 'box', 0)).toEqual(['P']);
    expect(dimmedAt(container, 'box', 1)).toEqual(['P']);
    expect(dimmedAt(container, 'edge', 1)).toEqual(['zz_n1->P']);
    expect(expander(container, 'P').classList.contains('sa-scene__expand--inactive')).toBe(true);
    expect(expander(container, 'zz_n1', 1).classList.contains('sa-scene__expand--inactive')).toBe(false);
  });

  it('adv:toggle-writes: a toggle inside an open nested drawing writes only the class, data-inactive and title of the groups at that part (D539)', async () => {
    const data = nest();
    const {container, rerender} = render(<ui.GraphView data={data} inactive={[]} />);
    fireEvent.click(expander(container, 'P'));
    fireEvent.click(expander(container, 'zz_n1', 1));
    const writes: string[] = [];
    const seen = new MutationObserver((records) => {
      for (const r of records) {
        const g = (r.target.nodeType === 1 ? (r.target as Element) : r.target.parentElement)!.closest('g[data-id]');
        writes.push(`${r.type}:${r.attributeName ?? ''}:${g?.getAttribute('data-id') ?? '?'}`);
      }
    });
    seen.observe(container, {subtree: true, attributes: true, childList: true, characterData: true});
    act(() => rerender(<ui.GraphView data={data} inactive={['zz_n2']} />));
    await Promise.resolve();
    const at = new Set(writes.map((w) => w.split(':').at(-1)));
    expect([...at].sort()).toEqual(['zz_n1->zz_n2', 'zz_n2']);
    writes.length = 0;
    act(() => rerender(<ui.GraphView data={data} inactive={['zz_n2']} />));
    await Promise.resolve();
    seen.disconnect();
    expect(writes).toEqual([]);
  });

  it('adv:contrast: the sign of a dimmed expand button keeps the least ratios D602 states, 6.57:1 light and 7.82:1 dark', () => {
    type Rgb = [number, number, number];
    const hex = (s: string): Rgb => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16)) as Rgb;
    const over = (c: Rgb, under: Rgb, a: number): Rgb => c.map((v, i) => a * v + (1 - a) * under[i]) as Rgb;
    const lum = (c: Rgb) => {
      const f = c.map((v) => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
      return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2];
    };
    const ratio = (p: Rgb, q: Rgb) => (Math.max(lum(p), lum(q)) + 0.05) / (Math.min(lum(p), lum(q)) + 0.05);
    const a = 0.7;
    const palette = readFileSync(resolve(process.cwd(), 'src/palette.css'), 'utf8');
    const vars = (body: string) => Object.fromEntries([...body.matchAll(/--sa-([a-z-]+):(#[0-9a-f]{6})/g)].map((m) => [m[1], hex(m[2])]));
    const least: Record<string, number> = {};
    for (const [theme, page, dark] of [
      ['light', vars(/:root\{([^}]*)\}/.exec(palette)![1]), false],
      ['dark', vars(/html\[data-theme='dark'\]\{([^}]*)\}/.exec(palette)![1]), true],
    ] as const) {
      const fills = [...palette.matchAll(/^(html\[data-theme='dark'\] )?\.sa-c-([a-z0-9]+)\{--sa-fill:(#[0-9a-f]{6})/gm)].filter((m) => Boolean(m[1]) === dark).map((m) => over(hex(m[3]), page.bg, a));
      least[theme] = Math.min(...[...fills, page.band, page.bg].map((under) => ratio(over(page.fg, under, a), over(page.bg, under, a))));
    }
    expect(least.light).toBeCloseTo(6.57, 2);
    expect(least.dark).toBeCloseTo(7.82, 2);
  });
});

function watch(el: EventTarget): {reasons: string[]; stop: () => void} {
  const reasons: string[] = [];
  const on = (e: Event) => reasons.push((e as CustomEvent<{reason: string}>).detail.reason);
  el.addEventListener('metaspec-error', on);
  return {reasons, stop: () => el.removeEventListener('metaspec-error', on)};
}

const dimmed = (el: Element) => [...el.shadowRoot!.querySelectorAll('g.sa-scene__box--inactive')].map((g) => g.getAttribute('data-id'));

describe('adversary: <metaspec-graph> inactive (story:inactive-nested, D604, D605, D607, D608)', () => {
  it('adv:attr-after-prop: the attribute written again with the text it had, after a property write, changes nothing (D607)', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = nest();
      el.setAttribute('inactive', '["A"]');
      document.body.append(el);
    });
    expect(dimmed(el)).toEqual(['A']);
    await act(async () => {
      el.inactive = ['P'];
    });
    expect(dimmed(el)).toEqual(['P']);
    await act(async () => {
      el.setAttribute('inactive', '["A"]');
    });
    expect(el.inactive).toEqual(['P']);
    expect(dimmed(el)).toEqual(['P']);
  });

  it('adv:attr-after-prop-every: for every input with an attribute, the same text written again after a property write changes nothing; a new text is read (D607)', async () => {
    const shown = (s: unknown) => (s as Scene).view.id;
    const rows: {name: string; text: string; again: string; set: (el: MetaspecGraph) => void; read: (el: MetaspecGraph) => unknown; prop: unknown; attr: unknown}[] = [
      {name: 'scene', text: JSON.stringify(nest('zz_a')), again: JSON.stringify(nest('zz_c')), set: (el) => (el.scene = nest('zz_b')), read: (el) => shown(el.scene), prop: 'zz_b', attr: 'zz_c'},
      {name: 'presentation', text: '{"blocks":{},"groups":[],"icons":{},"vocabulary":{"zz_a":"a"}}', again: '{"blocks":{},"groups":[],"icons":{},"vocabulary":{"zz_c":"c"}}', set: (el) => (el.presentation = {blocks: {}, groups: [], icons: {}, vocabulary: {zz_b: 'b'}}), read: (el) => Object.keys(el.presentation!.vocabulary ?? {}), prop: ['zz_b'], attr: ['zz_c']},
      {name: 'selected', text: '{"kind":"part","id":"A"}', again: '{"kind":"part","id":"zz_c"}', set: (el) => (el.selected = {kind: 'part', id: 'P'}), read: (el) => el.selected, prop: {kind: 'part', id: 'P'}, attr: {kind: 'part', id: 'zz_c'}},
      {name: 'inactive', text: '["A"]', again: '["zz_c"]', set: (el) => (el.inactive = ['P']), read: (el) => el.inactive, prop: ['P'], attr: ['zz_c']},
      {name: 'follow', text: '', again: 'x', set: (el) => (el.follow = false), read: (el) => el.follow, prop: false, attr: true},
      {name: 'min-label-px', text: '8', again: '9', set: (el) => (el.minLabelPx = 20), read: (el) => el.minLabelPx, prop: 20, attr: 9},
    ];
    for (const r of rows) {
      const el = document.createElement('metaspec-graph') as MetaspecGraph;
      await act(async () => {
        if (r.name !== 'scene') el.scene = nest();
        el.setAttribute(r.name, r.text);
        document.body.append(el);
      });
      await act(async () => r.set(el));
      await act(async () => el.setAttribute(r.name, r.text));
      expect(r.read(el), r.name).toEqual(r.prop);
      await act(async () => el.setAttribute(r.name, r.again));
      expect(r.read(el), r.name).toEqual(r.attr);
      await act(async () => el.remove());
    }
  });

  it('adv:malformed: each malformed JSON text is metaspec-error with an inactive reason, dims nothing and keeps the scene drawn; the last good one dims again', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = nest();
      document.body.append(el);
    });
    const w = watch(el);
    const bad = ['', ' ', '["A",]', '"A"', '[["A"]]', '{"0":"A","length":1}', 'true', '[null]', '["A"] x', 'null', '[1, "A"]'];
    for (const text of bad) {
      await act(async () => {
        el.setAttribute('inactive', '["A"]');
      });
      expect(dimmed(el), text).toEqual(['A']);
      await act(async () => {
        el.setAttribute('inactive', text);
      });
      expect(el.shadowRoot!.querySelectorAll('svg.sa-scene').length, text).toBe(1);
      expect(dimmed(el), text).toEqual([]);
      expect(el.inactive, text).toBeUndefined();
    }
    expect(w.reasons.length).toBe(bad.length);
    for (const r of w.reasons) expect(r).toMatch(/^inactive /);
    await act(async () => {
      el.removeAttribute('inactive');
    });
    expect(w.reasons.length).toBe(bad.length);
    expect(el.shadowRoot!.querySelector('[data-inactive]')).toBeNull();
    w.stop();
  });

  it('adv:before-scene: inactive set before any scene, and kept through a refused scene, dims once a scene is drawn', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.inactive = ['A'];
      document.body.append(el);
    });
    await act(async () => {
      el.setAttribute('scene', '{"format": 1}');
    });
    expect(el.shadowRoot!.querySelectorAll('svg.sa-scene').length).toBe(0);
    await act(async () => {
      el.scene = nest();
    });
    expect(dimmed(el)).toEqual(['A']);
  });

  it('adv:switch-nested: in a view with its edges view, inactive reaches the view switched to and its nested drawing, by click on a dimmed button in select mode', async () => {
    const data: GraphSwitchData = {views: [nest('zz_v'), nest('zz_v/edges')]};
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = data;
      el.inactive = ['P', 'zz_n2'];
      document.body.append(el);
    });
    const root = el.shadowRoot!;
    await act(async () => {
      fireEvent.click(root.querySelectorAll('.sa-switch__choice')[1]);
    });
    expect(dimmed(el)).toEqual(['P']);
    const p = expander(root, 'P');
    expect(p.getAttribute('class')).toBe('sa-scene__expand sa-scene__expand--inactive');
    await act(async () => {
      fireEvent.keyDown(p, {key: 'Enter'});
    });
    expect(p.getAttribute('aria-expanded')).toBe('true');
    expect(dimmedAt(root, 'box', 1)).toEqual(['zz_n2', 'P']);
  });

  it('adv:upgrade-both: an attribute in the markup and a property set after it, both before the upgrade: the property, the later write, is taken (D605)', async () => {
    const other = document.implementation.createHTMLDocument('');
    const el = other.createElement('metaspec-graph') as unknown as {scene?: Scene; inactive?: string[]} & Element;
    el.setAttribute('inactive', '["A"]');
    el.scene = nest();
    el.inactive = ['P'];
    await act(async () => {
      document.body.append(document.adoptNode(el));
    });
    expect(dimmed(el)).toEqual(['P']);
  });

  it('adv:upgrade-both-selected: selected in the markup and as a property, both before the upgrade: the property is taken (D608)', async () => {
    const other = document.implementation.createHTMLDocument('');
    const el = other.createElement('metaspec-graph') as unknown as {scene?: Scene; selected?: unknown} & Element;
    el.setAttribute('selected', '{"kind":"part","id":"A"}');
    el.scene = nest();
    el.selected = {kind: 'part', id: 'P'};
    await act(async () => {
      document.body.append(document.adoptNode(el));
    });
    expect(el.selected).toEqual({kind: 'part', id: 'P'});
    const picked = [...el.shadowRoot!.querySelectorAll('g.sa-scene__box--selected')].map((g) => g.getAttribute('data-id'));
    expect(picked).toEqual(['P']);
  });

  it('adv:upgrade-both-every: every other input of the upgrade loop, in the markup and as a property before the upgrade: the property is taken (D608)', async () => {
    type Loose = Element & Record<string, unknown>;
    const rows: {attr: string; text: string; key: string; value: unknown; read: (el: Loose) => unknown; want: unknown}[] = [
      {attr: 'scene', text: JSON.stringify(nest('zz_a')), key: 'scene', value: nest('zz_b'), read: (el) => (el.scene as Scene).view.id, want: 'zz_b'},
      {attr: 'presentation', text: '{"blocks":{},"groups":[],"icons":{},"vocabulary":{"zz_a":"a"}}', key: 'presentation', value: {blocks: {}, groups: [], icons: {}, vocabulary: {zz_b: 'b'}}, read: (el) => Object.keys((el.presentation as {vocabulary: object}).vocabulary), want: ['zz_b']},
      {attr: 'follow', text: '', key: 'follow', value: false, read: (el) => el.follow, want: false},
      {attr: 'min-label-px', text: '8', key: 'minLabelPx', value: 20, read: (el) => el.minLabelPx, want: 20},
      {attr: 'theme', text: 'dark', key: 'theme', value: 'light', read: (el) => el.theme, want: 'light'},
    ];
    for (const r of rows) {
      const other = document.implementation.createHTMLDocument('');
      const el = other.createElement('metaspec-graph') as unknown as Loose;
      el.setAttribute(r.attr, r.text);
      if (r.key !== 'scene') el.scene = nest();
      el[r.key] = r.value;
      await act(async () => {
        document.body.append(document.adoptNode(el));
      });
      expect(r.read(el), r.attr).toEqual(r.want);
      expect(Object.prototype.hasOwnProperty.call(el, r.key), r.attr).toBe(false);
      await act(async () => el.remove());
    }
  });
});

describe('adversary: stops and follow on a dimmed expand button', () => {
  /** 16 boxes in a row; the sixth, P, nests a document of two boxes. */
  function wide(): Scene {
    const boxes = Array.from({length: 16}, (_, i) => box(`zz_p${i}`, (i % 8) * 100, Math.floor(i / 8) * 300));
    boxes[5] = box('P', 500, 0, {w: 90, h: 260, nested: room(505, 20, [box('zz_q1', 510, 30), box('zz_q2', 510, 120)], [edge('zz_q1->zz_q2', 'zz_q1', 'zz_q2')])});
    return scene(boxes, [edge('zz_p4->P', 'zz_p4', 'P')]);
  }
  const keep = (e: Element) =>
    e
      .getAttributeNames()
      .filter((a) => a !== 'class' && a !== 'data-inactive')
      .map((a) => `${a}=${e.getAttribute(a)}`)
      .sort();

  it('adv:roving: in select mode with more than 12 stops, a dimmed button keeps every attribute of its stop, is reached by the arrows and opens by Enter', () => {
    const data = wide();
    const plain = render(<ui.GraphView data={data} interaction="select" inactive={[]} />);
    const before = keep(expander(plain.container, 'P'));
    expect(before.some((a) => a.startsWith('tabindex='))).toBe(true);
    plain.unmount();
    const {container} = render(<ui.GraphView data={data} interaction="select" inactive={['P']} />);
    const p = expander(container, 'P') as HTMLElement;
    expect(p.getAttribute('data-inactive')).toBe('true');
    expect(keep(p)).toEqual(before);
    const left = container.querySelector('g.sa-scene__box[data-id="zz_p4"]') as HTMLElement;
    act(() => left.focus());
    let hops = 0;
    while (document.activeElement !== p && hops < 6) {
      fireEvent.keyDown(document.activeElement!, {key: 'ArrowRight'});
      hops += 1;
    }
    expect(document.activeElement).toBe(p);
    expect(p.getAttribute('tabindex')).toBe('0');
    fireEvent.keyDown(p, {key: 'Enter'});
    expect(p.getAttribute('aria-expanded')).toBe('true');
  });

  it('adv:follow: follow and inactive together: the followed part dims its far parts, inactive its own; a nested drawing follows inactive alone', () => {
    const data = wide();
    const sel = [{kind: 'part' as const, id: 'zz_p4'}];
    const {container} = render(<ui.GraphView data={data} interaction="select" onSelect={() => {}} selected={sel} follow inactive={['P', 'zz_q2']} />);
    const pBox = container.querySelector('g.sa-scene__box[data-id="P"]')!;
    expect(pBox.classList.contains('sa-scene__box--inactive')).toBe(true);
    expect(pBox.classList.contains('sa-scene__box--dim')).toBe(false);
    expect(container.querySelector('g.sa-scene__box[data-id="zz_p0"]')!.classList.contains('sa-scene__box--dim')).toBe(true);
    fireEvent.click(expander(container, 'P'));
    expect(dimmedAt(container, 'box', 1)).toEqual(['zz_q2']);
    expect(dimmedAt(container, 'edge', 1)).toEqual(['zz_q1->zz_q2']);
    expect(container.querySelector('.sa-scene__nested [class*="--dim"]')).toBeNull();
  });
});
