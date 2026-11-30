/**
 * story:graph-live-state: the embedded graph shows live state per part. A host gives a stream of
 * events `{part_id, kind, value, at}` to a live store; `GraphView` draws a layer of live marks
 * over the boxes from it (D440 to D446). Every case uses a stub legend and a stub event stream, and
 * a stub scene, except `live:covers-nothing`, which reads every committed scene of
 * fixtures/expected. No network.
 */
import {act, cleanup, render} from '@testing-library/react';
import {readdirSync, readFileSync, statSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import {width} from '../src/text.js';
import type {LiveEvent, LiveLegend, LiveStore, Rect, Scene, SceneBadge, SceneBox, SceneMark} from '../src/index.js';

/** Render probes: the strip of a part's live marks is laid out once per render of its marks, the view key once per render of the drawing. */
const probe = vi.hoisted(() => ({strips: [] as string[], drawings: 0}));

vi.mock('../src/live.js', async (original) => {
  const m = await original<typeof import('../src/live.js')>();
  return {
    ...m,
    liveStrip: (...args: Parameters<typeof m.liveStrip>) => {
      probe.strips.push(args[0].id);
      return m.liveStrip(...args);
    },
  };
});

vi.mock('../src/anchor.js', async (original) => {
  const m = await original<typeof import('../src/anchor.js')>();
  return {
    ...m,
    viewKey: (id: string) => {
      probe.drawings += 1;
      return m.viewKey(id);
    },
  };
});

afterEach(() => cleanup());

function box(id: string, x: number, y: number, w: number, h: number, more: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'c1', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w, h, ...more};
}

function scene(layout: string, boxes: SceneBox[], more: Partial<Scene> = {}): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'doc',
    view: {id: 'v', title: 'View', layout, implicit: false},
    width: 640,
    height: 360,
    rows: [],
    boxes,
    edges: [],
    marks: [],
    legend: [],
    ...more,
  };
}

/** A finding mark at a box's top right corner, placed as the layout places it (MARK_INSET 6, MARK_GAP 3). */
function marksOn(b: SceneBox, ns: number[]): SceneMark[] {
  let right = b.x + b.w - 6;
  return ns.map((n) => {
    const w = n < 10 ? 22 : 28;
    const m: SceneMark = {finding: n, rule: 'r', gate: true, subject: b.id, x: right - w / 2, y: b.y, w};
    right -= w + 3;
    return m;
  });
}

function deepFreeze<T>(o: T): T {
  if (o && typeof o === 'object' && !Object.isFrozen(o)) {
    Object.freeze(o);
    for (const v of Object.values(o as Record<string, unknown>)) deepFreeze(v);
  }
  return o;
}

const legend: LiveLegend = {
  status: {
    kind: 'state',
    values: [
      {value: 'up', tone: 'ok', word: 'running'},
      {value: 'boot', tone: 'info', word: 'starting'},
      {value: 'slow', tone: 'warn', word: 'degraded'},
      {value: 'down', tone: 'bad', word: 'stopped'},
      {value: 'off', tone: 'idle', word: 'idle'},
    ],
  },
  counters: [
    {kind: 'errors', word: 'errors'},
    {kind: 'calls', word: 'calls', cap: 999},
  ],
};

/** Three boxes A, X and B in a row. */
function three(): Scene {
  return scene('rows', [box('A', 16, 40, 160, 60), box('X', 200, 40, 160, 60), box('B', 384, 40, 160, 60)]);
}

function live(container: HTMLElement, id: string): Element[] {
  return [...container.querySelectorAll(`g.sa-scene__live[data-part="${id}"]`)];
}

/** The serialized drawing without the live groups of `id`. */
function outside(container: HTMLElement, id: string): string {
  const svg = container.querySelector('svg.sa-scene')!.cloneNode(true) as Element;
  for (const g of svg.querySelectorAll(`g.sa-scene__live[data-part="${id}"]`)) g.replaceChildren();
  for (const g of svg.querySelectorAll(`g.sa-scene__live[data-part="${id}"]`)) g.removeAttribute('class');
  return svg.outerHTML;
}

