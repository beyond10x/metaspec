/**
 * story:graph-viewport: a drawing opens fitted to the width of its frame, but never below the
 * scale at which 11 px text draws at 12 px (D520); ctrl or meta and the wheel, the keys `+`, `-`
 * and `0` and three buttons zoom it; one transform of a world group moves it, written without a
 * render (D522). With no measured frame (jsdom, a server render) the drawing is as before.
 * Hand-written scenes of invented words; the frame's size is stubbed.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {Profiler} from 'react';
import {hydrateRoot} from 'react-dom/client';
import {renderToString} from 'react-dom/server';
import {act} from 'react';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import {KEEP_PX, limits, MAX_SCALE, openScale, zoomAt, type View} from '../src/viewport.js';
import type {Scene, SceneBox, SceneEdge} from '../src/index.js';

const FLOOR = 12 / 11;

const restore: (() => void)[] = [];

afterEach(() => {
  cleanup();
  while (restore.length > 0) restore.pop()!();
  vi.restoreAllMocks();
});

/** The frame (`.sa-graph__frame`) measures `w` by `h` px; every other element 0, as in jsdom. */
function stubFrame(w: number, h = 400): void {
  for (const [prop, value] of [
    ['clientWidth', w],
    ['clientHeight', h],
  ] as const) {
    const was = Object.getOwnPropertyDescriptor(Element.prototype, prop)!;
    Object.defineProperty(Element.prototype, prop, {
      configurable: true,
      get(this: Element) {
        return this.classList?.contains('sa-graph__frame') ? value : 0;
      },
    });
    restore.push(() => Object.defineProperty(Element.prototype, prop, was));
  }
}

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 120, h: 48, ...extra};
}

function edge(id: string, from: string, to: string, x: number, y: number): SceneEdge {
  return {id, from, to, label: 'zz_calls', points: [[x, y], [x + 60, y]], label_at: {x, y: y - 9, w: 60, h: 18}, findings: [], title: id};
}

/** A row of `n` boxes, `width` px wide in all. */
function scene(width: number, n = 5, height = 240): Scene {
  const step = (width - 20) / n;
  const boxes = Array.from({length: n}, (_, i) => box(`zz_p${i}`, 10 + i * step, 40, {focus: `/zz/focus/zz_p${i}`}));
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id: 'zz_v', title: 'zz View', layout: 'layers', implicit: false},
    width,
    height,
    rows: [{title: 'zz band', y: 4, h: 120}],
    boxes,
    edges: boxes.slice(1).map((b, i) => edge(`zz_p${i}->${b.id}`, `zz_p${i}`, b.id, boxes[i].x + 120, 64)),
    marks: [],
    legend: [],
  };
}

/** The scale and translation of the world group: `translate(x y) scale(s)`. */
function world(container: HTMLElement): View {
  const g = container.querySelector('g.sa-scene__world');
  expect(g, 'the world group').not.toBeNull();
  const m = /^translate\((-?[\d.]+)[ ,](-?[\d.]+)\) scale\(([\d.]+)\)$/.exec(g!.getAttribute('transform') ?? '');
  expect(m, `transform ${g!.getAttribute('transform')}`).not.toBeNull();
  return {x: Number(m![1]), y: Number(m![2]), s: Number(m![3])};
}

function frameOf(container: HTMLElement): HTMLElement {
  return container.querySelector('.sa-graph__frame') as HTMLElement;
}

