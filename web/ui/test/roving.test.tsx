/**
 * story:graph-viewport: a drawing with more than 12 stops (parts, edges, badges, finding marks,
 * expand buttons) is one stop of the Tab key, and the arrow keys move between its stops by their
 * place in the drawing (D523). At 12 or fewer every stop keeps tabindex 0. Hand-written scenes of
 * invented words.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene, SceneBadge, SceneBox, SceneEdge, Selection} from '../src/index.js';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 120, h: 48, ...extra};
}

function edge(id: string, from: string, to: string, at: {x: number; y: number; w: number; h: number}): SceneEdge {
  return {id, from, to, label: 'zz_calls', points: [[at.x, at.y], [at.x + at.w, at.y + at.h]], label_at: at, findings: [], title: id};
}

function badge(id: string, from: string, to: string, at: {x: number; y: number; w: number; h: number}): SceneBadge {
  return {id, from, to, label: 'zz_uses', at, findings: [], title: id};
}

function base(boxes: SceneBox[], edges: SceneEdge[] = [], badges: SceneBadge[] = []): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id: 'zz_v', title: 'zz View', layout: 'layers', implicit: false},
    width: 900,
    height: 400,
    rows: [],
    boxes,
    edges,
    badges,
    marks: [],
    legend: [],
  };
}

/** 20 boxes, 15 edges and 5 badges: 40 stops in select mode. */
function forty(): Scene {
  const boxes = Array.from({length: 20}, (_, i) => box(`zz_p${i}`, (i % 5) * 160, Math.floor(i / 5) * 90));
  const edges = Array.from({length: 15}, (_, i) => edge(`zz_e${i}`, `zz_p${i}`, `zz_p${i + 1}`, {x: (i % 5) * 160 + 125, y: Math.floor(i / 5) * 90 + 60, w: 30, h: 18}));
  const badges = Array.from({length: 5}, (_, i) => badge(`zz_h${i}`, `zz_p${i}`, 'zz_p19', {x: i * 160 + 4, y: 30, w: 60, h: 16}));
  return base(boxes, edges, badges);
}

/**
 * A 3 by 3 grid of boxes `zz_<column><row>`, a hub, an edge with its pill between the first two
 * boxes of row 0, one down column 0 between rows 0 and 1 and one between rows 1 and 2, and a badge
 * at the bottom of box c2r0: 14 stops.
 */
function grid(): Scene {
  const boxes: SceneBox[] = [];
  for (let r = 0; r < 3; r += 1) for (let c = 0; c < 3; c += 1) boxes.push(box(`zz_c${c}r${r}`, c * 200, r * 150));
  boxes.push(box('zz_hub', 600, 150, {hub: true}));
  const edges = [
    edge('zz_c0r0->zz_c1r0', 'zz_c0r0', 'zz_c1r0', {x: 140, y: 15, w: 40, h: 18}),
    edge('zz_c0r0->zz_c0r1', 'zz_c0r0', 'zz_c0r1', {x: 30, y: 90, w: 60, h: 18}),
    edge('zz_c0r1->zz_c0r2', 'zz_c0r1', 'zz_c0r2', {x: 30, y: 240, w: 60, h: 18}),
  ];
  return base(boxes, edges, [badge('zz_c2r0->zz_hub', 'zz_c2r0', 'zz_hub', {x: 404, y: 30, w: 112, h: 16})]);
}

/** The focusable elements of the drawing: what Tab may reach and what carries a tabindex. */
function stops(container: HTMLElement): Element[] {
  return [...container.querySelectorAll('svg.sa-scene [tabindex], svg.sa-scene a[href]')];
}

function el(container: HTMLElement, id: string, kind = 'box'): HTMLElement {
  const g = container.querySelector(`g.sa-scene__${kind}[data-id="${id}"]`) as HTMLElement;
  expect(g, id).not.toBeNull();
  return (g.closest('a') as HTMLElement | null) ?? g;
}