function svgOf(container: HTMLElement): string {
  return container.querySelector('svg.sa-scene')!.outerHTML;
}

function push(store: ReturnType<typeof ui.createLiveStore>, e: LiveEvent): void {
  act(() => {
    store.apply(e);
  });
}

function rectOf(el: Element): Rect {
  const n = (a: string) => Number(el.getAttribute(a));
  return {x: n('x'), y: n('y'), w: n('width'), h: n('height')};
}

function overlaps(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

describe('live state per part (story:graph-live-state)', () => {
  it('live:only-x: one event for X changes marks inside X live group and nothing else', () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const before = outside(container, 'X');
    const xBefore = live(container, 'X')[0].outerHTML;
    push(store, {part_id: 'X', kind: 'state', value: 'down', at: 1});
    expect(live(container, 'X')[0].outerHTML).not.toBe(xBefore);
    expect(live(container, 'X')[0].getAttribute('class')).toContain('sa-live--bad');
    expect(outside(container, 'X')).toBe(before);
    expect(store.dropped).toBe(0);
  });

  it('live:1s: from apply to the changed DOM takes less than 1000 ms with real timers', async () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const g = live(container, 'X')[0];
    const env = globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean};
    const was = env.IS_REACT_ACT_ENVIRONMENT;
    env.IS_REACT_ACT_ENVIRONMENT = false;
    try {
      const changed = new Promise<number>((resolve) => {
        const seen = new MutationObserver(() => {
          seen.disconnect();
          resolve(performance.now());
        });
        seen.observe(g, {subtree: true, childList: true, attributes: true, characterData: true});
      });
      const t0 = performance.now();
      store.apply({part_id: 'X', kind: 'errors', value: 3, at: 1});
      const t1 = await Promise.race([changed, new Promise<number>((r) => setTimeout(() => r(Infinity), 1500))]);
      expect(t1 - t0).toBeLessThan(1000);
      expect(g.textContent).toContain('errors 3');
    } finally {
      env.IS_REACT_ACT_ENVIRONMENT = was;
    }
  });

  it('live:no-layout: the scene stays the same frozen object and no box moves', () => {
    const data = deepFreeze(three());
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const svg = container.querySelector('svg.sa-scene')!;
    const geometry = () => ({
      viewBox: svg.getAttribute('viewBox'),
      width: svg.getAttribute('width'),
      height: svg.getAttribute('height'),
      bodies: [...svg.querySelectorAll('.sa-scene__body')].map((r) => ['x', 'y', 'width', 'height'].map((a) => r.getAttribute(a)).join(' ')),
    });
    const before = geometry();
    const json = JSON.stringify(data);
    push(store, {part_id: 'X', kind: 'state', value: 'up', at: 1});
    push(store, {part_id: 'X', kind: 'calls', value: 12, at: 2});
    expect(store.scenes[0]).toBe(data);
    expect(JSON.stringify(data)).toBe(json);
    expect(geometry()).toEqual(before);
    expect(() => {
      (data.boxes[1] as {x: number}).x = 0;
    }).toThrow();
  });

  it('live:mutations: a MutationObserver sees mutations only under X live group', async () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const svg = container.querySelector('svg.sa-scene')!;
    const g = live(container, 'X')[0];
    for (const e of [
      {part_id: 'X', kind: 'state', value: 'slow', at: 1},
      {part_id: 'X', kind: 'errors', value: 7, at: 2},
    ]) {
      const records: MutationRecord[] = [];
      const seen = new MutationObserver((rs) => records.push(...rs));
      seen.observe(svg, {subtree: true, childList: true, attributes: true, characterData: true});
      push(store, e);
      records.push(...seen.takeRecords());
      seen.disconnect();
      expect(records.length, `${e.kind}: some mutation`).toBeGreaterThan(0);
      for (const r of records) expect(g.contains(r.target), `${e.kind}: ${r.type} on ${(r.target as Element).nodeName}`).toBe(true);
    }
  });

  it('live:render-count: a second event for X re-renders no other part and not the drawing', () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    probe.strips.length = 0;
    probe.drawings = 0;
    render(<ui.GraphView data={data} live={store} />);
    expect(probe.drawings).toBeGreaterThan(0);
    expect(new Set(probe.strips)).toEqual(new Set(['A', 'X', 'B']));
    push(store, {part_id: 'X', kind: 'state', value: 'up', at: 1});
    probe.strips.length = 0;
    probe.drawings = 0;
    push(store, {part_id: 'X', kind: 'errors', value: 1, at: 2});
    expect(probe.strips.length).toBeGreaterThan(0);
    expect(probe.strips.filter((id) => id !== 'X')).toEqual([]);
    expect(probe.drawings).toBe(0);
  });

  it('live:status: each status value gives the tone class and the word of the legend', () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const tones = ['ok', 'info', 'warn', 'bad', 'idle'];
    legend.status!.values.forEach((v, i) => {
      push(store, {part_id: 'X', kind: 'state', value: v.value, at: 10 + i});
      const g = live(container, 'X')[0];
      const classes = g.getAttribute('class')!.split(' ');
      expect(classes).toContain(`sa-live--${v.tone}`);
      for (const t of tones.filter((t) => t !== v.tone)) expect(classes).not.toContain(`sa-live--${t}`);
      expect(g.querySelector('g.sa-scene__live-status > title')!.textContent).toBe(v.word);
      expect(g.querySelector(':scope > title')!.textContent).toContain(v.word);
    });
  });

  it('live:counter: the latest value by at, an older at changes nothing, above the cap shows 99+', () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const counter = () => live(container, 'X')[0].querySelector('g.sa-scene__live-counter[data-kind="errors"] > text')!.textContent;
    push(store, {part_id: 'X', kind: 'errors', value: 5, at: '2026-11-30T10:00:02Z'});
    expect(counter()).toBe('errors 5');
    const before = svgOf(container);
    push(store, {part_id: 'X', kind: 'errors', value: 3, at: '2026-11-30T10:00:01Z'});
    expect(counter()).toBe('errors 5');
    expect(svgOf(container)).toBe(before);
    expect(store.stale).toBe(1);
    push(store, {part_id: 'X', kind: 'errors', value: 99, at: '2026-11-30T10:00:03Z'});
    expect(counter()).toBe('errors 99');
    push(store, {part_id: 'X', kind: 'errors', value: 100, at: '2026-11-30T10:00:04Z'});
    expect(counter()).toBe('errors 99+');
    expect(store.get('X')!.counters[0].value).toBe(100);
    push(store, {part_id: 'X', kind: 'calls', value: 1000, at: 5});
    expect(live(container, 'X')[0].querySelector('g.sa-scene__live-counter[data-kind="calls"] > text')!.textContent).toBe('calls 999+');
    // The same value again moves the newest `at` on (D441): an event between the two is older.
    push(store, {part_id: 'X', kind: 'calls', value: 1000, at: 9});
    push(store, {part_id: 'X', kind: 'calls', value: 7, at: 7});
    expect(store.get('X')!.counters[1].value).toBe(1000);
    expect(store.stale).toBe(2);
  });

  for (const layout of ['rows', 'nested']) {
    it(`live:fits: the strip stays in its box and clear of finding marks and wrapping badges (${layout})`, () => {
      const host = box('H', 16, 30, 560, 300, {container: layout === 'nested', findings: [1, 2]});
      const x = box('X', 40, 80, 260, 104, layout === 'nested' ? {parent: 'H', findings: [3, 4, 5]} : {findings: [3, 4, 5]});
      const narrow = box('N', 330, 80, 112, 34, {findings: [6, 7, 8, 9]});
      const badges: SceneBadge[] = [0, 1, 2, 3].map((k) => ({
        id: `l${k}`,
        from: 'X',
        to: 'hub',
        label: `badge ${k}`,
        at: {x: 50 + (k % 2) * 92, y: 80 + 32 + Math.floor(k / 2) * 22, w: 88, h: 18},
        findings: [],
        title: `l${k}`,
      }));
      const data = scene(layout, [host, x, narrow], {badges, marks: [...marksOn(host, [1, 2]), ...marksOn(x, [3, 4, 5]), ...marksOn(narrow, [6, 7, 8, 9])]});
      expect(new Set(badges.map((b) => b.at.y)).size, 'the badges wrap').toBe(2);
      const store = ui.createLiveStore({
        legend: {...legend, counters: [...legend.counters!, {kind: 'retries', word: 'retries of a long name'}, {kind: 'queue', word: 'queue'}]},
        scenes: data,
      });
      const {container} = render(<ui.GraphView data={data} live={store} />);
      const avoid = [
        ...data.marks.map((m) => ({x: m.x - m.w / 2, y: m.y - 8, w: m.w, h: 16})),
        ...badges.map((b) => b.at),
      ];
      for (const b of [host, x, narrow]) {
        push(store, {part_id: b.id, kind: 'state', value: 'slow', at: 1});
        for (const k of ['errors', 'calls', 'retries', 'queue']) push(store, {part_id: b.id, kind: k, value: 42, at: 2});
        const g = live(container, b.id)[0];
        const rects = [...g.querySelectorAll('rect')].map(rectOf);
        if (b.id !== 'N') expect(rects.length, `${b.id} draws its strip`).toBeGreaterThan(1);
        for (const r of rects) {
          expect(r.x, `${b.id}: starts inside`).toBeGreaterThanOrEqual(b.x);
          expect(r.x + r.w, `${b.id}: ends inside`).toBeLessThanOrEqual(b.x + b.w);
          for (const a of avoid) expect(overlaps(r, a), `${b.id}: ${JSON.stringify(r)} over ${JSON.stringify(a)}`).toBe(false);
        }
        expect(g.getAttribute('class')).toContain('sa-live--warn');
        expect(g.querySelector(':scope > title')!.textContent).toContain('queue 42');
      }
    });
  }

  it('live:drop: an unknown part, an unknown kind, a ghost box or a part inside a collapsed box changes no mark and is counted', () => {
    const data = scene('rows', [
      box('X', 16, 40, 160, 60),
      box('G', 200, 40, 160, 60, {ghost: true}),
      box('R', 384, 40, 160, 60, {collapsed: {parts: 2, view: 'v/R', findings: []}}),
      box('group:X', 16, 140, 160, 60, {collapsed: {parts: 2, view: 'v/group:X', findings: [], members: ['M1', 'M2']}}),
    ]);
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    expect(live(container, 'G')).toEqual([]);
    expect(live(container, 'R')).toEqual([]);
    const before = svgOf(container);
    const drops: LiveEvent[] = [
      {part_id: 'nowhere', kind: 'state', value: 'up', at: 1},
      {part_id: 'X', kind: 'temperature', value: 1, at: 1},
      {part_id: 'X', kind: 'state', value: 'melting', at: 1},
      {part_id: 'X', kind: 'errors', value: 'many', at: 1},
      {part_id: 'G', kind: 'state', value: 'up', at: 1},
      {part_id: 'R', kind: 'state', value: 'up', at: 1},
      {part_id: 'M1', kind: 'state', value: 'up', at: 1},
    ];
    drops.forEach((e, i) => {
      push(store, e);
      expect(store.dropped, JSON.stringify(e)).toBe(i + 1);
      expect(svgOf(container), JSON.stringify(e)).toBe(before);
    });
    expect(store.get('X')).toBeUndefined();
  });

  it('live:duplicates: an event for a part drawn in 2 boxes updates both and no other box', () => {
    const data = scene('lanes', [box('X', 16, 40, 120, 40), box('A', 16, 120, 120, 40), box('X', 300, 40, 120, 40)]);
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const before = outside(container, 'X');
    push(store, {part_id: 'X', kind: 'state', value: 'up', at: 1});
    const xs = live(container, 'X');
    expect(xs.length).toBe(2);
    for (const g of xs) expect(g.getAttribute('class')).toContain('sa-live--ok');
    expect(live(container, 'A')[0].childNodes.length).toBe(0);
    expect(outside(container, 'X')).toBe(before);
  });

  it('live:quiet: without an event the drawing is the drawing without a store, plus one empty layer', () => {
    const data = three();
    const plain = render(<ui.GraphView data={data} />).container;
    expect(plain.querySelector('.sa-scene__live-layer')).toBeNull();
    const want = plain.innerHTML;
    cleanup();
    const store = ui.createLiveStore({legend, scenes: data});
    const withStore = render(<ui.GraphView data={data} live={store} />).container;
    const layer = withStore.querySelector('.sa-scene__live-layer')!;
    expect(layer.textContent).toBe('');
    expect(live(withStore, 'X').length).toBe(1);
    layer.remove();
    expect(withStore.innerHTML).toBe(want);
  });

  it('a LiveMarks layer draws from a store outside GraphView too, and unsubscribes on unmount', () => {
    const data = three();
    const store = ui.createLiveStore({legend, scenes: data});
    // Counts the subscriptions the layer holds, and the calls into the ones it ended.
    let active = 0;
    let late = 0;
    const counted: LiveStore = Object.create(store, {
      subscribe: {
        value: (id: string, fn: () => void) => {
          active += 1;
          let on = true;
          const end = store.subscribe(id, () => {
            if (!on) late += 1;
            fn();
          });
          return () => {
            on = false;
            active -= 1;
            end();
          };
        },
      },
    });
    const view = render(
      <svg>
        <ui.LiveMarks scene={data} store={counted} />
      </svg>,
    );
    expect(active).toBe(3);
    push(store, {part_id: 'B', kind: 'state', value: 'up', at: 1});
    expect(live(view.container, 'B')[0].getAttribute('class')).toContain('sa-live--ok');
    view.unmount();
    expect(active).toBe(0);
    store.apply({part_id: 'B', kind: 'state', value: 'down', at: 2});
    expect(late).toBe(0);
    expect(store.get('B')!.status!.word).toBe('stopped');
  });

  it('live:at: `at` is a number or an RFC 3339 date-time, ordered to the nanosecond across time zones (D446)', () => {
    const store = ui.createLiveStore({legend, scenes: three()});
    const errors = () => store.get('X')?.counters[0]?.value;
    const take = (value: number, at: number | string) => store.apply({part_id: 'X', kind: 'errors', value, at});
    // Not RFC 3339 date-times, though `Date.parse` reads most of them: each is dropped.
    const bad = [
      '2026-11-30',
      '2026-11-30T10:00Z',
      '2026-11-30T10:00:00',
      '2026-11-30 10:00:00Z',
      'Mon, 30 Nov 2026 10:00:00 GMT',
      '2026-11-30T10:00:00.Z',
      '2026-13-01T10:00:00Z',
      '2026-02-29T10:00:00Z',
      '2026-11-31T10:00:00Z',
      '2026-11-30T24:00:00Z',
      '2026-11-30T10:60:00Z',
      '2026-11-30T10:00:61Z',
      '2026-11-30T10:00:00+24:00',
      '2026-11-30T10:00:00+0100',
      '+002026-11-30T10:00:00Z',
      ' 2026-11-30T10:00:00Z',
      '1',
    ];
    for (const at of bad) expect(take(1, at), at).toBe(false);
    expect(store.dropped).toBe(bad.length);
    expect(errors()).toBeUndefined();
    // Taken, and ordered: a later instant wins whatever its zone and its digits.
    expect(take(1, '2026-11-30T10:00:00.000000001Z')).toBe(true);
    expect(take(2, '2026-11-30T11:00:00.000000002+01:00')).toBe(true);
    expect(take(9, '2026-11-30T09:00:00.000000001-01:00')).toBe(false);
    expect(store.stale).toBe(1);
    expect(take(3, '2026-11-30t10:00:00.1z')).toBe(true);
    expect(take(9, '2026-11-30T10:00:00.099999999999Z')).toBe(false);
    expect(take(4, '2028-02-29T00:00:00Z')).toBe(true);
    expect(take(5, '2028-02-29T23:59:60Z')).toBe(true);
    expect(errors()).toBe(5);
    expect(store.stale).toBe(2);
    expect(store.dropped).toBe(bad.length);
  });

  it('live:place: the strip takes the top border from the left, then further right, then the bottom border, else none and counted', () => {
    const b = box('X', 40, 100, 200, 60);
    // A finding mark at the left of the top border, one over the rest of it, one over the bottom border.
    const left: SceneMark = {finding: 1, rule: 'r', gate: true, subject: 'X', x: 60, y: 100, w: 22};
    const top: SceneMark = {finding: 2, rule: 'r', gate: true, subject: 'X', x: 140, y: 100, w: 180};
    const bottom: SceneMark = {finding: 3, rule: 'r', gate: true, subject: 'X', x: 140, y: 160, w: 180};
    const cases: {marks: SceneMark[]; want: 'left' | 'right' | 'bottom' | 'none'}[] = [
      {marks: [], want: 'left'},
      {marks: [left], want: 'right'},
      {marks: [top], want: 'bottom'},
      {marks: [top, bottom], want: 'none'},
    ];
    for (const {marks, want} of cases) {
      const data = scene('rows', [b], {marks});
      const store = ui.createLiveStore({legend, scenes: data});
      const view = render(<ui.GraphView data={data} live={store} />);
      push(store, {part_id: 'X', kind: 'state', value: 'down', at: 1});
      push(store, {part_id: 'X', kind: 'errors', value: 4, at: 1});
      const g = live(view.container, 'X')[0];
      const rects = [...g.querySelectorAll('rect')].map(rectOf);
      expect(g.getAttribute('class')).toContain('sa-live--bad');
      expect(g.querySelector(':scope > title')!.textContent).toBe('stopped; errors 4');
      if (want === 'none') {
        expect(rects, want).toEqual([]);
        expect(g.getAttribute('class')).toContain('sa-scene__live--unplaced');
        expect(store.unplaced).toBe(1);
      } else {
        expect(rects.length, want).toBe(2);
        expect(g.getAttribute('class')).not.toContain('sa-scene__live--unplaced');
        expect(store.unplaced).toBe(0);
        const y = want === 'bottom' ? b.y + b.h - 7 : b.y - 7;
        for (const r of rects) expect(r.y, want).toBe(y);
        if (want === 'left') expect(rects[0].x).toBe(b.x + 10);
        if (want === 'right') expect(rects[0].x).toBeGreaterThanOrEqual(left.x + left.w / 2 + 3);
      }
      view.unmount();
      expect(store.unplaced, `${want}: after unmount`).toBe(0);
    }
  });
});

