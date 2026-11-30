/**
 * story:graph-inactive-parts: a host names the parts that are inactive (`inactive`, part ids) and
 * the drawing dims their boxes and every edge and hub badge with such a box at an end (D530 to
 * D539). Nothing moves or changes size, and a page that names no part draws as before. Stubbed
 * scenes, except the rows that read every committed scene of fixtures/expected. No network.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import {renderToStaticMarkup} from 'react-dom/server';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import type {GraphSwitchData, MatrixHead, Scene, SceneBadge, SceneBox, SceneEdge, Selection} from '../src/index.js';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {
    id, label: id, lines: [], colour: 'c1', group: 'g', container: false, on_border: false, ghost: false,
    findings: [], title: id, x, y, w: 80, h: 40, ...extra,
  };
}

function edge(id: string, from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {
    id, from, to, label: id, points: [[40, 40], [40, 100]], label_at: {x: 20, y: 60, w: 40, h: 18}, findings: [], title: id,
    ...extra,
  };
}

function badge(id: string, from: string, to: string, x: number): SceneBadge {
  return {id, from, to, label: 'call', at: {x, y: 25, w: 50, h: 18}, findings: [], title: id};
}

function scene(boxes: SceneBox[], edges: SceneEdge[], more: Partial<Scene> = {}): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'doc',
    view: {id: 'v', title: 'View', layout: 'rows', implicit: false},
    width: 640,
    height: 360,
    rows: [],
    boxes,
    edges,
    marks: [],
    legend: [],
    ...more,
  };
}

/** Boxes A, X and B; edges A->X, X->B and A->B. */
function axb(): Scene {
  return scene(
    [box('A', 20, 0), box('X', 200, 0), box('B', 380, 0)],
    [edge('A->X', 'A', 'X'), edge('X->B', 'X', 'B'), edge('A->B', 'A', 'B')],
  );
}

function deepFreeze<T>(o: T): T {
  if (o && typeof o === 'object' && !Object.isFrozen(o)) {
    Object.freeze(o);
    for (const v of Object.values(o as Record<string, unknown>)) deepFreeze(v);
  }
  return o;
}

function groups(container: Element, kind: 'box' | 'edge' | 'badge', id?: string): Element[] {
  return [...container.querySelectorAll(`g.sa-scene__${kind}`)].filter((g) => id === undefined || g.getAttribute('data-id') === id);
}

function dimmed(container: Element, kind: 'box' | 'edge' | 'badge'): string[] {
  return groups(container, kind)
    .filter((g) => g.classList.contains(`sa-scene__${kind}--inactive`))
    .map((g) => g.getAttribute('data-id') ?? '');
}

/** The markup with the drawing's own id prefix (from `useId`, which differs between two renders) as `P`. */
function norm(html: string): string {
  const p = /id="(sa-g[^"]*)-t"/.exec(html)?.[1];
  return p ? html.split(p).join('P') : html;
}

function geometry(container: Element): string[] {
  return [...container.querySelectorAll('*')].map((el) =>
    ['x', 'y', 'width', 'height', 'd', 'cx', 'cy', 'r', 'viewBox'].map((a) => `${a}=${el.getAttribute(a) ?? ''}`).join(' '),
  );
}

/** Watches the drawing's svg; `take` returns the records since the last call. */
function watch(container: Element) {
  const svg = container.querySelector('svg.sa-scene') as SVGSVGElement;
  const observer = new MutationObserver(() => {});
  observer.observe(svg, {subtree: true, childList: true, attributes: true, characterData: true});
  return {take: () => observer.takeRecords(), stop: () => observer.disconnect()};
}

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

