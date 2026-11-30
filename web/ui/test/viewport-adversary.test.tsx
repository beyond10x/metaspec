/**
 * story:graph-viewport, adversarial pass 1: cases the unit's own suite does not state. Pointer
 * order of a touch tap and a touch drag, the edges of the scale and the pan, the roving threshold
 * at exactly 12, the score of an arrow, following parts the drawing does not draw as boxes, the
 * element's `follow` and `min-label-px`, and a switch of GraphSwitch (D520 to D529). Hand-written
 * scenes of invented words; the frame's size is stubbed.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {afterEach, beforeAll, describe, expect, it, vi} from 'vitest';
import '../src/element.js';
import {MetaspecGraph, readMinLabelPx} from '../src/element.js';
import {neighbourhood} from '../src/follow.js';
import * as ui from '../src/index.js';
import {step, type Stop} from '../src/stops.js';
import {clampPan, limits, MAX_SCALE, panBy, reveal, zoomAt, type View} from '../src/viewport.js';
import type {GraphSwitchData, Scene, SceneBox, SceneEdge} from '../src/index.js';

const FLOOR = 12 / 11;
const restore: (() => void)[] = [];

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  cleanup();
  await act(async () => {
    document.body.replaceChildren();
  });
  while (restore.length > 0) restore.pop()!();
  vi.restoreAllMocks();
});

/** The frame measures `size.w` by `size.h` px (read each time, so a test may change it); every other element 0. */
function stubFrame(w: number, h = 400): {w: number; h: number} {
  const size = {w, h};
  for (const [prop, key] of [
    ['clientWidth', 'w'],
    ['clientHeight', 'h'],
  ] as const) {
    const was = Object.getOwnPropertyDescriptor(Element.prototype, prop)!;
    Object.defineProperty(Element.prototype, prop, {
      configurable: true,
      get(this: Element) {
        return this.classList?.contains('sa-graph__frame') ? size[key] : 0;
      },
    });
    restore.push(() => Object.defineProperty(Element.prototype, prop, was));
  }
  return size;
}

/** A ResizeObserver the test fires itself. */
function stubResizeObserver(): () => void {
  const live = new Set<() => void>();
  class Fake {
    readonly #cb: () => void;
    constructor(cb: () => void) {
      this.#cb = () => cb();
    }
    observe() {
      live.add(this.#cb);
    }
    unobserve() {
      live.delete(this.#cb);
    }
    disconnect() {
      live.delete(this.#cb);
    }
  }
  const was = (globalThis as {ResizeObserver?: unknown}).ResizeObserver;
  (globalThis as {ResizeObserver?: unknown}).ResizeObserver = Fake;
  restore.push(() => {
    (globalThis as {ResizeObserver?: unknown}).ResizeObserver = was;
  });
  return () => act(() => [...live].forEach((cb) => cb()));
}

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 120, h: 48, ...extra};
}

function edge(from: string, to: string, at = {x: 0, y: 0, w: 40, h: 18}, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {id: `${from}->${to}`, from, to, label: 'zz_calls', points: [[at.x, at.y], [at.x + at.w, at.y]], label_at: at, findings: [], title: `${from}->${to}`, ...extra};
}

function scene(boxes: SceneBox[], edges: SceneEdge[] = [], width = 1487, height = 240, id = 'zz_v'): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id, title: `${id} View`, layout: 'layers', implicit: false},
    width,
    height,
    rows: [],
    boxes,
    edges,
    marks: [],
    legend: [],
  };
}

/** A row of five boxes with focus pages across 1487 px; the last ends at 1460, outside an 823 px frame. */
function wideRow(id = 'zz_v'): Scene {
  return scene(
    Array.from({length: 5}, (_, i) => box(`zz_p${i}`, 20 + i * 330, 40, {focus: `/zz/focus/zz_p${i}`})),
    [],
    1487,
    240,
    id,
  );
}