const fixtures = resolve(process.cwd(), '../../fixtures/expected');

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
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

/** The text a box draws, as `GraphView` draws it: 13 px bold label, or 11 px for a child without lines. */
function labelRect(b: SceneBox): Rect {
  const child = b.parent !== undefined && b.lines.length === 0;
  const size = child ? 11 : 13;
  const x = child ? b.x + 8 : b.x + 10 + (b.icon ? 22 : 0);
  const base = child ? b.y + 16 : b.y + 23;
  return {x, y: base - size * 0.8, w: width(b.label, size, !child), h: size * 1.05};
}

/**
 * Points every half pixel along an edge's line as `GraphView` draws it: a `rows` step between two x is
 * a cubic curve, and a direct arc (an edge of two points with a `bend`) a cubic with both control
 * points at its bend.
 */
function along(scene: Scene, e: Scene['edges'][number]): [number, number][] {
  const out: [number, number][] = [];
  const arc = e.weight !== undefined && e.points.length === 2 ? e.bend : undefined;
  for (let k = 0; k + 1 < e.points.length; k++) {
    const [a, p] = [e.points[k], e.points[k + 1]];
    const bend = arc !== undefined || ((scene.view.layout === 'rows' || e.weight !== undefined) && Math.abs(a[0] - p[0]) >= 0.05);
    const my = arc ?? (a[1] + p[1]) / 2;
    const n = Math.ceil((Math.abs(p[0] - a[0]) + Math.abs(my - a[1]) + Math.abs(p[1] - my)) * 2) + 1;
    for (let i = 0; i <= n; i++) {
      const t = i / n;
      const u = 1 - t;
      out.push(
        bend
          ? [u ** 3 * a[0] + 3 * u ** 2 * t * a[0] + 3 * u * t ** 2 * p[0] + t ** 3 * p[0], u ** 3 * a[1] + 3 * u ** 2 * t * my + 3 * u * t ** 2 * my + t ** 3 * p[1]]
          : [a[0] + (p[0] - a[0]) * t, a[1] + (p[1] - a[1]) * t],
      );
    }
  }
  return out;
}

