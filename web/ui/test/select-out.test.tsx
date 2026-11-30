/**
 * story:graph-select-out: in select mode (`interaction="select"`) a drawing or a matrix opens
 * nothing itself; a click, Enter or Space on a part, an edge or a badge calls `onSelect` with what
 * was selected, and `selected` marks what the host names. The default mode is navigate, as before.
 * Stubbed scenes only.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import type {GraphSwitchData, MatrixHead, Scene, SceneBadge, SceneBox, SceneEdge, Selection} from '../src/index.js';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {
    id, label: id, lines: [], colour: 'slate', group: 'g', container: false, on_border: false, ghost: false,
    findings: [], title: id, x, y, w: 80, h: 40, ...extra,
  };
}

function edge(id: string, from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {
    id, from, to, label: id, points: [[40, 40], [40, 100]], label_at: {x: 20, y: 60, w: 40, h: 18}, findings: [], title: id,
    ...extra,
  };
}

function badge(id: string, from: string, to: string): SceneBadge {
  return {id, from, to, label: 'call', at: {x: 210, y: 25, w: 50, h: 18}, findings: [], title: id};
}

/** A view with a part that has a focus page, a hub with a badge, a collapsed region, a ghost, a rolled-up edge and a finding mark. */
function scene(): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'd/x.yaml',
    view: {id: 'v', title: 'Overview', layout: 'rows', implicit: false},
    width: 600,
    height: 300,
    rows: [],
    boxes: [
      box('p1', 20, 0, {focus: '/x/focus/p1', findings: [1]}),
      box('p2', 20, 100),
      box('p3', 200, 0),
      box('hub', 400, 0, {hub: true}),
      box('r1', 200, 100, {collapsed: {parts: 2, view: 'v/r1', findings: []}}),
      box('nobody', 400, 100, {ghost: true}),
    ],
    edges: [
      edge('p1->p2', 'p1', 'p2'),
      edge('r1~p2', 'r1', 'p2', {count: 2, links: ['a->p2', 'b->p2']}),
      edge('p2->nobody', 'p2', 'nobody'),
    ],
    badges: [badge('p3->hub', 'p3', 'hub')],
    marks: [{finding: 1, rule: 'r', gate: true, subject: 'p1', x: 90, y: 5, w: 22}],
    legend: [],
  };
}

/** A sides scene: section containers, two group boxes, a part drawn on both sides. */
function sides(): Scene {
  const b = (id: string, parent: string | undefined, y: number, extra: Partial<SceneBox> = {}) =>
    box(id, 0, y, {parent, container: parent === undefined && id.startsWith('side:'), h: 20, ...extra});
  return {
    format: 'metaspec-scene/1', document: 'd', view: {id: 'focus', title: 'b', layout: 'sides', implicit: false},
    width: 400, height: 200, rows: [],
    boxes: [
      b('side:callers:k1', undefined, 0),
      b('group:i1:k1', 'side:callers:k1', 10, {members: ['w1', 'w3'], lines: ['w1', 'w3']}),
      b('side:callers:k2', undefined, 40),
      b('a', 'side:callers:k2', 70, {lines: ['kind: k2']}),
      b('side:callees:k2', undefined, 0),
      b('a', 'side:callees:k2', 10, {lines: ['kind: k2']}),
      b('b', undefined, 0, {lines: ['3 callers']}),
    ],
    edges: [edge('group:i1:k1->b', 'group:i1:k1', 'b'), edge('a->b', 'a', 'b'), edge('b->a', 'b', 'a')],
    marks: [], legend: [],
  };
}

function head(id: string, extra: Partial<MatrixHead> = {}): MatrixHead {
  return {id, block: 'k', block_label: 'k', colour: 'c1', group: 'k', findings: [], title: id, ...extra};
}