function world(root: ParentNode): View {
  const g = root.querySelector('g.sa-scene__world');
  expect(g, 'the world group').not.toBeNull();
  const t = g!.getAttribute('transform') ?? '';
  const m = /^translate\((-?[\d.]+) (-?[\d.]+)\) scale\(([\d.]+)\)$/.exec(t);
  expect(m, `transform ${t}`).not.toBeNull();
  return {x: Number(m![1]), y: Number(m![2]), s: Number(m![3])};
}

/** Whether a zoom button is off at the end of the scale: `aria-disabled="true"`, never native `disabled`, so it keeps the focus (D550). */
function off(b: HTMLButtonElement): boolean {
  expect(b.disabled, `${b.getAttribute('aria-label')} is natively disabled`).toBe(false);
  return b.getAttribute('aria-disabled') === 'true';
}

/** A pointer event of `type` as a browser sends it, with jsdom's PointerEvent or a MouseEvent standing in. */
function pointer(target: Element, type: string, init: {pointerId?: number; pointerType?: string; clientX?: number; clientY?: number; button?: number} = {}): boolean {
  const {pointerId = 1, pointerType = 'mouse', clientX = 0, clientY = 0, button = 0} = init;
  const P = (globalThis as {PointerEvent?: typeof MouseEvent}).PointerEvent;
  const ev = P ? new P(type, {bubbles: true, cancelable: true, composed: true, clientX, clientY, button, pointerId, pointerType} as MouseEventInit) : new MouseEvent(type, {bubbles: true, cancelable: true, composed: true, clientX, clientY, button});
  if (!P || (ev as {pointerId?: number}).pointerId !== pointerId) {
    Object.defineProperty(ev, 'pointerId', {value: pointerId});
    Object.defineProperty(ev, 'pointerType', {value: pointerType});
  }
  let ok = true;
  act(() => {
    ok = target.dispatchEvent(ev);
  });
  return ok;
}

describe('adversary: pointers', () => {
  it('adv:swallow: after a touch drag (no click follows a touch pan), the next click on a link (Enter on it) still opens it', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} />);
    const a = container.querySelector('svg a[href="/zz/focus/zz_p1"]')!;
    const g = a.querySelector('g')!;
    pointer(g, 'pointerdown', {pointerType: 'touch', pointerId: 7, clientX: 400, clientY: 80});
    for (const x of [390, 370, 340]) pointer(g, 'pointermove', {pointerType: 'touch', pointerId: 7, clientX: x, clientY: 80});
    pointer(g, 'pointerup', {pointerType: 'touch', pointerId: 7, clientX: 340, clientY: 80});
    expect(world(container).x).toBeLessThan(0);
    // The browser sends no click after a touch pan. Later the reader focuses a link and presses
    // Enter, which the browser turns into a click on it.
    const seen = vi.fn();
    document.addEventListener('click', seen);
    restore.push(() => document.removeEventListener('click', seen));
    const other = container.querySelector('svg a[href="/zz/focus/zz_p0"]')!;
    const opened = fireEvent.click(other);
    expect(opened, 'the click of Enter on a link was cancelled').toBe(true);
    expect(seen).toHaveBeenCalledTimes(1);
  });

  it('adv:tap-focus: a stop a touch tap focuses is not panned (D523: one a pointer presses is not moved)', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} interaction="select" />);
    // zz_p2 spans 680 to 800 in the scene, 742 to 873 px on screen at the floor: past the 823 px frame.
    const part = container.querySelector('g.sa-scene__box[data-id="zz_p2"]') as HTMLElement;
    const before = world(container);
    // A tap: pointerdown and pointerup first, then the compatibility mousedown that focuses.
    pointer(part, 'pointerdown', {pointerType: 'touch', pointerId: 3, clientX: 790, clientY: 80});
    pointer(part, 'pointerup', {pointerType: 'touch', pointerId: 3, clientX: 790, clientY: 80});
    act(() => part.focus());
    expect(document.activeElement).toBe(part);
    expect(world(container), 'a tap moved the view').toEqual(before);
  });

  it('adv:click-select: a press on a part with no move still selects it, and a drag from it does not', () => {
    stubFrame(823);
    const onSelect = vi.fn();
    const {container} = render(<ui.GraphView data={wideRow()} interaction="select" onSelect={onSelect} />);
    const part = container.querySelector('g.sa-scene__box[data-id="zz_p1"]')!;
    pointer(part, 'pointerdown', {clientX: 400, clientY: 80});
    pointer(part, 'pointermove', {clientX: 402, clientY: 81});
    pointer(part, 'pointerup', {clientX: 402, clientY: 81});
    fireEvent.click(part, {detail: 1});
    expect(onSelect).toHaveBeenCalledTimes(1);
    pointer(part, 'pointerdown', {clientX: 400, clientY: 80});
    pointer(part, 'pointermove', {clientX: 380, clientY: 80});
    pointer(part, 'pointerup', {clientX: 380, clientY: 80});
    fireEvent.click(part, {detail: 1});
    expect(onSelect).toHaveBeenCalledTimes(1);
    // A right press is the context menu's: it starts no drag, so the next click selects.
    pointer(part, 'pointerdown', {clientX: 400, clientY: 80, button: 2});
    pointer(part, 'pointermove', {clientX: 300, clientY: 80, button: 2});
    fireEvent.click(part, {detail: 1});
    expect(onSelect).toHaveBeenCalledTimes(2);
  });
});

