/**
 * story:graph-viewport: following a part keeps it, its neighbours and the links between them, and
 * dims every other box, edge and badge (D525, D526). The element follows what the host selected
 * (`follow`); the docs site has a Follow toggle that selects in place and links the part's page.
 * Hand-written scenes of invented words; the frame's size is stubbed where a toolbar is needed.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import {neighbourhood} from '../src/follow.js';
import * as ui from '../src/index.js';
import type {Scene, SceneBadge, SceneBox, SceneEdge} from '../src/index.js';

const restore: (() => void)[] = [];

afterEach(() => {
  cleanup();
  while (restore.length > 0) restore.pop()!();
});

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

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: id, x, y: 40, w: 100, h: 48, ...extra};
}

function edge(from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {id: `${from}->${to}`, from, to, label: 'zz_calls', points: [[0, 0], [10, 10]], label_at: {x: 0, y: 0, w: 40, h: 18}, findings: [], title: `${from}->${to}`, ...extra};
}

function badge(from: string, to: string): SceneBadge {
  return {id: `${from}->${to}`, from, to, label: 'zz_uses', at: {x: 0, y: 0, w: 40, h: 16}, findings: [], title: `${from}->${to}`};
}

function scene(boxes: SceneBox[], edges: SceneEdge[], badges: SceneBadge[] = []): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id: 'zz_v', title: 'zz View', layout: 'layers', implicit: false},
    width: 1200,
    height: 200,
    rows: [],
    boxes,
    edges,
    badges,
    marks: [],
    legend: [],
  };
}

/** Boxes A, X, B, C and a hub; edges A->X, X->B, B->C; a badge X->hub. */
function chain(): Scene {
  return scene(
    [box('zz_a', 0, {focus: '/zz/focus/zz_a'}), box('zz_x', 150, {focus: '/zz/focus/zz_x'}), box('zz_b', 300, {focus: '/zz/focus/zz_b'}), box('zz_c', 450, {focus: '/zz/focus/zz_c'}), box('zz_hub', 600, {hub: true})],
    [edge('zz_a', 'zz_x'), edge('zz_x', 'zz_b'), edge('zz_b', 'zz_c')],
    [badge('zz_x', 'zz_hub')],
  );
}

const ids = (s: Scene, kept: ReturnType<typeof neighbourhood>) => ({
  boxes: s.boxes.filter((_, i) => kept.boxes.has(i)).map((b) => b.id),
  edges: s.edges.filter((_, i) => kept.edges.has(i)).map((e) => e.id),
  badges: (s.badges ?? []).filter((_, i) => kept.badges.has(i)).map((h) => h.id),
});

function dimmed(container: HTMLElement): string[] {
  return [...container.querySelectorAll('[class*="--dim"]')].map((e) => `${e.getAttribute('class')!.split(' ')[0]} ${e.getAttribute('data-id')}`);
}

describe('follow', () => {
  it('follow:set: X keeps A, X, B, the hub, A->X, X->B and the badge, and dims C and B->C', () => {
    const s = chain();
    expect(ids(s, neighbourhood(s, ['zz_x']))).toEqual({
      boxes: ['zz_a', 'zz_x', 'zz_b', 'zz_hub'],
      edges: ['zz_a->zz_x', 'zz_x->zz_b'],
      badges: ['zz_x->zz_hub'],
    });
    const {container} = render(<ui.GraphView data={s} interaction="select" follow selected={[{kind: 'part', id: 'zz_x'}]} />);
    expect(dimmed(container).sort()).toEqual(['sa-scene__box zz_c', 'sa-scene__edge zz_b->zz_c']);
  });

  it('follow:parent: a kept child keeps its container box', () => {
    const s = scene(
      [box('zz_k', 0, {container: true}), box('zz_a', 10, {parent: 'zz_k'}), box('zz_x', 300), box('zz_far', 600)],
      [edge('zz_a', 'zz_x'), edge('zz_far', 'zz_far')],
    );
    expect(ids(s, neighbourhood(s, ['zz_x'])).boxes).toEqual(['zz_k', 'zz_a', 'zz_x']);
  });

  it('follow:group: a group box that holds the part is kept; a rolled-up edge follows its end boxes only', () => {
    const s = scene(
      [box('group:zz_g', 0, {members: ['zz_x', 'zz_y']}), box('zz_e', 200), box('zz_region', 400, {collapsed: {parts: 2, view: 'zz_v/zz_region', findings: []}}), box('zz_d', 600)],
      [edge('group:zz_g', 'zz_e'), edge('zz_region', 'zz_d', {count: 2, links: ['zz_x->zz_d', 'zz_q->zz_d']})],
    );
    expect(ids(s, neighbourhood(s, ['zz_x']))).toEqual({boxes: ['group:zz_g', 'zz_e'], edges: ['group:zz_g->zz_e'], badges: []});
  });

  it('follow:off: without follow, or with nothing selected, nothing is dimmed', () => {
    const s = chain();
    const plain = render(<ui.GraphView data={s} interaction="select" selected={[{kind: 'part', id: 'zz_x'}]} />);
    expect(dimmed(plain.container)).toEqual([]);
    const classes = [...plain.container.querySelectorAll('g[data-id]')].map((g) => g.getAttribute('class'));
    cleanup();
    const none = render(<ui.GraphView data={s} interaction="select" follow selected={[]} />);
    expect(dimmed(none.container)).toEqual([]);
    cleanup();
    const nav = render(<ui.GraphView data={s} />);
    expect(dimmed(nav.container)).toEqual([]);
    cleanup();
    const again = render(<ui.GraphView data={s} interaction="select" follow={false} selected={[{kind: 'part', id: 'zz_x'}]} />);
    expect([...again.container.querySelectorAll('g[data-id]')].map((g) => g.getAttribute('class'))).toEqual(classes);
  });

  it('follow:docs: the Follow toggle is pressed, drops the box links, and captions a link to the part page; off, the page is as before', () => {
    stubFrame(823);
    const {container} = render(<ui.GraphView data={chain()} />);
    const before = container.innerHTML;
    const toggle = container.querySelector('.sa-graph__tools button[aria-label="Follow"]') as HTMLButtonElement;
    expect(toggle).not.toBeNull();
    expect(toggle.getAttribute('aria-pressed')).toBe('false');
    expect(container.querySelectorAll('svg.sa-scene a[href^="/zz/focus/"]').length).toBe(4);
    fireEvent.click(toggle);
    expect(toggle.getAttribute('aria-pressed')).toBe('true');
    expect(container.querySelectorAll('svg.sa-scene a').length).toBe(0);
    fireEvent.click(container.querySelector('g.sa-scene__box[data-id="zz_x"]')!);
    const caption = container.querySelector('.sa-graph__follow')!;
    expect(caption).not.toBeNull();
    const link = caption.querySelector('a')!;
    expect(link.getAttribute('href')).toBe('/zz/focus/zz_x');
    expect(link.textContent).toBe('open its page');
    expect(caption.textContent).toContain('zz_x');
    expect(dimmed(container).sort()).toEqual(['sa-scene__box zz_c', 'sa-scene__edge zz_b->zz_c']);
    fireEvent.click(toggle);
    expect(toggle.getAttribute('aria-pressed')).toBe('false');
    expect(container.innerHTML).toBe(before);
  });
});