describe('roving tabindex', () => {
  it('roving:one-stop: 40 stops are one tab stop; 9 or fewer all stay 0', () => {
    const {container} = render(<ui.GraphView data={forty()} interaction="select" />);
    const all = stops(container);
    expect(all.length).toBe(40);
    expect(all.filter((e) => e.getAttribute('tabindex') === '0').length).toBe(1);
    expect(all.filter((e) => e.getAttribute('tabindex') === '-1').length).toBe(39);
    cleanup();
    const nine = base(Array.from({length: 9}, (_, i) => box(`zz_p${i}`, i * 140, 0)));
    const small = render(<ui.GraphView data={nine} interaction="select" />);
    const few = stops(small.container);
    expect(few.length).toBe(9);
    for (const e of few) expect(e.getAttribute('tabindex')).toBe('0');
    cleanup();
    // Navigate mode: 40 boxes that open their focus page are one tab stop too.
    const linked = base(Array.from({length: 40}, (_, i) => box(`zz_p${i}`, (i % 8) * 140, Math.floor(i / 8) * 70, {focus: `/zz/focus/zz_p${i}`})));
    const nav = render(<ui.GraphView data={linked} />);
    const anchors = [...nav.container.querySelectorAll('svg.sa-scene a[href]')];
    expect(anchors.length).toBe(40);
    expect(anchors.filter((a) => a.getAttribute('tabindex') === '0').length).toBe(1);
    expect(anchors.filter((a) => a.getAttribute('tabindex') === '-1').length).toBe(39);
  });

  it('roving:arrows: the arrows move to the nearest stop in their direction, without wrapping; Home and End go to the ends', () => {
    const {container} = render(<ui.GraphView data={grid()} interaction="select" />);
    expect(stops(container).length).toBe(14);
    const start = el(container, 'zz_c1r1');
    act(() => start.focus());
    const press = (key: string) => fireEvent.keyDown(document.activeElement!, {key});
    const at = () => (document.activeElement as Element).getAttribute('data-id');
    expect(at()).toBe('zz_c1r1');
    expect(press('ArrowRight')).toBe(false);
    expect(at()).toBe('zz_c2r1');
    press('ArrowRight');
    expect(at()).toBe('zz_hub');
    // No wrap: nothing lies right of the hub.
    press('ArrowRight');
    expect(at()).toBe('zz_hub');
    press('ArrowLeft');
    press('ArrowLeft');
    expect(at()).toBe('zz_c1r1');
    press('ArrowDown');
    expect(at()).toBe('zz_c1r2');
    press('ArrowDown');
    expect(at()).toBe('zz_c1r2');
    press('ArrowUp');
    press('ArrowUp');
    expect(at()).toBe('zz_c1r0');
    // An edge's pill and a badge are stops on the same keys.
    press('ArrowLeft');
    expect(at()).toBe('zz_c0r0->zz_c1r0');
    press('ArrowLeft');
    expect(at()).toBe('zz_c0r0');
    press('ArrowDown');
    expect(at()).toBe('zz_c0r0->zz_c0r1');
    act(() => el(container, 'zz_c2r0').focus());
    press('ArrowDown');
    expect(at()).toBe('zz_c2r0->zz_hub');
    press('ArrowDown');
    expect(at()).toBe('zz_c2r1');
    expect(press('Home')).toBe(false);
    expect(at()).toBe('zz_c0r0');
    press('End');
    expect(at()).toBe('zz_c2r2');
  });

  it('roving:state: the focused stop is the tab stop; arrows leave aria-pressed; Enter and Space emit; ghosts and side boxes are no stops', () => {
    const onSelect = vi.fn<(s: Selection) => void>();
    const s = grid();
    s.boxes.push(box('zz_ghost', 0, 360, {ghost: true}), box('side:zz_callers:k', 200, 360, {container: true}));
    const {container} = render(<ui.GraphView data={s} interaction="select" onSelect={onSelect} selected={[{kind: 'part', id: 'zz_c0r0'}]} />);
    const tabbed = () => stops(container).filter((e) => e.getAttribute('tabindex') === '0');
    expect(tabbed().length).toBe(1);
    const target = el(container, 'zz_c2r2');
    act(() => target.focus());
    expect(tabbed()).toEqual([target]);
    const pressed = () => stops(container).map((e) => `${e.getAttribute('data-id')} ${e.getAttribute('aria-pressed')}`);
    const was = pressed();
    fireEvent.keyDown(target, {key: 'ArrowUp'});
    expect(document.activeElement).not.toBe(target);
    expect(tabbed()).toEqual([document.activeElement]);
    expect(pressed()).toEqual(was);
    expect(onSelect).not.toHaveBeenCalled();
    fireEvent.keyDown(document.activeElement!, {key: 'Enter'});
    fireEvent.keyDown(document.activeElement!, {key: ' '});
    expect(onSelect.mock.calls.map(([x]) => x)).toEqual([
      {kind: 'part', id: 'zz_c2r1'},
      {kind: 'part', id: 'zz_c2r1'},
    ]);
    for (const id of ['zz_ghost', 'side:zz_callers:k']) {
      const g = container.querySelector(`g.sa-scene__box[data-id="${id}"]`)!;
      expect(g.hasAttribute('tabindex'), id).toBe(false);
      expect(g.hasAttribute('data-stop'), id).toBe(false);
    }
  });

  it('roving:navigate: in navigate mode a box with a focus page is a stop and keeps its link for Enter', () => {
    const boxes = Array.from({length: 14}, (_, i) => box(`zz_p${i}`, (i % 7) * 140, Math.floor(i / 7) * 80, {focus: `/zz/focus/zz_p${i}`}));
    const {container} = render(<ui.GraphView data={base(boxes)} />);
    const first = el(container, 'zz_p0');
    expect(first.tagName.toLowerCase()).toBe('a');
    expect(first.getAttribute('tabindex')).toBe('0');
    act(() => first.focus());
    fireEvent.keyDown(first, {key: 'ArrowRight'});
    const next = document.activeElement as Element;
    expect(next.tagName.toLowerCase()).toBe('a');
    expect(next.getAttribute('href')).toBe('/zz/focus/zz_p1');
    expect(next.getAttribute('tabindex')).toBe('0');
    expect(first.getAttribute('tabindex')).toBe('-1');
    // Enter is the link's own: the drawing does not take it.
    expect(fireEvent.keyDown(next, {key: 'Enter'})).toBe(true);
  });
});