describe('adversary: the scale and the pan', () => {
  it('adv:huge-floor: a min-label-px above 4 x 11 keeps every scale at its floor; both zoom buttons are disabled', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} minLabelPx={60} />);
    const floor = 60 / 11;
    expect(world(container).s).toBeCloseTo(floor, 3);
    const frame = container.querySelector('.sa-graph__frame')!;
    fireEvent.keyDown(frame, {key: '+'});
    expect(world(container).s).toBeCloseTo(floor, 3);
    fireEvent.keyDown(frame, {key: '-'});
    expect(world(container).s).toBeCloseTo(floor, 3);
    const [zin, zout] = [...container.querySelectorAll('.sa-graph__tools button')] as HTMLButtonElement[];
    expect([off(zin), off(zout)]).toEqual([true, true]);
    const lim = limits({w: 823, h: 400}, {w: 1487, h: 240}, 60);
    expect(lim.min).toBeCloseTo(floor, 9);
    expect(zoomAt({s: lim.open, x: 0, y: 0}, 2, 0, 0, {w: 823, h: 400}, {w: 1487, h: 240}, lim).s).toBeCloseTo(floor, 9);
  });

  it('adv:tiny-scene: a scene smaller than 64 px stays wholly in the frame and may sit at its left and top edge', () => {
    const frame = {w: 823, h: 400};
    const tiny = {w: 40, h: 30};
    expect(panBy({s: 1, x: 0, y: 0}, -1000, -1000, frame, tiny)).toEqual({s: 1, x: 0, y: 0});
    expect(panBy({s: 1, x: 0, y: 0}, 5000, 5000, frame, tiny)).toEqual({s: 1, x: 783, y: 370});
    const v = clampPan({s: 1, x: 10, y: 10}, frame, tiny);
    expect(v).toEqual({s: 1, x: 10, y: 10});
  });

  it('adv:short-frame: in a frame under 64 px high (a host sets --sa-graph-height) the top of a zoomed scene can still be shown', () => {
    const frame = {w: 823, h: 40};
    const flat = {w: 1487, h: 30};
    expect(clampPan({s: 4, x: 0, y: 0}, frame, flat).y, 'the top 24 px of the zoomed scene are out of reach').toBe(0);
  });

  it('adv:reveal: a stop right of the frame ends 16 px inside it; one left of it starts 16 px inside; one inside does not move', () => {
    const frame = {w: 823, h: 400};
    const size = {w: 3000, h: 400};
    const v: View = {s: 1, x: 0, y: 0};
    const right = reveal(v, {x: 1000, y: 100, w: 120, h: 48}, frame, size);
    expect(right.x + 1120).toBeCloseTo(823 - 16, 6);
    expect(right.y).toBe(0);
    const left = reveal({s: 1, x: -900, y: 0}, {x: 100, y: 100, w: 120, h: 48}, frame, size);
    expect(left.x + 100).toBeCloseTo(16, 6);
    expect(reveal(v, {x: 200, y: 100, w: 120, h: 48}, frame, size)).toEqual(v);
    // Wider than the room: its start is shown.
    const big = reveal({s: 1, x: -500, y: 0}, {x: 1000, y: 100, w: 900, h: 48}, frame, size);
    expect(big.x + 1000).toBeCloseTo(16, 6);
  });

  it('adv:resize: a frame resized to 0 keeps its view and writes no NaN; back to a width it opens again unless the reader moved it', () => {
    const fire = stubResizeObserver();
    const size = stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} minLabelPx={0} />);
    const open = world(container);
    expect(open.s).toBeCloseTo(823 / 1487, 3);
    size.w = 0;
    size.h = 0;
    fire();
    const g = container.querySelector('g.sa-scene__world')!;
    expect(g.getAttribute('transform')).not.toMatch(/NaN|Infinity/);
    expect(world(container)).toEqual(open);
    size.w = 400;
    size.h = 200;
    fire();
    expect(world(container).s).toBeCloseTo(400 / 1487, 3);
    for (let i = 0; i < 4; i += 1) fireEvent.keyDown(container.querySelector('.sa-graph__frame')!, {key: '+'});
    const zoomed = world(container).s;
    size.w = 823;
    size.h = 400;
    fire();
    expect(world(container).s).toBeCloseTo(zoomed, 3);
    expect(g.getAttribute('transform')).not.toMatch(/NaN|Infinity/);
  });

  it('adv:hidden-first: a frame with no width draws as before, and becomes a viewport at the floor once it has one', () => {
    const fire = stubResizeObserver();
    const size = stubFrame(0, 0);
    const {container} = render(<ui.GraphView data={wideRow()} />);
    expect(container.querySelector('g.sa-scene__world')).toBeNull();
    expect(container.querySelector('.sa-graph__tools')).toBeNull();
    size.w = 823;
    size.h = 400;
    fire();
    expect(world(container).s).toBeCloseTo(FLOOR, 3);
    expect(container.querySelector('.sa-graph__tools')).not.toBeNull();
  });

  it('adv:wheel: shift and the wheel pan sideways; a wheel in lines zooms like one in px; ctrl and a wheel of 0 changes nothing', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} />);
    const frame = container.querySelector('.sa-graph__frame')!;
    expect(fireEvent.wheel(frame, {deltaY: 100, shiftKey: true})).toBe(false);
    expect(world(container).x).toBeCloseTo(-100, 6);
    fireEvent.keyDown(frame, {key: '0'});
    const open = world(container).s;
    fireEvent.wheel(frame, {deltaY: -3, deltaMode: 1, ctrlKey: true, clientX: 0, clientY: 0});
    expect(world(container).s).toBeCloseTo(Math.min(open * 1.25 ** 0.99, MAX_SCALE), 3);
    const s = world(container).s;
    fireEvent.wheel(frame, {deltaY: 0, ctrlKey: true});
    expect(world(container).s).toBe(s);
  });

  it('adv:region: a drawing with no stop makes its frame the one stop, a region named after the view, whose arrows pan by 40 px', () => {
    stubFrame(823);
    const plain = scene([box('zz_a', 20, 40), box('zz_b', 800, 40)]);
    const {container} = render(<ui.GraphView data={plain} />);
    const frame = container.querySelector('.sa-graph__frame') as HTMLElement;
    expect(frame.getAttribute('tabindex')).toBe('0');
    expect(frame.getAttribute('role')).toBe('region');
    expect(frame.getAttribute('aria-label')).toBe('zz_v View, drawing');
    act(() => frame.focus());
    fireEvent.keyDown(frame, {key: 'ArrowRight'});
    expect(world(container).x).toBeCloseTo(-40, 6);
    fireEvent.keyDown(frame, {key: 'ArrowDown'});
    expect(world(container).y).toBeCloseTo(-40, 6);
    fireEvent.keyDown(frame, {key: 'ArrowLeft'});
    expect(world(container).x).toBeCloseTo(0, 6);
  });
});

