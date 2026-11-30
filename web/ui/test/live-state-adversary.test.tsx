/**
 * Adversary cases of story:graph-live-state (D440 to D444). The geometry cases read committed
 * scenes of fixtures/expected, the store cases use a stub scene, a stub legend and stub events.
 */
import {act, cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import {width} from '../src/text.js';
import type {LiveLegend, LiveStore, Rect, Scene, SceneBox} from '../src/index.js';

const fixtures = resolve(process.cwd(), '../../fixtures/expected');

afterEach(() => cleanup());

const legend: LiveLegend = {
  status: {kind: 'state', values: [{value: 'slow', tone: 'warn', word: 'degraded'}, {value: 'up', tone: 'ok', word: 'running'}]},
  counters: [{kind: 'errors', word: 'errors'}],
};

function sceneOf(path: string): Scene {
  return JSON.parse(readFileSync(join(fixtures, path), 'utf8')) as Scene;
}

function box(id: string, x: number, more: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'c1', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y: 40, w: 160, h: 60, ...more};
}

function stub(boxes: SceneBox[]): Scene {
  return {format: 'metaspec-scene/1', document: 'doc', view: {id: 'v', title: 'View', layout: 'rows', implicit: false}, width: 640, height: 360, rows: [], boxes, edges: [], marks: [], legend: []};
}

function liveRects(container: HTMLElement, id: string): Rect[] {
  return [...container.querySelectorAll(`g.sa-scene__live[data-part="${id}"] rect`)].map((el) => {
    const n = (a: string) => Number(el.getAttribute(a));
    return {x: n('x'), y: n('y'), w: n('width'), h: n('height')};
  });
}

function feed(store: LiveStore, id: string): void {
  act(() => {
    store.apply({part_id: id, kind: 'state', value: 'slow', at: 1});
    store.apply({part_id: id, kind: 'errors', value: 42, at: 1});
  });
}

