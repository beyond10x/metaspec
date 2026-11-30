/**
 * story:graph-select-out, attacked: the select mode of GraphView and MatrixTable on the committed
 * scenes of both fixture packs and on hand-written scenes of invented words. Keyboard defaults,
 * held keys, the role of a drawing without marks, rolled-up badges and matrix links, a host that
 * feeds `selected` back from `onSelect`, and what is painted above a part box.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import {useState} from 'react';
import {afterEach, describe, expect, it, vi} from 'vitest';
import * as ui from '../src/index.js';
import type {GraphSwitchData, MatrixHead, Scene, SceneBadge, SceneBox, SceneEdge, Selection, SelectionRef} from '../src/index.js';

afterEach(cleanup);

const expected = resolve(process.cwd(), '../../fixtures/expected/site');

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

/** Every scene of every committed page of both packs, a switch's two views each on its own. */
function committed(): [string, Scene][] {
  const out: [string, Scene][] = [];
  for (const pack of ['harbor', 'orchard']) {
    const root = join(expected, pack, 'pages');
    if (!existsSync(root)) continue;
    for (const file of walk(root)) {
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

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 80, h: 40, ...extra};
}

function edge(id: string, from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {id, from, to, label: id, points: [[40, 40], [40, 100]], label_at: {x: 20, y: 60, w: 40, h: 18}, findings: [], title: id, ...extra};
}

function badge(id: string, from: string, to: string, extra: Partial<SceneBadge> = {}): SceneBadge {
  return {id, from, to, label: 'zz_op', at: {x: 210, y: 25, w: 50, h: 18}, findings: [], title: id, ...extra};
}

/** A rows view of invented words without a finding mark. */
function plain(): Scene {
  return {
    format: 'metaspec-scene/1', document: 'd/zz.yaml', view: {id: 'zz', title: 'Zz', layout: 'rows', implicit: false},
    width: 600, height: 300, rows: [],
    boxes: [box('zz_a', 20, 0), box('zz_b', 20, 100), box('zz_c', 200, 0), box('zz_hub', 400, 0, {hub: true})],
    edges: [edge('zz_a->zz_b', 'zz_a', 'zz_b')],
    badges: [badge('zz_r~zz_hub', 'zz_c', 'zz_hub', {count: 2, links: ['zz_r1->zz_hub', 'zz_r2->zz_hub']})],
    marks: [], legend: [],
  };
}

function g(container: HTMLElement, kind: string, id: string): Element {
  return [...container.querySelectorAll(`g.sa-scene__${kind}`)].find((e) => e.getAttribute('data-id') === id)!;
}

describe('select mode, attacked (story:graph-select-out)', () => {
  it('Enter and Space on a drawn button are default-prevented, so Space does not scroll the page', () => {
    const {container} = render(<ui.GraphView data={plain()} interaction="select" onSelect={() => {}} />);
    for (const el of [g(container, 'box', 'zz_a'), g(container, 'edge', 'zz_a->zz_b'), g(container, 'badge', 'zz_r~zz_hub')]) {
      // fireEvent returns false when a handler called preventDefault.
      expect(fireEvent.keyDown(el, {key: ' '}), el.getAttribute('data-id')!).toBe(false);
      expect(fireEvent.keyDown(el, {key: 'Enter'}), el.getAttribute('data-id')!).toBe(false);
      expect(fireEvent.keyDown(el, {key: 'Tab'}), el.getAttribute('data-id')!).toBe(true);
    }
  });

  it('a held Space emits one selection, as the native buttons of the matrix do', () => {
    const onSelect = vi.fn<(s: Selection) => void>();
    const {container} = render(<ui.GraphView data={plain()} interaction="select" onSelect={onSelect} />);
    const el = g(container, 'box', 'zz_a');
    fireEvent.keyDown(el, {key: ' '});
    // The key auto-repeats while it is held.
    for (let i = 0; i < 5; i += 1) fireEvent.keyDown(el, {key: ' ', repeat: true});
    fireEvent.keyUp(el, {key: ' '});
    expect(onSelect.mock.calls.length).toBe(1);
  });

  it('a drawing without finding marks is not an image in select mode, so its buttons are not hidden', () => {
    const {container} = render(<ui.GraphView data={plain()} interaction="select" onSelect={() => {}} />);
    expect(container.querySelector('svg.sa-scene')!.getAttribute('role')).toBe('group');
    // The default mode keeps role img for the same drawing.
    cleanup();
    expect(render(<ui.GraphView data={plain()} />).container.querySelector('svg.sa-scene')!.getAttribute('role')).toBe('img');
  });

  it('a rolled-up badge emits its id and the links it stands for', () => {
    const onSelect = vi.fn<(s: Selection) => void>();
    const {container} = render(<ui.GraphView data={plain()} interaction="select" onSelect={onSelect} />);
    fireEvent.click(g(container, 'badge', 'zz_r~zz_hub'));
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'zz_r~zz_hub', links: ['zz_r1->zz_hub', 'zz_r2->zz_hub']}]]);
  });

  it('a rolled-up link listed below a matrix emits its id and the links it stands for', () => {
    const head = (id: string): MatrixHead => ({id, block: 'zz', block_label: 'zz', colour: 'c1', group: 'zz', findings: [], title: id});
    const data: Scene = {
      format: 'metaspec-scene/1', document: 'd', view: {id: 'zm', title: 'Zm', layout: 'matrix', implicit: false},
      width: 0, height: 0, rows: [], boxes: [], edges: [], marks: [], legend: [],
      matrix: {
        targets: [head('zz_t')], callers: [head('zz_c')],
        cells: [{caller: 'zz_c', target: 'zz_t', names: ['zz_op'], links: ['zz_c->zz_t'], findings: []}],
        parts: [],
        links: [{id: 'zz_r~zz_out', from: 'zz_r', to: 'zz_out', label: 'zz_op', findings: [], title: 'zz', count: 2, links: ['zz_r1->zz_out', 'zz_r2->zz_out']}],
        marks: [],
      },
    };
    const onSelect = vi.fn<(s: Selection) => void>();
    const {container} = render(<ui.GraphView data={data} interaction="select" onSelect={onSelect} />);
    fireEvent.click([...container.querySelectorAll('button')].find((b) => b.textContent === 'zz_r~zz_out')!);
    expect(onSelect.mock.calls).toEqual([[{kind: 'link', id: 'zz_r~zz_out', links: ['zz_r1->zz_out', 'zz_r2->zz_out']}]]);
  });

  it('a host that sets selected from onSelect sees each click marked, and one call per click', () => {
    const calls: Selection[] = [];
    function Host() {
      const [selected, setSelected] = useState<SelectionRef[]>([]);
      return (
        <ui.GraphView
          data={plain()}
          interaction="select"
          selected={selected}
          onSelect={(s) => {
            calls.push(s);
            setSelected([{kind: s.kind, id: s.id}]);
          }}
        />
      );
    }
    const {container} = render(<Host />);
    const pressed = () => [...container.querySelectorAll('[aria-pressed="true"]')].map((e) => e.getAttribute('data-id'));
    fireEvent.click(g(container, 'box', 'zz_b'));
    expect(pressed()).toEqual(['zz_b']);
    fireEvent.click(g(container, 'edge', 'zz_a->zz_b'));
    expect(pressed()).toEqual(['zz_a->zz_b']);
    expect(calls.map((c) => c.id)).toEqual(['zz_b', 'zz_a->zz_b']);
  });

  it('selected naming unknown ids, duplicates and ids with quotes and brackets marks nothing else and does not throw', () => {
    const odd = ['nobody', 'zz_a"]', "zz_a'] [x", 'zz_a\n', ''];
    const sel: SelectionRef[] = [...odd.map((id) => ({kind: 'part' as const, id})), {kind: 'part', id: 'zz_c'}, {kind: 'part', id: 'zz_c'}];
    const {container} = render(<ui.GraphView data={plain()} interaction="select" onSelect={() => {}} selected={sel} />);
    expect([...container.querySelectorAll('[aria-pressed="true"]')].map((e) => e.getAttribute('data-id'))).toEqual(['zz_c']);
  });

  it('every committed scene in select mode: no link, every selectable element one button, each click emits its own id once', () => {
    const scenes = committed();
    expect(scenes.length).toBeGreaterThan(40);
    let clicked = 0;
    for (const [where, s] of scenes) {
      const onSelect = vi.fn<(x: Selection) => void>();
      const {container} = render(<ui.GraphView data={s} interaction="select" onSelect={onSelect} />);
      expect(container.querySelectorAll('a, [href]').length, where).toBe(0);
      for (const el of container.querySelectorAll('[role="button"], button')) {
        expect(el.querySelector('a, button, [tabindex], [role="button"]'), where).toBeNull();
      }
      if (!s.matrix) {
        const boxes = container.querySelectorAll('g.sa-scene__box');
        s.boxes.forEach((b, k) => {
          const inert = b.ghost || b.id.startsWith('side:');
          expect(boxes[k].getAttribute('role'), `${where} ${b.id}`).toBe(inert ? null : 'button');
        });
        for (const el of container.querySelectorAll('g.sa-scene__edge, g.sa-scene__badge')) expect(el.getAttribute('role'), where).toBe('button');
        for (const el of container.querySelectorAll('[role="button"]')) {
          const before = onSelect.mock.calls.length;
          fireEvent.click(el);
          expect(onSelect.mock.calls.length, `${where} ${el.getAttribute('data-id')}`).toBe(before + 1);
          const got = onSelect.mock.calls.at(-1)![0];
          expect(got.id, where).toBe(el.getAttribute('data-id'));
          expect(got.kind, where).toBe(el.classList.contains('sa-scene__box') ? 'part' : 'link');
          clicked += 1;
        }
      }
      cleanup();
    }
    expect(clicked).toBeGreaterThan(200);
  });

  it('a click on the middle of a part box reaches the box: no edge hit path is painted over it', () => {
    // harbor, the focus page of pontoon_b: the edge trawler->pontoon_b runs straight through the
    // boxes dinghy and schooner at their middle height. Painted later than them, its hit path
    // (half its stroke width each side, styles.css) covers a band across both boxes, so a click
    // there selects the edge, not the part.
    const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8');
    const width = Number(/path\.sa-scene__edge-hit\s*\{[^}]*stroke-width:\s*([\d.]+)/.exec(css)![1]);
    const page = JSON.parse(readFileSync(join(expected, 'harbor/pages/plan/marina/focus/pontoon_b.json'), 'utf8'));
    const s = page.data['scene-1'] as Scene;
    const {container} = render(<ui.GraphView data={s} interaction="select" onSelect={() => {}} />);
    const covered: string[] = [];
    for (const b of s.boxes) {
      const el = g(container, 'box', b.id);
      const [cx, cy] = [b.x + b.w / 2, b.y + b.h / 2];
      for (const hit of container.querySelectorAll('path.sa-scene__edge-hit')) {
        // Painted above the box: later in document order.
        if (!(el.compareDocumentPosition(hit) & Node.DOCUMENT_POSITION_FOLLOWING)) continue;
        const pts = [...hit.getAttribute('d')!.matchAll(/[ML]([\d.-]+) ([\d.-]+)/g)].map((m) => [Number(m[1]), Number(m[2])]);
        for (let i = 1; i < pts.length; i += 1) {
          const [ax, ay] = pts[i - 1];
          const [bx, by] = pts[i];
          const t = Math.max(0, Math.min(1, ((cx - ax) * (bx - ax) + (cy - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 || 1)));
          const d = Math.hypot(cx - (ax + t * (bx - ax)), cy - (ay + t * (by - ay)));
          if (d <= width / 2) covered.push(`${b.id} under ${hit.parentElement!.getAttribute('data-id')}`);
        }
      }
    }
    expect([...new Set(covered)]).toEqual([]);
  });
});