describe('adversary: stops', () => {
  it('adv:roving-12: exactly 12 stops all keep tabindex 0; 13 are one tab stop (D523: above 12)', () => {
    const twelve = scene(Array.from({length: 12}, (_, i) => box(`zz_p${i}`, (i % 6) * 140, Math.floor(i / 6) * 80)), [], 900, 200);
    const a = render(<ui.GraphView data={twelve} interaction="select" />);
    const at12 = [...a.container.querySelectorAll('svg.sa-scene [tabindex]')].map((e) => e.getAttribute('tabindex'));
    expect(at12).toEqual(Array(12).fill('0'));
    cleanup();
    const thirteen = scene(Array.from({length: 13}, (_, i) => box(`zz_p${i}`, (i % 7) * 140, Math.floor(i / 7) * 80)), [], 1000, 200);
    const b = render(<ui.GraphView data={thirteen} interaction="select" />);
    const at13 = [...b.container.querySelectorAll('svg.sa-scene [tabindex]')].map((e) => e.getAttribute('tabindex'));
    expect(at13.filter((t) => t === '0').length).toBe(1);
    expect(at13.length).toBe(13);
  });

  it('adv:score: the distance across counts twice: a stop straight ahead at 200 beats one at 100 ahead and 60 across', () => {
    const s = (key: string, cx: number, cy: number): Stop => ({key, x: cx - 10, y: cy - 10, w: 20, h: 20});
    const stops = [s('from', 0, 0), s('aside', 100, 60), s('ahead', 200, 0)];
    expect(step(stops, 'from', 'right')).toBe('ahead');
    expect(step(stops, 'from', 'down')).toBe('aside');
    expect(step(stops, 'from', 'left')).toBeUndefined();
    expect(step(stops, 'zz_none', 'right')).toBeUndefined();
    // A stop in line with `from` (0.5 px along) is not in the direction.
    expect(step([s('from', 0, 0), s('beside', 0.4, 50)], 'from', 'right')).toBeUndefined();
  });

  it('adv:roving-rerender: the stop that had focus stays the tab stop when the host draws again', () => {
    const boxes = Array.from({length: 14}, (_, i) => box(`zz_p${i}`, (i % 7) * 140, Math.floor(i / 7) * 80));
    const s = scene(boxes, [], 1000, 200);
    const {container, rerender} = render(<ui.GraphView data={s} interaction="select" selected={[]} />);
    const target = container.querySelector('g.sa-scene__box[data-id="zz_p9"]') as HTMLElement;
    act(() => target.focus());
    rerender(<ui.GraphView data={{...s, boxes: s.boxes.map((b) => ({...b}))}} interaction="select" selected={[{kind: 'part', id: 'zz_p3'}]} />);
    const zero = [...container.querySelectorAll('svg.sa-scene [tabindex="0"]')].map((e) => e.getAttribute('data-id'));
    expect(zero).toEqual(['zz_p9']);
  });
});