/**
 * The rectangle around the arrowhead the marker draws at an edge's end (refX 9 of 10, 7 stroke widths;
 * 10 px in user units on a direct scene, where an arc meets its box vertically from its bend).
 */
function arrowhead(scene: Scene, e: Scene['edges'][number]): Rect {
  const p = e.points[e.points.length - 1];
  const a = e.points[e.points.length - 2];
  const direct = scene.edges.some((x) => x.weight !== undefined);
  const arc = e.weight !== undefined && e.points.length === 2 ? e.bend : undefined;
  let dx = p[0] - a[0];
  let dy = p[1] - a[1];
  if (arc !== undefined && p[1] !== arc) {
    dx = 0;
    dy = Math.sign(p[1] - arc);
  } else if ((scene.view.layout === 'rows' || e.weight !== undefined) && Math.abs(dx) >= 0.05) {
    dx = 0;
    dy = Math.sign(dy);
  }
  const n = Math.hypot(dx, dy) || 1;
  const s = direct ? 1 : 0.7 * (e.findings.length > 0 ? 2.4 : 1.4);
  const [ux, uy] = [dx / n, dy / n];
  const pts = [
    [p[0] + ux * s, p[1] + uy * s],
    [p[0] - ux * 9 * s - uy * 5 * s, p[1] - uy * 9 * s + ux * 5 * s],
    [p[0] - ux * 9 * s + uy * 5 * s, p[1] - uy * 9 * s - ux * 5 * s],
  ];
  const xs = pts.map((q) => q[0]);
  const ys = pts.map((q) => q[1]);
  return {x: Math.min(...xs), y: Math.min(...ys), w: Math.max(...xs) - Math.min(...xs), h: Math.max(...ys) - Math.min(...ys)};
}