function matrix(): Scene {
  return {
    format: 'metaspec-scene/1', document: 'd', view: {id: 'm', title: 'Matrix', layout: 'matrix', implicit: false},
    width: 0, height: 0, rows: [], boxes: [], edges: [], marks: [], legend: [],
    matrix: {
      targets: [head('t1', {findings: [1]}), head('g1', {collapsed: {parts: 2, view: 'm/g1', findings: [], members: ['m1', 'm2']}})],
      callers: [head('c1')],
      cells: [{caller: 'c1', target: 't1', names: ['call'], links: ['c1->t1'], findings: [1]}],
      parts: [head('lone', {findings: [2]})],
      links: [{id: 'c1->out', from: 'c1', to: 'out', label: 'call', findings: [2], title: 'c1->out'}],
      marks: [
        {finding: 1, rule: 'r', gate: true, subject: 't1'},
        {finding: 2, rule: 'r', gate: false, subject: 'lone'},
      ],
    },
  };
}

function drawn(container: HTMLElement, id: string, kind = 'box'): Element[] {
  return [...container.querySelectorAll(`g.sa-scene__${kind}`)].filter((g) => g.getAttribute('data-id') === id);
}

/** The markup with the drawing's own id prefix (from `useId`, which differs between two renders) as `P`. */
function norm(html: string): string {
  const p = /id="(sa-g[^"]*)-t"/.exec(html)?.[1];
  return p ? html.split(p).join('P') : html;
}

function select(data: Scene, selected?: {kind: 'part' | 'link'; id: string}[]) {
  const onSelect = vi.fn<(s: Selection) => void>();
  const view = render(<ui.GraphView data={data} interaction="select" onSelect={onSelect} selected={selected} />);
  return {...view, onSelect};
}