describe('adversary: follow', () => {
  it('adv:follow-unknown: following a part this drawing does not draw dims nothing', () => {
    const s = scene([box('zz_a', 0, 40), box('zz_b', 200, 40)], [edge('zz_a', 'zz_b')]);
    const {container} = render(<ui.GraphView data={s} interaction="select" follow selected={[{kind: 'part', id: 'zz_elsewhere'}]} />);
    expect([...container.querySelectorAll('[class*="--dim"]')].map((e) => e.getAttribute('data-id'))).toEqual([]);
  });

  it('adv:follow-caption-region: on the docs site, following a collapsed region captions a link "open its view"; marks are not dimmed', () => {
    stubFrame(823);
    const s: Scene = {
      ...scene([box('zz_a', 0, 40, {focus: '/zz/focus/zz_a'}), box('zz_region', 300, 40, {collapsed: {parts: 3, view: 'zz_v/zz_region', findings: []}}), box('zz_far', 600, 40, {findings: [1]})], [edge('zz_a', 'zz_region')]),
      marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_far', x: 700, y: 40, w: 22}],
    };
    const {container} = render(<ui.GraphView data={s} />);
    fireEvent.click(container.querySelector('.sa-graph__tools button[aria-label="Follow"]')!);
    fireEvent.click(container.querySelector('g.sa-scene__box[data-id="zz_region"]')!);
    const link = container.querySelector('.sa-graph__follow a')!;
    expect(link.textContent).toBe('open its view');
    expect(link.getAttribute('href')).toBe(`#view-${ui.viewKey('zz_v/zz_region')}`);
    expect([...container.querySelectorAll('[class*="--dim"]')].map((e) => e.getAttribute('data-id'))).toEqual(['zz_far']);
    for (const m of container.querySelectorAll('g.sa-scene__mark')) expect(m.getAttribute('class')).not.toMatch(/dim/);
  });

  it('adv:follow-region: following a part rolled up in a collapsed region keeps the region and its links', () => {
    // A region box stands for its parts; only a group lists them (`collapsed.members`).
    const s = scene(
      [box('zz_region', 0, 40, {collapsed: {parts: 2, view: 'zz_v/zz_region', findings: [], members: ['zz_x', 'zz_y']}}), box('zz_d', 300, 40), box('zz_far', 600, 40)],
      [edge('zz_region', 'zz_d', undefined, {count: 2, links: ['zz_x->zz_d', 'zz_y->zz_d']}), edge('zz_d', 'zz_far')],
    );
    const kept = neighbourhood(s, ['zz_x']);
    expect([...kept.boxes].sort()).toEqual([0, 1]);
    expect([...kept.edges]).toEqual([0]);
  });

  it('adv:follow-ancestors: a kept part keeps every container up to the top, whatever the order of the boxes', () => {
    const s = scene(
      [box('zz_top', 0, 0, {container: true}), box('zz_mid', 10, 10, {container: true, parent: 'zz_top'}), box('zz_leaf', 20, 20, {parent: 'zz_mid'}), box('zz_other', 600, 40)],
      [],
    );
    expect([...neighbourhood(s, ['zz_leaf']).boxes].sort()).toEqual([0, 1, 2]);
  });

  it('adv:follow-badge: a badge to the followed hub is kept with its caller', () => {
    const s: Scene = {
      ...scene([box('zz_a', 0, 40), box('zz_hub', 300, 40, {hub: true}), box('zz_c', 600, 40)], []),
      badges: [{id: 'zz_a->zz_hub', from: 'zz_a', to: 'zz_hub', label: 'zz_uses', at: {x: 0, y: 0, w: 40, h: 16}, findings: [], title: 'zz_a->zz_hub'}],
    };
    const kept = neighbourhood(s, ['zz_hub']);
    expect([...kept.badges]).toEqual([0]);
    expect([...kept.boxes].sort()).toEqual([0, 1]);
  });
});