describe('live state over the committed scenes (story:graph-live-state, D445)', () => {
  it('live:covers-nothing: with a status and a counter on every part, no strip covers an arrowhead, an edge line, a label pill, a finding mark, a badge or a section or band title', () => {
    const all: Scene[] = [];
    for (const f of walk(fixtures).filter((p) => p.endsWith('.json'))) scenesIn(JSON.parse(readFileSync(f, 'utf8')), all);
    const seen = new Set<string>();
    const scenes = all.filter((s) => {
      const k = JSON.stringify(s);
      return !s.matrix && !seen.has(k) && (seen.add(k), true);
    });
    expect(scenes.length, 'committed drawings').toBeGreaterThan(100);
    const kinds = new Map<string, number>();
    const overlaps_: string[] = [];
    let boxes = 0;
    let drawn = 0;
    let unplaced = 0;
    const miscounted: string[] = [];
    for (const s of scenes) {
      const store = ui.createLiveStore({legend, scenes: s});
      for (const b of s.boxes.filter(ui.livePart)) {
        store.apply({part_id: b.id, kind: 'state', value: 'slow', at: 1});
        store.apply({part_id: b.id, kind: 'errors', value: 42, at: 1});
      }
      const parents = new Set(s.boxes.map((b) => b.parent).filter((p) => p !== undefined));
      const avoid: [string, string, Rect][] = [
        ...s.edges.map((e): [string, string, Rect] => ['arrowhead', `arrowhead of ${e.id}`, arrowhead(s, e)]),
        ...s.edges.map((e): [string, string, Rect] => ['label pill', `label pill of ${e.id}`, e.label_at]),
        ...s.marks.map((m): [string, string, Rect] => ['finding mark', `finding mark ${m.finding} on ${m.subject}`, {x: m.x - m.w / 2, y: m.y - 8, w: m.w, h: 16}]),
        ...(s.badges ?? []).map((h): [string, string, Rect] => ['badge', `badge ${h.id}`, h.at]),
        ...s.boxes.filter((b) => parents.has(b.id)).map((b): [string, string, Rect] => ['section title', `section title of ${b.id}`, labelRect(b)]),
        ...s.rows.map((r): [string, string, Rect] => ['band title', `band title ${r.title}`, {x: 12, y: r.y + 16 - 11 * 0.8, w: width(r.title, 11, true), h: 11 * 1.05}]),
      ];
      const lines = s.edges.map((e) => along(s, e));
      const {container, unmount} = render(
        <svg>
          <ui.LiveMarks scene={s} store={store} />
        </svg>,
      );
      let none = 0;
      for (const [i, b] of s.boxes.entries()) {
        if (!ui.livePart(b)) continue;
        boxes += 1;
        const g = container.querySelectorAll('g.sa-scene__live')[s.boxes.slice(0, i).filter(ui.livePart).length];
        expect(g.getAttribute('data-part')).toBe(b.id);
        const rects = [...g.querySelectorAll('rect')].map(rectOf);
        if (rects.length > 0) drawn += 1;
        else none += 1;
        for (const r of rects) {
          if (r.x < b.x || r.x + r.w > b.x + b.w) overlaps_.push(`${s.document} ${s.view.id} ${b.id}: ${JSON.stringify(r)} outside its box`);
          for (const [k, e] of s.edges.entries()) {
            const under = lines[k].find(([x, y]) => x > r.x && x < r.x + r.w && y > r.y && y < r.y + r.h);
            if (under) {
              kinds.set('edge line', (kinds.get('edge line') ?? 0) + 1);
              overlaps_.push(`${s.document} ${s.view.id} ${b.id}: ${JSON.stringify(r)} over the line of ${e.id} at ${under.join(',')}`);
            }
          }
          for (const [kind, what, a] of avoid) {
            if (overlaps(r, a)) {
              kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
              overlaps_.push(`${s.document} ${s.view.id} ${b.id}: ${JSON.stringify(r)} over ${what} ${JSON.stringify(a)}`);
            }
          }
        }
      }
      if (store.unplaced !== none) miscounted.push(`${s.document} ${s.view.id}: unplaced ${store.unplaced}, boxes without a strip ${none}`);
      unplaced += none;
      unmount();
    }
    const summary = `${scenes.length} scenes, ${boxes} boxes, ${drawn} with a strip, ${unplaced} without; overlaps by kind ${JSON.stringify(Object.fromEntries(kinds))}`;
    console.log(`live:covers-nothing: ${summary}`);
    expect(overlaps_, summary).toEqual([]);
    expect(miscounted, summary).toEqual([]);
    expect(drawn, summary).toBeGreaterThan(boxes * 0.9);
  });
});