describe('select mode of GraphView (story:graph-select-out)', () => {
  it('row 1: a click on a part box emits that part once', () => {
    const {container, onSelect} = select(scene());
    fireEvent.click(drawn(container, 'p2')[0]);
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onSelect).toHaveBeenCalledWith({kind: 'part', id: 'p2'});
    onSelect.mockClear();
    // A click on the box's label reaches the box.
    fireEvent.click(drawn(container, 'p1')[0].querySelector('text')!);
    expect(onSelect.mock.calls).toEqual([[{kind: 'part', id: 'p1'}]]);
  });

  it('row 2: a click on an edge and on a hub badge emits that link once', () => {
    const {container, onSelect} = select(scene());
    fireEvent.click(drawn(container, 'p1->p2', 'edge')[0].querySelector('path')!);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'p1->p2'}]]);
    onSelect.mockClear();
    fireEvent.click(drawn(container, 'p1->p2', 'edge')[0].querySelector('rect.sa-scene__pill')!);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'p1->p2'}]]);
    onSelect.mockClear();
    fireEvent.click(drawn(container, 'p3->hub', 'badge')[0]);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'p3->hub'}]]);
    // A click on the badge is not also a click on its caller's box.
    expect(onSelect).toHaveBeenCalledTimes(1);
  });

  it('row 2: an edge has a wide hit path along its drawn path', () => {
    const {container} = select(scene());
    const edges = [...container.querySelectorAll('g.sa-scene__edge')];
    const hits = [...container.querySelectorAll('path.sa-scene__edge-hit')];
    expect(hits).toHaveLength(edges.length);
    edges.forEach((g, i) => {
      expect(hits[i].getAttribute('d'), g.getAttribute('data-id')!).toBe(g.querySelector('path')!.getAttribute('d'));
      expect(hits[i].getAttribute('marker-end')).toBeNull();
    });
  });

  it('row 3: a rolled-up edge emits its id and the links it stands for', () => {
    const {container, onSelect} = select(scene());
    fireEvent.click(drawn(container, 'r1~p2', 'edge')[0]);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'r1~p2', links: ['a->p2', 'b->p2']}]]);
  });

  it('row 4: the drawing holds no link, and no click changes the address or opens a window', () => {
    const open = vi.spyOn(window, 'open').mockImplementation(() => null);
    const before = window.location.href;
    const {container, onSelect} = select(scene());
    expect(container.querySelectorAll('a').length).toBe(0);
    expect(container.querySelectorAll('[href]').length).toBe(0);
    expect([...container.querySelectorAll('*')].filter((el) => [...el.attributes].some((a) => a.name.endsWith('href')))).toEqual([]);
    for (const el of container.querySelectorAll('svg *')) fireEvent.click(el);
    // The part with a focus page, the collapsed region and the finding mark were among them.
    expect(onSelect).toHaveBeenCalledWith({kind: 'part', id: 'p1'});
    expect(onSelect).toHaveBeenCalledWith({kind: 'part', id: 'r1'});
    expect(container.querySelector('.sa-scene__mark')).not.toBeNull();
    expect(window.location.href).toBe(before);
    expect(window.location.hash).toBe('');
    expect(open).not.toHaveBeenCalled();
  });

  it('row 5: the default mode is navigate, unchanged, and emits nothing', () => {
    const onSelect = vi.fn();
    const plain = norm(render(<ui.GraphView data={scene()} />).container.innerHTML);
    cleanup();
    const nav = render(<ui.GraphView data={scene()} interaction="navigate" onSelect={onSelect} selected={[{kind: 'part', id: 'p1'}]} />);
    expect(norm(nav.container.innerHTML)).toBe(plain);
    expect(nav.container.querySelector('a[href="/x/focus/p1"]')).not.toBeNull();
    expect(nav.container.querySelector('a[href="#view-v/r1"]')).not.toBeNull();
    expect(nav.container.querySelector('a[href="#finding-1"]')).not.toBeNull();
    expect(nav.container.querySelector('[role="button"]')).toBeNull();
    expect(nav.container.querySelector('path.sa-scene__edge-hit')).toBeNull();
    fireEvent.click(drawn(nav.container, 'p2')[0]);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it('row 6: each part, edge and badge is one button with nothing focusable inside; Enter and Space emit', () => {
    const {container, onSelect} = select(scene());
    const svg = container.querySelector('svg.sa-scene')!;
    expect(svg.getAttribute('role')).not.toBe('img');
    const buttons = [...container.querySelectorAll('[role="button"]')];
    // p1, p2, p3, hub, r1; three edges; one badge. The ghost is not a button.
    expect(buttons.map((b) => b.getAttribute('data-id'))).toEqual(['p1', 'p2', 'p3', 'hub', 'r1', 'p3->hub', 'p1->p2', 'r1~p2', 'p2->nobody']);
    for (const b of buttons) {
      expect(b.getAttribute('tabindex'), b.getAttribute('data-id')!).toBe('0');
      expect(b.querySelector('[tabindex], a, button, [role="button"]'), b.getAttribute('data-id')!).toBeNull();
      expect(b.getAttribute('aria-pressed')).toBe('false');
    }
    fireEvent.keyDown(drawn(container, 'p2')[0], {key: 'Enter'});
    fireEvent.keyDown(drawn(container, 'p1->p2', 'edge')[0], {key: ' '});
    fireEvent.keyDown(drawn(container, 'p3->hub', 'badge')[0], {key: 'Enter'});
    fireEvent.keyDown(drawn(container, 'r1~p2', 'edge')[0], {key: ' '});
    fireEvent.keyDown(drawn(container, 'p2')[0], {key: 'a'});
    expect(onSelect.mock.calls).toEqual([
      [{kind: 'part', id: 'p2'}],
      [{kind: 'link', id: 'p1->p2'}],
      [{kind: 'link', id: 'p3->hub'}],
      [{kind: 'link', id: 'r1~p2', links: ['a->p2', 'b->p2']}],
    ]);
  });

  it('row 7: a ghost and a side container emit nothing; a group box emits its members', () => {
    const one = select(scene());
    fireEvent.click(drawn(one.container, 'nobody')[0]);
    expect(one.onSelect).not.toHaveBeenCalled();
    expect(drawn(one.container, 'nobody')[0].getAttribute('role')).toBeNull();
    cleanup();
    const two = select(sides());
    for (const id of ['side:callers:k1', 'side:callers:k2', 'side:callees:k2']) {
      const g = drawn(two.container, id)[0];
      expect(g.getAttribute('role'), id).toBeNull();
      expect(g.getAttribute('tabindex'), id).toBeNull();
      fireEvent.click(g);
    }
    expect(two.onSelect).not.toHaveBeenCalled();
    fireEvent.click(drawn(two.container, 'group:i1:k1')[0]);
    expect(two.onSelect.mock.calls).toEqual([[{kind: 'part', id: 'group:i1:k1', members: ['w1', 'w3']}]]);
  });

  it('row 7: a group of parts outside a region emits its members', () => {
    const s = scene();
    s.boxes.push(box('group:k', 20, 200, {collapsed: {parts: 2, view: 'v/group:k', findings: [], members: ['m1', 'm2']}}));
    const {container, onSelect} = select(s);
    fireEvent.click(drawn(container, 'group:k')[0]);
    expect(onSelect.mock.calls).toEqual([[{kind: 'part', id: 'group:k', members: ['m1', 'm2']}]]);
  });

  it('row 8: a part drawn twice emits one event per click, and selected marks both', () => {
    const {container, onSelect} = select(sides(), [{kind: 'part', id: 'a'}]);
    const twice = drawn(container, 'a');
    expect(twice).toHaveLength(2);
    for (const g of twice) {
      expect(g.getAttribute('aria-pressed')).toBe('true');
      expect(g.classList.contains('sa-scene__box--selected')).toBe(true);
    }
    fireEvent.click(twice[1]);
    expect(onSelect.mock.calls).toEqual([[{kind: 'part', id: 'a'}]]);
  });

  it('row 9: selected marks the named parts and links; changing it emits nothing', () => {
    const onSelect = vi.fn();
    const data = scene();
    const view = render(
      <ui.GraphView data={data} interaction="select" onSelect={onSelect} selected={[{kind: 'part', id: 'p2'}, {kind: 'link', id: 'p1->p2'}]} />,
    );
    const pressed = () => [...view.container.querySelectorAll('[aria-pressed="true"]')].map((g) => g.getAttribute('data-id'));
    expect(pressed()).toEqual(['p2', 'p1->p2']);
    expect(drawn(view.container, 'p2')[0].classList.contains('sa-scene__box--selected')).toBe(true);
    expect(drawn(view.container, 'p1->p2', 'edge')[0].classList.contains('sa-scene__edge--selected')).toBe(true);
    expect(drawn(view.container, 'p1')[0].classList.contains('sa-scene__box--selected')).toBe(false);
    // A part id is not a link id: kinds do not mix.
    view.rerender(<ui.GraphView data={data} interaction="select" onSelect={onSelect} selected={[{kind: 'link', id: 'p2'}, {kind: 'link', id: 'p3->hub'}]} />);
    expect(pressed()).toEqual(['p3->hub']);
    expect(drawn(view.container, 'p3->hub', 'badge')[0].classList.contains('sa-scene__badge--selected')).toBe(true);
    view.rerender(<ui.GraphView data={data} interaction="select" onSelect={onSelect} />);
    expect(pressed()).toEqual([]);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it('row 10: a matrix in select mode draws no link; heads and listed parts emit part, listed links emit link', () => {
    const {container, onSelect} = select(matrix(), [{kind: 'part', id: 't1'}]);
    expect(container.querySelectorAll('a').length).toBe(0);
    expect(container.querySelectorAll('[href]').length).toBe(0);
    const button = (id: string) => [...container.querySelectorAll('button')].find((b) => b.textContent === id)!;
    expect(button('t1').getAttribute('aria-pressed')).toBe('true');
    expect(button('c1').getAttribute('aria-pressed')).toBe('false');
    fireEvent.click(button('t1'));
    fireEvent.click(button('c1'));
    fireEvent.click(button('g1'));
    fireEvent.click(button('lone'));
    fireEvent.click(button('c1->out'));
    // A cell is inert.
    fireEvent.click(container.querySelector('td.sa-matrix__cell')!);
    expect(onSelect.mock.calls).toEqual([
      [{kind: 'part', id: 't1'}],
      [{kind: 'part', id: 'c1'}],
      [{kind: 'part', id: 'g1', members: ['m1', 'm2']}],
      [{kind: 'part', id: 'lone'}],
      [{kind: 'link', id: 'c1->out'}],
    ]);
    // The finding marks still show, without a link: on the head t1, in its cell, on the listed part and the listed link.
    expect(container.querySelectorAll('.sa-badge').length).toBe(4);
  });

  it('row 10: a matrix in the default mode is unchanged', () => {
    const plain = render(<ui.GraphView data={matrix()} />).container.innerHTML;
    cleanup();
    const nav = render(<ui.GraphView data={matrix()} interaction="navigate" onSelect={() => {}} selected={[{kind: 'part', id: 't1'}]} />);
    expect(nav.container.innerHTML).toBe(plain);
    expect(nav.container.querySelector('a[href="#view-m/g1"]')).not.toBeNull();
    expect(nav.container.querySelector('button')).toBeNull();
  });

  it('row 12: GraphSwitch passes onSelect and selected to the view it shows; switching emits nothing', () => {
    const hubs = scene();
    const flat = {...scene(), view: {...scene().view, id: 'v/edges'}, badges: [], edges: [...scene().edges, edge('p3->hub', 'p3', 'hub')]};
    const data: GraphSwitchData = {views: [hubs, flat]};
    const onSelect = vi.fn();
    const {container} = render(<ui.GraphSwitch data={data} interaction="select" onSelect={onSelect} selected={[{kind: 'link', id: 'p3->hub'}]} />);
    expect(drawn(container, 'p3->hub', 'badge')[0].getAttribute('aria-pressed')).toBe('true');
    fireEvent.click(container.querySelectorAll('button.sa-switch__choice')[1]);
    expect(onSelect).not.toHaveBeenCalled();
    const e = drawn(container, 'p3->hub', 'edge')[0];
    expect(e.getAttribute('aria-pressed')).toBe('true');
    expect(container.querySelectorAll('svg a').length).toBe(0);
    fireEvent.click(e);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'p3->hub'}]]);
  });
});