describe('viewport', () => {
  it('viewport:fit: a wide scene opens at the floor 12/11, not at its fit; a narrow one at the floor, not panned', () => {
    stubFrame(823);
    const wide = render(<ui.GraphView data={scene(1487)} />);
    const v = world(wide.container);
    expect(v.s).toBeCloseTo(FLOOR, 3);
    expect(v.s).not.toBeCloseTo(823 / 1487, 2);
    expect([v.x, v.y]).toEqual([0, 0]);
    cleanup();
    const narrow = render(<ui.GraphView data={scene(600)} />);
    expect(world(narrow.container).s).toBeCloseTo(FLOOR, 3);
    cleanup();
    restore.pop()!();
    restore.pop()!();
    stubFrame(700);
    const near = render(<ui.GraphView data={scene(650)} />);
    const n = world(near.container);
    expect(n.s).toBeCloseTo(Math.max(FLOOR, 1), 3);
    expect([n.x, n.y]).toEqual([0, 0]);
    // The pure form: open = max(floor, min(fit, 1)).
    expect(openScale(823, 1487, 12)).toBeCloseTo(FLOOR, 6);
    expect(openScale(823, 600, 12)).toBeCloseTo(FLOOR, 6);
    expect(openScale(700, 650, 12)).toBeCloseTo(FLOOR, 6);
  });

  it('viewport:no-measure: with no measured frame the svg keeps its size, no toolbar, no world transform', () => {
    const s = scene(1487);
    const {container} = render(<ui.GraphView data={s} />);
    const svg = container.querySelector('svg.sa-scene')!;
    expect(svg.getAttribute('width')).toBe(String(s.width));
    expect(svg.getAttribute('height')).toBe(String(s.height));
    expect(svg.getAttribute('viewBox')).toBe(`0 0 ${s.width} ${s.height}`);
    expect(container.querySelector('.sa-graph__tools')).toBeNull();
    expect(container.querySelector('.sa-scene__world')).toBeNull();
    expect(container.querySelector('[transform]')).toBeNull();
    expect(frameOf(container).className).toBe('sa-graph__frame');
  });

  it('viewport:zoom-keys: + multiplies the scale by 1.25 up to 4, - stops at the floor, 0 returns to the open scale', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={scene(1487)} />);
    const frame = frameOf(container);
    const open = world(container).s;
    fireEvent.keyDown(frame, {key: '+'});
    expect(world(container).s).toBeCloseTo(open * 1.25, 3);
    fireEvent.keyDown(frame, {key: '='});
    expect(world(container).s).toBeCloseTo(open * 1.25 * 1.25, 3);
    for (let i = 0; i < 12; i += 1) fireEvent.keyDown(frame, {key: '+'});
    expect(world(container).s).toBeCloseTo(MAX_SCALE, 6);
    for (let i = 0; i < 20; i += 1) fireEvent.keyDown(frame, {key: '-'});
    expect(world(container).s).toBeCloseTo(FLOOR, 3);
    fireEvent.keyDown(frame, {key: '+'});
    fireEvent.keyDown(frame, {key: '+'});
    fireEvent.keyDown(frame, {key: '0'});
    expect(world(container)).toEqual({s: world(container).s, x: 0, y: 0});
    expect(world(container).s).toBeCloseTo(open, 6);
    // A key with ctrl or meta is the browser's (its own zoom); the drawing leaves it.
    fireEvent.keyDown(frame, {key: '+', ctrlKey: true});
    expect(world(container).s).toBeCloseTo(open, 6);
  });

  it('viewport:zoom-about: zoomAt keeps the scene point under the cursor and keeps 64 px of the scene in view', () => {
    const frame = {w: 823, h: 400};
    const size = {w: 1487, h: 600};
    const lim = limits(frame, size, 12);
    let v: View = {s: lim.open, x: 0, y: 0};
    for (const [cx, cy] of [
      [100, 50],
      [411.5, 200],
      [700, 333],
    ]) {
      const before = [(cx - v.x) / v.s, (cy - v.y) / v.s];
      v = zoomAt(v, 1.25, cx, cy, frame, size, lim);
      const after = [(cx - v.x) / v.s, (cy - v.y) / v.s];
      expect(after[0]).toBeCloseTo(before[0], 6);
      expect(after[1]).toBeCloseTo(before[1], 6);
    }
    // Pushed far out at both sides, 64 px of the scene stay in the frame.
    for (const [cx, cy] of [
      [1e6, 1e6],
      [-1e6, -1e6],
    ]) {
      const far = zoomAt({s: 2, x: cx, y: cy}, 1, 0, 0, frame, size, lim);
      expect(far.x).toBeLessThanOrEqual(frame.w - KEEP_PX);
      expect(far.x + size.w * far.s).toBeGreaterThanOrEqual(KEEP_PX);
      expect(far.y).toBeLessThanOrEqual(frame.h - KEEP_PX);
      expect(far.y + size.h * far.s).toBeGreaterThanOrEqual(KEEP_PX);
    }
  });

  it('viewport:tools: zoom in, zoom out and fit are native buttons that do what their keys do, aria-disabled at the ends (D550)', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={scene(1487)} interaction="select" />);
    const tools = container.querySelector('.sa-graph__tools')!;
    expect(tools).not.toBeNull();
    const buttons = [...tools.querySelectorAll('button')];
    expect(buttons.map((b) => b.getAttribute('aria-label'))).toEqual(['Zoom in', 'Zoom out', 'Fit']);
    for (const b of buttons) expect(b.getAttribute('type')).toBe('button');
    const [zin, zout, fit] = buttons;
    // Off is aria-disabled="true", never native disabled, so a button keeps the keyboard focus.
    const off = (b: HTMLButtonElement) => {
      expect(b.disabled).toBe(false);
      return b.getAttribute('aria-disabled') === 'true';
    };
    const open = world(container).s;
    expect(off(zout)).toBe(true);
    expect(off(zin)).toBe(false);
    fireEvent.click(zout);
    expect(world(container).s).toBeCloseTo(open, 6);
    fireEvent.click(zin);
    expect(world(container).s).toBeCloseTo(open * 1.25, 3);
    expect(off(zout)).toBe(false);
    expect(zout.hasAttribute('aria-disabled')).toBe(false);
    fireEvent.click(zout);
    expect(world(container).s).toBeCloseTo(open, 3);
    expect(off(zout)).toBe(true);
    for (let i = 0; i < 12; i += 1) fireEvent.click(zin);
    expect(world(container).s).toBeCloseTo(MAX_SCALE, 6);
    expect(off(zin)).toBe(true);
    act(() => zin.focus());
    fireEvent.click(zin);
    expect(world(container).s).toBeCloseTo(MAX_SCALE, 6);
    expect(document.activeElement).toBe(zin);
    fireEvent.click(fit);
    expect(world(container)).toEqual({s: world(container).s, x: 0, y: 0});
    expect(world(container).s).toBeCloseTo(open, 6);
  });

  it('viewport:no-render: a wheel or key zoom changes only attributes of the svg and the world group, with no render', () => {
    stubFrame(823);
    let renders = 0;
    const {container} = render(
      <Profiler id="zz" onRender={() => (renders += 1)}>
        <ui.GraphView data={scene(1487)} />
      </Profiler>,
    );
    const frame = frameOf(container);
    // One step in first, so the steps observed below cross no end and toggle no button.
    fireEvent.keyDown(frame, {key: '+'});
    const drawn = renders;
    const svg = container.querySelector('svg.sa-scene')!;
    const g = container.querySelector('g.sa-scene__world')!;
    const before = world(container).s;
    const observer = new MutationObserver(() => undefined);
    observer.observe(container, {subtree: true, attributes: true, childList: true, characterData: true});
    fireEvent.wheel(frame, {deltaY: -100, ctrlKey: true, clientX: 200, clientY: 100});
    fireEvent.wheel(frame, {deltaY: -100, metaKey: true, clientX: 300, clientY: 100});
    fireEvent.keyDown(frame, {key: '+'});
    fireEvent.keyDown(frame, {key: '-'});
    const records = observer.takeRecords();
    observer.disconnect();
    expect(world(container).s).toBeGreaterThan(before);
    expect(records.length).toBeGreaterThan(0);
    for (const r of records) {
      expect(r.type).toBe('attributes');
      expect(r.target === svg || r.target === g, `${(r.target as Element).tagName} ${r.attributeName}`).toBe(true);
    }
    expect(renders).toBe(drawn);
    // A plain wheel is the page's: it scrolls the page and zooms nothing.
    const s = world(container).s;
    const plain = fireEvent.wheel(frame, {deltaY: -100});
    expect(plain).toBe(true);
    expect(world(container).s).toBe(s);
  });

  it('viewport:min-label: every scale the clamp allows draws 11 px text at 12 px or more; minLabelPx 0 lets it go below', () => {
    const frame = {w: 823, h: 400};
    const size = {w: 1487, h: 600};
    const lim = limits(frame, size, 12);
    expect(lim.min * 11).toBeGreaterThanOrEqual(12 - 1e-9);
    let v: View = {s: lim.open, x: 0, y: 0};
    for (const f of [0.5, 0.8, 0.1, 3, 0.01, 1.25, 1 / 1.25, 0.9, 0.2]) {
      v = zoomAt(v, f, 400, 200, frame, size, lim);
      expect(v.s * 11).toBeGreaterThanOrEqual(12 - 1e-9);
    }
    const off = limits(frame, size, 0);
    expect(off.min).toBeLessThan(FLOOR);
    expect(zoomAt({s: off.open, x: 0, y: 0}, 0.5, 0, 0, frame, size, off).s).toBeLessThan(FLOOR);
    stubFrame(823);
    const {container} = render(<ui.GraphView data={scene(1487)} minLabelPx={0} />);
    expect(world(container).s).toBeCloseTo(823 / 1487, 3);
  });

  it('viewport:static: a server render is the drawing as before: no script, no world, no toolbar, no roving, and it hydrates', async () => {
    for (const s of [scene(1487), scene(2400, 40)]) {
      const html = renderToString(<ui.GraphView data={s} />);
      expect(html).not.toContain('<script');
      expect(html).not.toContain('sa-scene__world');
      expect(html).not.toContain('sa-graph__tools');
      expect(html).not.toContain('tabindex="-1"');
      expect(html).not.toContain('data-stop');
      expect(html).toContain(`viewBox="0 0 ${s.width} ${s.height}"`);
      expect(html).toContain(`width="${s.width}"`);
      const host = document.createElement('div');
      host.innerHTML = html;
      document.body.append(host);
      const errors: unknown[] = [];
      let root: ReturnType<typeof hydrateRoot> | undefined;
      await act(async () => {
        root = hydrateRoot(host, <ui.GraphView data={s} />, {onRecoverableError: (e) => errors.push(e)});
      });
      expect(errors).toEqual([]);
      act(() => root!.unmount());
      host.remove();
    }
  });
});