function overlaps(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

/**
 * A stub direct scene (`route: direct`, D360 to D367): two boxes in a row and an arc between them
 * under the row, of `weight` links, whose lowest point is at `low`; below it a third box, whose top
 * border the arc passes over.
 */
function directStub(weight: number, low: number): Scene {
  // A cubic from y 100 to y 100 with both control points at `bend` is lowest at 100 / 4 + 3 * bend / 4.
  const bend = ((low - 25) * 4) / 3;
  const edge = {id: 'zz_a->zz_b', from: 'zz_a', to: 'zz_b', label: 'zz_link', points: [[150, 100], [410, 100]] as [number, number][], label_at: {x: 250, y: 120, w: 60, h: 18}, findings: [], title: 'zz_link', weight, bend};
  return {...stub([box('zz_a', 16), box('zz_b', 384), box('zz_low', 200, {y: 160})]), height: 300, edges: [edge]};
}

/** The drawn path of a direct edge, `M a C c1 c2 b`, sampled, with half its stroke as drawn (1.4 px without a style). */
function drawnCurve(container: HTMLElement, id: string): {points: [number, number][]; half: number} {
  const path = container.querySelector(`g.sa-scene__edge[data-id="${id}"] > path`)!;
  const n = (path.getAttribute('d') ?? '').match(/-?[0-9.]+/g)!.map(Number);
  expect(n, `${id}: one cubic`).toHaveLength(8);
  const stroke = /stroke-width:\s*([0-9.]+)/.exec(path.getAttribute('style') ?? '');
  const points: [number, number][] = [];
  for (let k = 0; k <= 400; k++) {
    const t = k / 400;
    const u = 1 - t;
    const c = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
    points.push([c[0] * n[0] + c[1] * n[2] + c[2] * n[4] + c[3] * n[6], c[0] * n[1] + c[1] * n[3] + c[2] * n[5] + c[3] * n[7]]);
  }
  return {points, half: (stroke ? Number(stroke[1]) : 1.4) / 2};
}

describe('live strips keep clear of the curves of a direct scene (D445, story:rows-route-direct)', () => {
  const cases: [string, number, number][] = [
    // The arc dips 1 px into the band of the strip on the top border of zz_low (y 153 to 167).
    ['an arc (bend) of one link', 1, 154],
    // The arc stays 2 px above that band: clear by a stroke of 1.4 px, not by the 6 px of 64 links.
    ['a wide stroke (weight) of 64 links', 64, 151],
  ];
  it.each(cases)('live-adv:direct: no strip lies under %s', (_name, weight, low) => {
    const data = directStub(weight, low);
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    for (const b of data.boxes) feed(store, b.id);
    const {points, half} = drawnCurve(container, 'zz_a->zz_b');
    const rects = liveRects(container, 'zz_low');
    expect(rects.length, 'zz_low draws a strip').toBeGreaterThan(0);
    for (const r of rects) {
      const hit = points.find(([x, y]) => Math.hypot(Math.max(r.x - x, 0, x - r.x - r.w), Math.max(r.y - y, 0, y - r.y - r.h)) < half);
      expect(hit, `zz_low: the strip ${JSON.stringify(r)} lies under the curve (half stroke ${half}) at ${hit}`).toBeUndefined();
    }
  });
});

describe('live state per part, adversary cases (story:graph-live-state)', () => {
  it('live-adv:arrowheads: the strip of a box covers no arrowhead of an edge into it (rows, a committed scene)', () => {
    const data = sceneOf('harbor/scenes/plan/cove.fleets.json');
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    for (const b of data.boxes.filter(ui.livePart)) feed(store, b.id);
    expect(data.edges.length).toBeGreaterThan(0);
    for (const e of data.edges) {
      const [x, y] = e.points[e.points.length - 1];
      for (const r of liveRects(container, e.to)) {
        const under = x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h;
        expect(under, `${e.id}: its arrowhead at ${x},${y} lies under the live strip ${JSON.stringify(r)} of ${e.to}`).toBe(false);
      }
    }
  });

  it('live-adv:sides-label: the strip of a part in a side section keeps clear of the section title (sides, a committed scene)', () => {
    const data = sceneOf('sides/wide-card.json');
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    const sections = data.boxes.filter((b) => b.id.startsWith('side:'));
    expect(sections.length).toBeGreaterThan(0);
    for (const b of data.boxes.filter((b) => b.parent?.startsWith('side:'))) {
      feed(store, b.id);
      const s = sections.find((s) => s.id === b.parent)!;
      // The section's title, 13 px bold, baseline at y + 23 (GraphView: PAD + 13), x-height band only.
      const title = {x: s.x + 10, y: s.y + 23 - 7, w: width(s.label, 13, true), h: 7};
      const rects = liveRects(container, b.id);
      expect(rects.length, `${b.id} draws a strip`).toBeGreaterThan(0);
      for (const r of rects) expect(overlaps(r, title), `${b.id}: ${JSON.stringify(r)} over the title "${s.label}" ${JSON.stringify(title)}`).toBe(false);
    }
  });

  it('live-adv:at-sub-ms: an older date-time by a microsecond is stale, not taken (D441)', () => {
    const store = ui.createLiveStore({legend, scenes: stub([box('X', 16)])});
    store.apply({part_id: 'X', kind: 'errors', value: 5, at: '2026-11-30T10:00:00.000002Z'});
    store.apply({part_id: 'X', kind: 'errors', value: 3, at: '2026-11-30T10:00:00.000001Z'});
    expect(store.get('X')!.counters[0].value).toBe(5);
    expect(store.stale).toBe(1);
  });

  it('live-adv:at-not-date: an `at` that is no number or date-time is dropped (D444)', () => {
    const store = ui.createLiveStore({legend, scenes: stub([box('X', 16)])});
    for (const at of ['5', '12', 'Nov 30']) store.apply({part_id: 'X', kind: 'errors', value: 1, at});
    expect(store.dropped).toBe(3);
    expect(store.get('X')).toBeUndefined();
  });

  it('live-adv:equal-at: an event with the same `at` as the newest is taken (D441)', () => {
    const store = ui.createLiveStore({legend, scenes: stub([box('X', 16)])});
    expect(store.apply({part_id: 'X', kind: 'errors', value: 5, at: 4})).toBe(true);
    expect(store.apply({part_id: 'X', kind: 'errors', value: 7, at: 4})).toBe(true);
    expect(store.get('X')!.counters[0].value).toBe(7);
    expect(store.stale).toBe(0);
  });

  it('live-adv:members: a group box with `members` and no `collapsed` takes no live state (D444)', () => {
    const data = stub([box('X', 16), box('group:h:callers', 200, {members: ['M1', 'M2']})]);
    const store = ui.createLiveStore({legend, scenes: data});
    const {container} = render(<ui.GraphView data={data} live={store} />);
    expect(container.querySelectorAll('g.sa-scene__live[data-part="group:h:callers"]').length).toBe(0);
    expect(store.apply({part_id: 'group:h:callers', kind: 'state', value: 'up', at: 1})).toBe(false);
    expect(store.dropped).toBe(1);
  });

  it('live-adv:unsubscribe: a store ends a subscription, and a GraphView ends its own on unmount while another keeps its', () => {
    const data = stub([box('A', 16), box('B', 200)]);
    const store = ui.createLiveStore({legend, scenes: data});
    const direct = vi.fn();
    const off = store.subscribe('B', direct);
    store.apply({part_id: 'B', kind: 'state', value: 'up', at: 1});
    expect(direct).toHaveBeenCalledTimes(1);
    off();
    store.apply({part_id: 'B', kind: 'state', value: 'slow', at: 2});
    expect(direct).toHaveBeenCalledTimes(1);

    let active = 0;
    const counted: LiveStore = Object.create(store, {
      subscribe: {
        value: (id: string, fn: () => void) => {
          active += 1;
          const end = store.subscribe(id, fn);
          return () => {
            active -= 1;
            end();
          };
        },
      },
    });
    const one = render(<ui.GraphView data={data} live={counted} />);
    const two = render(<ui.GraphView data={data} live={counted} />);
    expect(active).toBe(4);
    one.unmount();
    expect(active).toBe(2);
    act(() => {
      store.apply({part_id: 'B', kind: 'state', value: 'up', at: 3});
    });
    expect(two.container.querySelector('g.sa-scene__live[data-part="B"]')!.getAttribute('class')).toContain('sa-live--ok');
    two.unmount();
    expect(active).toBe(0);
  });
});