const site = resolve(process.cwd(), '../../fixtures/expected/site');

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? files(p) : [p];
  });
}

/** Every scene of the committed pages of both fixture packs, each view of a switch on its own. */
function committed(): [string, Scene][] {
  const out: [string, Scene][] = [];
  for (const pack of ['harbor', 'orchard']) {
    const root = join(site, pack, 'pages');
    if (!existsSync(root)) continue;
    for (const file of files(root)) {
      const page = JSON.parse(readFileSync(file, 'utf8'));
      for (const [key, value] of Object.entries(page.data ?? {})) {
        if (!key.startsWith('scene-')) continue;
        const views = 'views' in (value as object) ? (value as GraphSwitchData).views : [value as Scene];
        for (const s of views) out.push([`${pack}/${relative(root, file)} ${key} ${s.view.id}`, s]);
      }
    }
  }
  return out;
}

/** True when `b` comes after `a` in document order, so it is painted above it. */
function after(a: Element, b: Element): boolean {
  return (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
}

describe('select mode after the adversary round (story:graph-select-out, D457 to D459)', () => {
  it('D457: the hit paths lie in one layer beneath the boxes; a click on one emits its edge, and the line and pill stay above the boxes', () => {
    const {container, onSelect} = select(scene());
    const boxes = [...container.querySelectorAll('g.sa-scene__box')];
    const edges = [...container.querySelectorAll('g.sa-scene__edge')];
    const hits = [...container.querySelectorAll('path.sa-scene__edge-hit')];
    expect(hits).toHaveLength(edges.length);
    // One layer: the hit paths share one parent, and none is inside an edge or another button.
    expect(new Set(hits.map((h) => h.parentElement)).size).toBe(1);
    for (const h of hits) expect(h.closest('[role="button"], g.sa-scene__edge')).toBeNull();
    for (const b of boxes) {
      for (const h of hits) expect(after(h, b), `${b.getAttribute('data-id')} above its hit paths`).toBe(true);
      for (const e of edges) expect(after(b, e), `${e.getAttribute('data-id')} above ${b.getAttribute('data-id')}`).toBe(true);
    }
    fireEvent.click(hits[0]);
    fireEvent.click(hits[1]);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'p1->p2'}], [{kind: 'link', id: 'r1~p2', links: ['a->p2', 'b->p2']}]]);
  });

  it('D457: in every committed scene in select mode no hit path is painted above a box or a pill, and each emits its own edge', () => {
    const scenes = committed().filter(([, s]) => !s.matrix);
    expect(scenes.length).toBeGreaterThan(40);
    let checked = 0;
    for (const [where, s] of scenes) {
      const {container} = render(<ui.GraphView data={s} interaction="select" onSelect={() => {}} />);
      const hits = [...container.querySelectorAll('path.sa-scene__edge-hit')];
      const edges = [...container.querySelectorAll('g.sa-scene__edge')];
      expect(hits.length, where).toBe(edges.length);
      const above = [...container.querySelectorAll('g.sa-scene__box, .sa-scene__pill')];
      const covered = hits.flatMap((h) => above.filter((el) => !after(h, el)).map((el) => `${where}: ${el.closest('[data-id]')?.getAttribute('data-id')} under a hit path`));
      expect(covered).toEqual([]);
      cleanup();
      const onSelect = vi.fn<(x: Selection) => void>();
      const again = render(<ui.GraphView data={s} interaction="select" onSelect={onSelect} />);
      [...again.container.querySelectorAll('path.sa-scene__edge-hit')].forEach((h, i) => {
        fireEvent.click(h);
        expect(onSelect.mock.calls.length, where).toBe(i + 1);
        expect(onSelect.mock.calls[i][0].id, where).toBe(s.edges[i].id);
        checked += 1;
      });
      cleanup();
    }
    expect(checked).toBeGreaterThan(100);
  });

  it('D458: a held Enter or Space emits one selection, and each repeated keydown is still default-prevented', () => {
    const {container, onSelect} = select(scene());
    const els = [drawn(container, 'p2')[0], drawn(container, 'p1->p2', 'edge')[0], drawn(container, 'p3->hub', 'badge')[0]];
    for (const el of els) {
      for (const key of ['Enter', ' ']) {
        expect(fireEvent.keyDown(el, {key})).toBe(false);
        for (let i = 0; i < 4; i += 1) expect(fireEvent.keyDown(el, {key, repeat: true}), `${el.getAttribute('data-id')} ${key}`).toBe(false);
        fireEvent.keyUp(el, {key});
      }
    }
    expect(onSelect.mock.calls.map(([s]) => s.id)).toEqual(['p2', 'p2', 'p1->p2', 'p1->p2', 'p3->hub', 'p3->hub']);
  });

  it('D458: a native button of a matrix prevents the default of a repeated Enter or Space, so a held key clicks it once', () => {
    // Chromium clicks a native button on every repeated keydown of a held Enter; the first press
    // keeps its default, which is the click.
    const {container} = select(matrix());
    const buttons = [...container.querySelectorAll('button.sa-matrix__select')];
    expect(buttons.length).toBe(5);
    for (const b of buttons) {
      for (const key of ['Enter', ' ']) {
        expect(fireEvent.keyDown(b, {key}), `${b.textContent} ${key}`).toBe(true);
        expect(fireEvent.keyDown(b, {key, repeat: true}), `${b.textContent} ${key} repeated`).toBe(false);
        fireEvent.keyUp(b, {key});
      }
      expect(fireEvent.keyDown(b, {key: 'Tab', repeat: true})).toBe(true);
    }
  });

  it('D459: selected marks a rolled-up edge or badge by a link it stands for and a group box by a member; kinds do not mix', () => {
    const s = scene();
    s.badges = [{...s.badges![0], id: 'p3~hub', count: 2, links: ['p3->hub', 'p4->hub']}];
    s.boxes.push(box('group:k', 20, 200, {collapsed: {parts: 2, view: 'v/group:k', findings: [], members: ['m1', 'm2']}}));
    const onSelect = vi.fn();
    const view = render(<ui.GraphView data={s} interaction="select" onSelect={onSelect} selected={[{kind: 'link', id: 'b->p2'}, {kind: 'link', id: 'p4->hub'}, {kind: 'part', id: 'm2'}]} />);
    const pressed = () => [...view.container.querySelectorAll('[aria-pressed="true"]')].map((g) => g.getAttribute('data-id'));
    expect(pressed()).toEqual(['group:k', 'p3~hub', 'r1~p2']);
    expect(drawn(view.container, 'group:k')[0].classList.contains('sa-scene__box--selected')).toBe(true);
    expect(drawn(view.container, 'p3~hub', 'badge')[0].classList.contains('sa-scene__badge--selected')).toBe(true);
    expect(drawn(view.container, 'r1~p2', 'edge')[0].classList.contains('sa-scene__edge--selected')).toBe(true);
    view.rerender(<ui.GraphView data={s} interaction="select" onSelect={onSelect} selected={[{kind: 'part', id: 'b->p2'}, {kind: 'link', id: 'm2'}]} />);
    expect(pressed()).toEqual([]);
    cleanup();
    const sw = select(sides(), [{kind: 'part', id: 'w3'}]);
    expect(drawn(sw.container, 'group:i1:k1')[0].getAttribute('aria-pressed')).toBe('true');
    cleanup();
    const m = matrix();
    m.matrix!.links[0] = {...m.matrix!.links[0], id: 'c~out', count: 2, links: ['c1->out', 'c2->out']};
    const mx = select(m, [{kind: 'part', id: 'm1'}, {kind: 'link', id: 'c2->out'}]);
    expect([...mx.container.querySelectorAll('button[aria-pressed="true"]')].map((b) => b.textContent)).toEqual(['g1', 'c~out']);
    expect(onSelect).not.toHaveBeenCalled();
    expect(mx.onSelect).not.toHaveBeenCalled();
  });

  it('D459: in every committed scene, selected naming any id a click emits marks the element clicked', () => {
    let checked = 0;
    for (const [where, s] of committed()) {
      const onSelect = vi.fn<(x: Selection) => void>();
      const view = render(<ui.GraphView data={s} interaction="select" onSelect={onSelect} />);
      const buttons = () => [...view.container.querySelectorAll('[role="button"], button.sa-matrix__select')];
      const emitted = buttons().map((el) => {
        fireEvent.click(el);
        return onSelect.mock.calls.at(-1)![0];
      });
      // Its own id is row 9's; here each link it stands for and each member, one at a time.
      emitted.forEach((sel, k) => {
        for (const id of [...(sel.links ?? []), ...(sel.members ?? [])]) {
          view.rerender(<ui.GraphView data={s} interaction="select" onSelect={onSelect} selected={[{kind: sel.kind, id}]} />);
          expect(buttons()[k].getAttribute('aria-pressed'), `${where}: ${sel.id} by ${id}`).toBe('true');
          checked += 1;
        }
      });
      cleanup();
    }
    // The committed scenes hold rolled-up links and groups of parts.
    expect(checked).toBeGreaterThan(0);
  });

  it('D459: a finding mark takes no pointer events in select mode, so a click on it reaches the box under it', () => {
    const {container} = select(scene());
    const marks = [...container.querySelectorAll('g.sa-scene__mark')];
    expect(marks.length).toBeGreaterThan(0);
    for (const m of marks) expect(m.getAttribute('pointer-events')).toBe('none');
    cleanup();
    for (const m of render(<ui.GraphView data={scene()} />).container.querySelectorAll('g.sa-scene__mark')) expect(m.getAttribute('pointer-events')).toBeNull();
  });
});