describe('adversary: <metaspec-graph>', () => {
  async function mount(s: Scene): Promise<MetaspecGraph> {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = s;
      document.body.append(el);
    });
    return el;
  }
  const dims = (el: Element) => [...el.shadowRoot!.querySelectorAll('[class*="--dim"]')].map((e) => e.getAttribute('data-id')).sort();
  const chain = () => scene([box('zz_a', 0, 40), box('zz_x', 200, 40), box('zz_c', 400, 40)], [edge('zz_a', 'zz_x')], 600);

  it('adv:element-follow: the attribute and the property turn follow on and off; removing the attribute turns it off', async () => {
    const el = await mount(chain());
    await act(async () => {
      el.selected = [{kind: 'part', id: 'zz_x'}];
    });
    expect(dims(el)).toEqual([]);
    await act(async () => el.setAttribute('follow', ''));
    expect(el.follow).toBe(true);
    expect(dims(el)).toEqual(['zz_c']);
    await act(async () => el.removeAttribute('follow'));
    expect(el.follow).toBe(false);
    expect(dims(el)).toEqual([]);
    await act(async () => {
      el.follow = true;
    });
    expect(dims(el)).toEqual(['zz_c']);
    await act(async () => {
      el.follow = false;
    });
    expect(dims(el)).toEqual([]);
  });

  it('adv:element-follow-markup: a follow attribute in the markup is taken', async () => {
    const host = document.createElement('div');
    host.innerHTML = '<metaspec-graph follow></metaspec-graph>';
    const g = host.firstElementChild as MetaspecGraph;
    await act(async () => {
      g.scene = chain();
      g.selected = [{kind: 'part', id: 'zz_x'}];
      document.body.append(host);
    });
    expect(g.follow).toBe(true);
    expect(dims(g)).toEqual(['zz_c']);
  });

  it('adv:min-label-blank: a min-label-px of only spaces is no number: metaspec-error, and the floor stays 12', async () => {
    expect(readMinLabelPx('  ').ok).toBe(false);
    expect(readMinLabelPx('\n').ok).toBe(false);
    stubFrame(823);
    const el = await mount(wideRow());
    const reasons: string[] = [];
    el.addEventListener('metaspec-error', (e) => reasons.push((e as CustomEvent<{reason: string}>).detail.reason));
    await act(async () => el.setAttribute('min-label-px', ' '));
    expect(reasons.length, 'no metaspec-error for " "').toBe(1);
    expect(world(el.shadowRoot!).s).toBeCloseTo(FLOOR, 3);
  });

  it('adv:min-label-attr: min-label-px reaches the drawing, and removing it restores the floor of 12', async () => {
    stubFrame(823);
    const el = await mount(wideRow());
    expect(world(el.shadowRoot!).s).toBeCloseTo(FLOOR, 3);
    await act(async () => el.setAttribute('min-label-px', '0'));
    expect(world(el.shadowRoot!).s).toBeCloseTo(823 / 1487, 3);
    await act(async () => el.removeAttribute('min-label-px'));
    expect(world(el.shadowRoot!).s).toBeCloseTo(FLOOR, 3);
  });
});