type Rgb = [number, number, number];
const hex = (s: string): Rgb => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16)) as Rgb;
/** `c` drawn at opacity `a` over `under`. */
const over = (c: Rgb, under: Rgb, a: number): Rgb => c.map((v, i) => a * v + (1 - a) * under[i]) as Rgb;
function ratio(p: Rgb, q: Rgb): number {
  const lum = (c: Rgb) => {
    const f = c.map((v) => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2];
  };
  const [x, y] = [lum(p), lum(q)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/**
 * The contrast a dimmed group falls short of at group opacity `a`, on the committed palette in both
 * themes: text (`--sa-fg`) 4.5:1 on each fill and on the page (a container, a ghost, a pill), the
 * selected stroke (`--sa-link`) 3:1 on each fill and on the page.
 */
function contrastFailures(a: number): string[] {
  const css = readFileSync(resolve(process.cwd(), '../../fixtures/expected/site/palette.css'), 'utf8');
  const vars = (body: string) => Object.fromEntries([...body.matchAll(/--sa-([a-z-]+):(#[0-9a-f]{6})/g)].map((m) => [m[1], hex(m[2])]));
  const fails: string[] = [];
  for (const [theme, page, dark] of [
    ['light', vars(/:root\{([^}]*)\}/.exec(css)![1]), false],
    ['dark', vars(/html\[data-theme='dark'\]\{([^}]*)\}/.exec(css)![1]), true],
  ] as const) {
    const fills = [...css.matchAll(/^(html\[data-theme='dark'\] )?\.sa-c-([a-z0-9]+)\{--sa-fill:(#[0-9a-f]{6})/gm)]
      .filter((m) => Boolean(m[1]) === dark)
      .map((m) => [m[2], hex(m[3])] as const);
    expect(fills.length, theme).toBeGreaterThan(5);
    for (const [name, fill] of [...fills, ['page', page.bg] as const]) {
      const under = over(fill, page.bg, a);
      const text = ratio(over(page.fg, page.bg, a), under);
      if (text < 4.5) fails.push(`${theme} ${name}: text ${text.toFixed(2)}:1 at opacity ${a}`);
      const stroke = ratio(over(page.link, page.bg, a), under);
      if (stroke < 3) fails.push(`${theme} ${name}: selected stroke ${stroke.toFixed(2)}:1 at opacity ${a}`);
    }
  }
  return fails;
}

describe('inactive parts are dimmed with their links (story:graph-inactive-parts)', () => {
  it('inactive:only-x: X and its two edges are dimmed, A, B and A->B are not', () => {
    const {container} = render(<ui.GraphView data={axb()} inactive={['X']} />);
    expect(dimmed(container, 'box')).toEqual(['X']);
    expect(dimmed(container, 'edge')).toEqual(['A->X', 'X->B']);
    for (const id of ['A', 'B']) expect(groups(container, 'box', id)[0].getAttribute('class')).toBe('sa-scene__box sa-c-c1');
    expect(groups(container, 'edge', 'A->B')[0].getAttribute('class')).toBe('sa-scene__edge');
    expect(ui.inactiveParts(axb(), ['X'])).toEqual({boxes: new Set([1]), edges: new Set([0, 1]), badges: new Set()});
  });

  it('inactive:mutations: a toggle of X writes only inside its box group and the groups of its links, on and off', () => {
    const data = scene(
      [box('A', 20, 0), box('X', 200, 0, {findings: [1]}), box('B', 380, 0), box('hub', 500, 200, {hub: true})],
      [edge('A->X', 'A', 'X'), edge('X->B', 'X', 'B'), edge('A->B', 'A', 'B')],
      {
        badges: [badge('X->hub', 'X', 'hub', 210), badge('A->hub', 'A', 'hub', 30)],
        marks: [{finding: 1, rule: 'r', gate: true, subject: 'X', x: 270, y: 0, w: 22}],
      },
    );
    for (const mode of ['navigate', 'select'] as const) {
      const {container, rerender, unmount} = render(<ui.GraphView data={data} interaction={mode} inactive={[]} />);
      const allowed = [
        ...groups(container, 'box', 'X'),
        ...groups(container, 'edge').filter((g) => ['A->X', 'X->B'].includes(g.getAttribute('data-id') ?? '')),
        ...groups(container, 'badge', 'X->hub'),
      ];
      expect(allowed).toHaveLength(4);
      const w = watch(container);
      for (const inactive of [['X'], []]) {
        act(() => rerender(<ui.GraphView data={data} interaction={mode} inactive={inactive} />));
        const records = w.take();
        expect(records.length).toBeGreaterThan(0);
        for (const r of records) expect(allowed.some((g) => g.contains(r.target)), `${mode}: ${r.type} on ${(r.target as Element).outerHTML ?? r.target.textContent}`).toBe(true);
        for (const g of allowed) expect(records.some((r) => g.contains(r.target)), `${mode}: no write in ${g.getAttribute('data-id')}`).toBe(true);
      }
      w.stop();
      unmount();
    }
  });

  it('inactive:no-layout: the frozen scene is unchanged and no coordinate or size moves', () => {
    const data = deepFreeze(axb());
    const before = JSON.stringify(data);
    const {container, rerender} = render(<ui.GraphView data={data} />);
    const shape = geometry(container);
    const plain = norm(container.innerHTML);
    act(() => rerender(<ui.GraphView data={data} inactive={['X', 'A', 'B']} />));
    expect(dimmed(container, 'box')).toEqual(['A', 'X', 'B']);
    expect(geometry(container)).toEqual(shape);
    act(() => rerender(<ui.GraphView data={data} inactive={[]} />));
    expect(norm(container.innerHTML)).toBe(plain);
    expect(JSON.stringify(data)).toBe(before);
  });

  it('inactive:no-layout: every committed scene draws byte-identical without inactive parts, and with all parts inactive keeps its geometry', () => {
    const scenes = committed();
    expect(scenes.length).toBeGreaterThan(20);
    for (const [name, s] of scenes) {
      const plain = renderToStaticMarkup(<ui.GraphView data={s} />);
      expect(renderToStaticMarkup(<ui.GraphView data={s} inactive={[]} />), name).toBe(plain);
      expect(renderToStaticMarkup(<ui.GraphView data={s} inactive={['no such part']} />), name).toBe(plain);
      expect(plain, name).not.toContain('inactive');
      if (s.matrix) continue;
      const all = s.boxes.flatMap((b) => [b.id, ...(b.members ?? b.collapsed?.members ?? [])]);
      const dim = renderToStaticMarkup(<ui.GraphView data={s} inactive={all} />);
      const coords = (html: string) => html.match(/ (x|y|width|height|d|viewBox)="[^"]*"/g) ?? [];
      expect(coords(dim), name).toEqual(coords(plain));
      if (s.boxes.some((b) => !b.ghost)) expect(dim, name).toContain('sa-scene__box--inactive');
    }
  });

  it('inactive:css: one rule dims the three classes, its default keeps every text, selected stroke and focus ring of a dimmed group readable (D540, D542), and none of them changes size or position', () => {
    const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
    const rules = [...css.matchAll(/([^{}]+)\{([^}]*)\}/g)].map((m) => ({selector: m[1].trim(), body: m[2]}));
    const touching = rules.filter((r) => r.selector.includes('--inactive'));
    const opacityOf = (body: string) => /(?:^|;)\s*opacity:\s*([^;]+)/.exec(body)?.[1].trim() ?? '';
    const fallbacks = new Set<number>();
    for (const cls of ['sa-scene__box--inactive', 'sa-scene__edge--inactive', 'sa-scene__badge--inactive']) {
      const rule = touching.find((r) => r.selector.split(',').some((s) => s.trim() === `.${cls}`));
      expect(rule, cls).toBeDefined();
      const opacity = opacityOf(rule!.body);
      expect(opacity, cls).toMatch(/^var\(--sa-inactive-opacity,\s*[0-9.]+\)$/);
      fallbacks.add(Number(/,\s*([0-9.]+)\)$/.exec(opacity)![1]));
      // In select mode the group itself is the button and draws the focus ring: focused, it is not dimmed.
      const focus = touching.find((r) => r.selector.split(',').some((s) => s.trim() === `.${cls}:focus-visible`));
      expect(focus && opacityOf(focus.body), `${cls}:focus-visible`).toBe('1');
    }
    expect(fallbacks.size, 'one default for the three classes').toBe(1);
    const a = [...fallbacks][0];
    expect(a, 'the default dims').toBeLessThan(1);
    // The default, on the committed palette, both themes: each text of a dimmed group (the label and
    // lines on a fill, the label of a pill or of a container on the page) keeps 4.5:1 against what it
    // lies on, dimmed with it, and the selected stroke keeps 3:1 against the dimmed fill and the page.
    // A default of 0 or 0.4 fails here.
    const fails = contrastFailures(a);
    expect(fails).toEqual([]);
    const moving = /(?:^|;)\s*(width|height|x|y|transform|translate|scale|margin|padding|top|left|right|bottom|stroke-width|font-size|r|cx|cy|d)\s*:/;
    for (const r of touching) expect(moving.test(r.body), r.selector).toBe(false);
  });

  it('inactive:direct-pill: on a committed direct scene each group drawn for a dimmed edge is dimmed, the pill of a marked edge in the marks layer too, by its own edge (D541)', () => {
    const dir = resolve(process.cwd(), '../../fixtures/expected/route-direct');
    let reached = 0;
    for (const name of readdirSync(dir).filter((f) => f.endsWith('.json')).sort()) {
      const s = JSON.parse(readFileSync(join(dir, name), 'utf8')) as Scene;
      expect(new Set(s.edges.map((e) => e.id)).size, `${name}: one edge per id`).toBe(s.edges.length);
      const marked = s.edges.map((e, i) => ({e, i})).filter(({e}) => e.weight !== undefined && e.findings.length > 0);
      // The case needs a marked edge whose place among the marked edges is not its place in the scene.
      if (marked.some(({i}, k) => i !== k)) reached += 1;
      for (const part of s.boxes.filter((b) => !b.ghost && !b.members && !b.collapsed?.members).map((b) => b.id)) {
        for (const mode of ['navigate', 'select'] as const) {
          const {container, unmount} = render(<ui.GraphView data={s} interaction={mode} inactive={[part]} />);
          for (const e of s.edges) {
            const at = e.from === part || e.to === part;
            const drawn = [...container.querySelectorAll('g[data-id]')].filter((g) => g.getAttribute('data-id') === e.id);
            expect(drawn.length, `${name} ${mode} ${e.id}`).toBe(marked.some((m) => m.e === e) ? 2 : 1);
            for (const g of drawn) {
              expect(g.classList.contains('sa-scene__edge--inactive'), `${name} ${mode} [${part}] ${e.id}: ${g.getAttribute('class')}`).toBe(at);
              expect(g.getAttribute('data-inactive'), `${name} ${mode} [${part}] ${e.id}`).toBe(at ? 'true' : null);
              expect(g.querySelector(':scope > title')!.textContent!.endsWith('\ninactive'), `${name} ${mode} [${part}] ${e.id}: title`).toBe(at);
            }
          }
          unmount();
        }
      }
    }
    expect(reached, 'a committed direct scene reaches a marked edge out of place').toBeGreaterThan(0);
  });

  it('inactive:badge: a badge with the inactive part at either end is dimmed, other badges are not', () => {
    const data = scene(
      [box('A', 20, 0), box('X', 200, 0), box('hub', 400, 200, {hub: true}), box('hub2', 500, 200, {hub: true})],
      [],
      {badges: [badge('X->hub', 'X', 'hub', 210), badge('A->hub', 'A', 'hub', 30), badge('A->X', 'A', 'X', 30)]},
    );
    const {container, rerender} = render(<ui.GraphView data={data} inactive={['X']} />);
    expect(dimmed(container, 'badge')).toEqual(['X->hub', 'A->X']);
    expect(groups(container, 'badge', 'A->hub')[0].getAttribute('class')).toBe('sa-scene__badge');
    act(() => rerender(<ui.GraphView data={data} inactive={['hub']} />));
    expect(dimmed(container, 'badge')).toEqual(['X->hub', 'A->hub']);
    expect(dimmed(container, 'box')).toEqual(['hub']);
  });

  it('inactive:both-ends: an edge between two inactive parts is dimmed once, one between an inactive and an active part is dimmed', () => {
    const {container} = render(<ui.GraphView data={axb()} inactive={['A', 'X']} />);
    expect(dimmed(container, 'edge')).toEqual(['A->X', 'X->B', 'A->B']);
    const ax = groups(container, 'edge', 'A->X')[0];
    expect(ax.getAttribute('class')!.split(' ').filter((c) => c === 'sa-scene__edge--inactive')).toHaveLength(1);
    expect(ax.querySelector('title')!.textContent).toBe('A->X\ninactive');
  });

  it('inactive:rolled-up: a rolled-up edge follows its end boxes only, never the ids in links', () => {
    const data = scene(
      [box('r1', 20, 0, {collapsed: {parts: 2, view: 'v/r1', findings: []}}), box('P', 200, 0), box('Q', 380, 0)],
      [edge('r1~P', 'r1', 'P', {count: 2, links: ['in1->P', 'in2->P']}), edge('P->Q', 'P', 'Q')],
    );
    const {container, rerender} = render(<ui.GraphView data={data} inactive={['in1', 'in2', 'in1->P']} />);
    expect(dimmed(container, 'edge')).toEqual([]);
    expect(dimmed(container, 'box')).toEqual([]);
    act(() => rerender(<ui.GraphView data={data} inactive={['r1']} />));
    expect(dimmed(container, 'box')).toEqual(['r1']);
    expect(dimmed(container, 'edge')).toEqual(['r1~P']);
    act(() => rerender(<ui.GraphView data={data} inactive={['P']} />));
    expect(dimmed(container, 'edge')).toEqual(['r1~P', 'P->Q']);
  });

  it('inactive:group: a group box is dimmed when all its members are inactive and not when one is active', () => {
    const data = scene(
      [
        box('group:h:k', 20, 0, {members: ['w1', 'w2'], lines: ['w1', 'w2']}),
        box('group:o', 20, 100, {collapsed: {parts: 2, view: 'v/group:o', findings: [], members: ['m1', 'm2']}}),
        box('T', 300, 0),
      ],
      [edge('group:h:k->T', 'group:h:k', 'T'), edge('group:o->T', 'group:o', 'T')],
    );
    const {container, rerender} = render(<ui.GraphView data={data} inactive={['w1', 'm1']} />);
    expect(dimmed(container, 'box')).toEqual([]);
    expect(dimmed(container, 'edge')).toEqual([]);
    act(() => rerender(<ui.GraphView data={data} inactive={['w1', 'w2', 'm1', 'm2']} />));
    expect(dimmed(container, 'box')).toEqual(['group:h:k', 'group:o']);
    expect(dimmed(container, 'edge')).toEqual(['group:h:k->T', 'group:o->T']);
  });

  it('inactive:duplicates: a part drawn in two boxes with the same id dims both and no other box', () => {
    const data = scene(
      [box('side:a', 0, 0, {container: true}), box('X', 10, 10, {parent: 'side:a'}), box('side:b', 300, 0, {container: true}), box('X', 310, 10, {parent: 'side:b'}), box('Y', 150, 100)],
      [edge('X->Y', 'X', 'Y')],
      {view: {id: 'f', title: 'Focus', layout: 'sides', implicit: false}},
    );
    const {container} = render(<ui.GraphView data={data} inactive={['X']} />);
    expect(dimmed(container, 'box')).toEqual(['X', 'X']);
    expect(groups(container, 'box', 'X')).toHaveLength(2);
    expect(dimmed(container, 'edge')).toEqual(['X->Y']);
  });

  it('inactive:ghost-unknown: a ghost, an unknown id and an id inside a collapsed region change nothing and throw nothing', () => {
    const data = scene(
      [box('A', 20, 0), box('nobody', 200, 0, {ghost: true}), box('r1', 380, 0, {collapsed: {parts: 2, view: 'v/r1', findings: []}})],
      [edge('A->nobody', 'A', 'nobody'), edge('A~r1', 'A', 'r1', {count: 1, links: ['A->inside']})],
    );
    const {container, rerender} = render(<ui.GraphView data={data} />);
    const plain = norm(container.innerHTML);
    for (const inactive of [['nobody'], ['unknown'], ['inside'], ['nobody', 'unknown', 'inside']]) {
      expect(() => act(() => rerender(<ui.GraphView data={data} inactive={inactive} />))).not.toThrow();
      expect(norm(container.innerHTML), inactive.join(',')).toBe(plain);
    }
    act(() => rerender(<ui.GraphView data={data} inactive={['A', 'nobody', 'inside']} />));
    expect(dimmed(container, 'box')).toEqual(['A']);
    expect(dimmed(container, 'edge')).toEqual(['A->nobody', 'A~r1']);
  });

  it('inactive:state: data-inactive="true" and a last title line "inactive" on each dimmed group, gone when the part is active again', () => {
    const data = scene(
      [box('A', 20, 0), box('X', 200, 0), box('hub', 400, 200, {hub: true})],
      [edge('A->X', 'A', 'X')],
      {badges: [badge('X->hub', 'X', 'hub', 210)]},
    );
    const {container, rerender} = render(<ui.GraphView data={data} inactive={['X']} />);
    const dim = [...groups(container, 'box', 'X'), ...groups(container, 'edge', 'A->X'), ...groups(container, 'badge', 'X->hub')];
    expect(dim).toHaveLength(3);
    for (const g of dim) {
      expect(g.getAttribute('data-inactive')).toBe('true');
      expect(g.querySelector(':scope > title')!.textContent!.split('\n').at(-1)).toBe('inactive');
    }
    expect(groups(container, 'box', 'A')[0].hasAttribute('data-inactive')).toBe(false);
    act(() => rerender(<ui.GraphView data={data} inactive={[]} />));
    for (const g of dim) {
      expect(g.hasAttribute('data-inactive')).toBe(false);
      expect(g.querySelector(':scope > title')!.textContent).not.toContain('inactive');
    }
    expect(groups(container, 'box', 'X')[0].querySelector('title')!.textContent).toBe('X');
  });

  it('inactive:select: a dimmed part stays a pressed button; a click and Enter each emit it', () => {
    const onSelect = vi.fn<(s: Selection) => void>();
    const {container} = render(<ui.GraphView data={axb()} interaction="select" onSelect={onSelect} selected={[{kind: 'part', id: 'X'}]} inactive={['X']} />);
    const x = groups(container, 'box', 'X')[0];
    expect(x.classList.contains('sa-scene__box--inactive')).toBe(true);
    expect(x.getAttribute('role')).toBe('button');
    expect(x.getAttribute('aria-pressed')).toBe('true');
    expect(x.hasAttribute('aria-disabled')).toBe(false);
    fireEvent.click(x);
    expect(onSelect.mock.calls).toEqual([[{kind: 'part', id: 'X'}]]);
    fireEvent.keyDown(x, {key: 'Enter'});
    expect(onSelect.mock.calls).toEqual([[{kind: 'part', id: 'X'}], [{kind: 'part', id: 'X'}]]);
  });

  it('inactive:live: the live group of a dimmed part keeps its tone and text, lies outside every dimmed group and is not written', () => {
    const data = axb();
    const store = ui.createLiveStore({legend: {status: {kind: 'state', values: [{value: 'up', tone: 'ok', word: 'up'}]}}, scenes: data});
    store.apply({part_id: 'X', kind: 'state', value: 'up', at: 1});
    const {container, rerender} = render(<ui.GraphView data={data} live={store} />);
    const liveX = container.querySelector('g.sa-scene__live[data-part="X"]')!;
    const before = liveX.outerHTML;
    expect(liveX.classList.contains('sa-live--ok')).toBe(true);
    const w = watch(container);
    act(() => rerender(<ui.GraphView data={data} live={store} inactive={['X']} />));
    const records = w.take();
    expect(records.length).toBeGreaterThan(0);
    for (const r of records) expect(liveX.contains(r.target)).toBe(false);
    expect(container.querySelector('g.sa-scene__live[data-part="X"]')).toBe(liveX);
    expect(liveX.outerHTML).toBe(before);
    expect(liveX.classList.contains('sa-live--ok')).toBe(true);
    expect(liveX.textContent).toContain('up');
    expect(liveX.closest('[data-inactive]')).toBeNull();
    expect(liveX.closest('.sa-scene__box--inactive, .sa-scene__edge--inactive, .sa-scene__badge--inactive')).toBeNull();
    w.stop();
  });

  it('inactive:switch: GraphSwitch passes inactive to the hub-badge view and to the edge view', () => {
    const hubs = scene([box('A', 20, 0), box('X', 200, 0), box('hub', 400, 200, {hub: true})], [edge('A->X', 'A', 'X')], {
      view: {id: 'v', title: 'View', layout: 'rows', implicit: false},
      badges: [badge('X->hub', 'X', 'hub', 210)],
    });
    const edges = scene([box('A', 20, 0), box('X', 200, 0), box('hub', 400, 200)], [edge('A->X', 'A', 'X'), edge('X->hub', 'X', 'hub')], {
      view: {id: 'v/edges', title: 'View', layout: 'rows', implicit: false},
    });
    const {container, getByText} = render(<ui.GraphSwitch data={{views: [hubs, edges]}} inactive={['X']} />);
    expect(dimmed(container, 'box')).toEqual(['X']);
    expect(dimmed(container, 'badge')).toEqual(['X->hub']);
    fireEvent.click(getByText('Every link an edge'));
    expect(dimmed(container, 'box')).toEqual(['X']);
    expect(dimmed(container, 'edge')).toEqual(['A->X', 'X->hub']);
  });

  it('inactive:matrix: a matrix given inactive renders as without it', () => {
    const head = (id: string, extra: Partial<MatrixHead> = {}): MatrixHead => ({id, block: 'k', block_label: 'k', colour: 'c1', group: 'k', findings: [], title: id, ...extra});
    const m: Scene = {
      ...scene([], []),
      view: {id: 'm', title: 'Matrix', layout: 'matrix', implicit: false},
      matrix: {
        targets: [head('t1')],
        callers: [head('c1')],
        cells: [{caller: 'c1', target: 't1', names: ['call'], links: ['c1->t1'], findings: []}],
        parts: [head('lone')],
        links: [],
        marks: [],
      },
    };
    for (const mode of ['navigate', 'select'] as const) {
      const plain = renderToStaticMarkup(<ui.GraphView data={m} interaction={mode} />);
      expect(renderToStaticMarkup(<ui.GraphView data={m} interaction={mode} inactive={['t1', 'c1', 'lone']} />)).toBe(plain);
    }
  });

  it('inactive:frozen-input: the inactive array is not written, and a new array with the same ids writes nothing', () => {
    const data = axb();
    const first = Object.freeze(['X', 'A']);
    const {container, rerender} = render(<ui.GraphView data={data} inactive={first} />);
    expect(first).toEqual(['X', 'A']);
    const w = watch(container);
    act(() => rerender(<ui.GraphView data={data} inactive={Object.freeze(['X', 'A'])} />));
    act(() => rerender(<ui.GraphView data={data} inactive={['A', 'X', 'X']} />));
    expect(w.take()).toEqual([]);
    expect(dimmed(container, 'box')).toEqual(['A', 'X']);
    w.stop();
  });
});