describe('adversary: survivors of the mutant run', () => {
  it('adv:floor-off-least: with minLabelPx 0 the least scale is the open one: zoom out is disabled there and - stays (D520)', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} minLabelPx={0} />);
    const open = world(container).s;
    const zout = container.querySelectorAll('.sa-graph__tools button')[1] as HTMLButtonElement;
    expect(off(zout)).toBe(true);
    fireEvent.keyDown(container.querySelector('.sa-graph__frame')!, {key: '-'});
    expect(world(container).s).toBeCloseTo(open, 6);
  });

  it('adv:arrows-active: in a measured frame an arrow on a stop moves the focus, it does not pan by 40 px', () => {
    stubFrame(823);
    const boxes = Array.from({length: 14}, (_, i) => box(`zz_p${i}`, (i % 7) * 140, Math.floor(i / 7) * 80));
    const {container} = render(<ui.GraphView data={scene(boxes, [], 1000, 200)} interaction="select" />);
    const first = container.querySelector('g.sa-scene__box[data-id="zz_p0"]') as HTMLElement;
    act(() => first.focus());
    const before = world(container);
    fireEvent.keyDown(first, {key: 'ArrowRight'});
    expect((document.activeElement as Element).getAttribute('data-id')).toBe('zz_p1');
    expect(world(container)).toEqual(before);
  });

  it('adv:mouse-press-focus: a stop a mouse press focuses is not panned', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} interaction="select" />);
    const part = container.querySelector('g.sa-scene__box[data-id="zz_p2"]') as HTMLElement;
    const before = world(container);
    // A mouse press: pointerdown, then the mousedown that focuses, then pointerup.
    pointer(part, 'pointerdown', {clientX: 790, clientY: 80});
    act(() => part.focus());
    pointer(part, 'pointerup', {clientX: 790, clientY: 80});
    expect(world(container)).toEqual(before);
  });

  it('adv:new-scene: a scene of another size opens again at the floor, after the reader zoomed the old one', () => {
    stubFrame(823);
    const {container, rerender} = render(<ui.GraphView data={wideRow()} />);
    fireEvent.keyDown(container.querySelector('.sa-graph__frame')!, {key: '+'});
    expect(world(container).s).toBeCloseTo(FLOOR * 1.25, 3);
    rerender(<ui.GraphView data={{...wideRow(), width: 2000}} />);
    expect(world(container).s).toBeCloseTo(FLOOR, 3);
  });

  it('adv:alt-key: a key with alt is the browser\'s (D524)', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={wideRow()} />);
    const open = world(container).s;
    expect(fireEvent.keyDown(container.querySelector('.sa-graph__frame')!, {key: '+', altKey: true})).toBe(true);
    expect(world(container).s).toBeCloseTo(open, 6);
  });

  it('adv:side-not-stop: 12 parts and a side container are 12 stops: every one keeps tabindex 0', () => {
    const boxes = Array.from({length: 12}, (_, i) => box(`zz_p${i}`, (i % 6) * 140, Math.floor(i / 6) * 80));
    boxes.push(box('side:zz_callers:k', 0, 200, {container: true}));
    const {container} = render(<ui.GraphView data={scene(boxes, [], 900, 300)} interaction="select" />);
    expect([...container.querySelectorAll('svg.sa-scene [tabindex]')].map((e) => e.getAttribute('tabindex'))).toEqual(Array(12).fill('0'));
  });

  it('adv:nest-stop: the arrows reach the expand button of a part that nests a document', () => {
    stubFrame(823);
    const nested = {x: 200, y: 100, w: 200, h: 100, digest: 'sha256:zz', document: 'zz/inner.yaml', view: 'zz_inner', layout: 'nested', boxes: [], edges: []};
    const boxes = [box('zz_a', 0, 100), box('zz_host', 190, 60, {w: 220, h: 150, nested})];
    const {container} = render(<ui.GraphView data={scene(boxes, [], 900, 300)} interaction="select" />);
    const a = container.querySelector('g.sa-scene__box[data-id="zz_a"]') as HTMLElement;
    act(() => a.focus());
    fireEvent.keyDown(a, {key: 'ArrowRight'});
    expect((document.activeElement as Element).getAttribute('class')).toBe('sa-scene__expand');
  });

  it('adv:mark-stop: an arrow goes to the nearest finding mark by the centre of the mark', () => {
    stubFrame(823);
    const boxes = [box('zz_a', 0, 40, {focus: '/zz/focus/zz_a'}), box('zz_b', 165, 40, {focus: '/zz/focus/zz_b', findings: [1]})];
    const s: Scene = {...scene(boxes, [], 900, 200), marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_b', x: 200, y: 64, w: 60}]};
    const {container} = render(<ui.GraphView data={s} />);
    const a = container.querySelector('a[href="/zz/focus/zz_a"]') as HTMLElement;
    act(() => a.focus());
    fireEvent.keyDown(a, {key: 'ArrowRight'});
    expect((document.activeElement as Element).getAttribute('href')).toBe('#finding-1');
  });
});

describe('adversary: GraphSwitch', () => {
  it('adv:switch: a switch draws the other view fitted afresh, and back again (D527)', () => {
    stubFrame(823);
    const data: GraphSwitchData = {views: [wideRow('zz_v'), wideRow('zz_v/edges')]};
    const {container} = render(<ui.GraphSwitch data={data} />);
    const frame = () => container.querySelector('.sa-graph__frame')!;
    fireEvent.keyDown(frame(), {key: '+'});
    fireEvent.wheel(frame(), {deltaY: 100, shiftKey: true});
    expect(world(container).s).toBeCloseTo(FLOOR * 1.25, 3);
    const [, edges] = [...container.querySelectorAll('.sa-switch__choice')];
    fireEvent.click(edges);
    expect(world(container)).toEqual({s: world(container).s, x: 0, y: 0});
    expect(world(container).s).toBeCloseTo(FLOOR, 3);
    fireEvent.keyDown(frame(), {key: '+'});
    fireEvent.click(container.querySelectorAll('.sa-switch__choice')[0]);
    expect(world(container).s).toBeCloseTo(FLOOR, 3);
    const [zin, zout] = [...container.querySelectorAll('.sa-graph__tools button')] as HTMLButtonElement[];
    expect([off(zin), off(zout)]).toEqual([false, true]);
  });
});
