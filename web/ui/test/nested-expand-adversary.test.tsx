/**
 * Adversary cases of story:graph-nested-expand on the committed scenes of fixtures/expected/nests/.
 * WAI-ARIA 1.2 gives the role `img` "children presentational: true": a control inside an element
 * of that role is not exposed to assistive technology. The expand button must be reachable.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {readdirSync, readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene, SceneBox, SceneEdge} from '../src/index.js';

const root = resolve(process.cwd(), '../../fixtures/expected/nests');

afterEach(() => cleanup());

function scenes(): [string, Scene][] {
  const out: [string, Scene][] = [];
  for (const pack of readdirSync(root).sort()) {
    for (const file of readdirSync(join(root, pack)).sort()) {
      const scene = JSON.parse(readFileSync(join(root, pack, file), 'utf8')) as Scene;
      if (scene.boxes.some((b) => b.nested)) out.push([`${pack}/${file}`, scene]);
    }
  }
  return out;
}

describe('the expand button is exposed to assistive technology (story:graph-nested-expand)', () => {
  it.each(scenes())('%s: no expand button sits inside an element of role img', (_file, scene) => {
    const {container} = render(<ui.GraphView data={scene} />);
    const buttons = [...container.querySelectorAll('[role="button"].sa-scene__expand')];
    expect(buttons.length).toBeGreaterThan(0);
    for (const b of buttons) {
      expect(b.closest('[role="img"]'), b.getAttribute('data-id') ?? '').toBeNull();
    }
  });
});

describe('an expanded drawing of a rows view is the view as alone (D462)', () => {
  // The nested document of orchard-nests, drawn alone in its view of layout rows, has two bands
  // (its page data, `rows` of that scene). The room is reserved at that drawing's full height,
  // bands included; expanded, the drawing shows the boxes in the bands' places without them.
  it('orchard-nests/outer.work.json: the expanded rows drawing draws its bands and their titles', () => {
    const scene = scenes().find(([f]) => f === 'orchard-nests/outer.work.json')![1];
    const part = scene.boxes.find((b) => b.nested)!;
    expect(part.nested!.layout).toBe('rows');
    const {container} = render(<ui.GraphView data={scene} />);
    fireEvent.click(container.querySelector('[role="button"].sa-scene__expand')!);
    const drawing = container.querySelector('g.sa-scene__nested')!;
    expect(drawing.querySelectorAll('.sa-scene__band-title').length).toBeGreaterThan(0);
  });
});

function stubBox(id: string, x: number, y: number, more: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'c1', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y, w: 80, h: 40, ...more};
}

function stubEdge(from: string, to: string, points: [number, number][], more: Partial<SceneEdge> = {}): SceneEdge {
  const id = `${from}->${to}:zz_wire`;
  return {id, from, to, label: 'zz_wire', points, label_at: {x: points[0][0], y: points[0][1], w: 40, h: 18}, findings: [], title: id, ...more};
}

/**
 * A stub scene whose one part nests a document drawn by a view with `route: direct` (D360 to D367):
 * an arc of 16 links inside one row (its `bend` under the row) and a curve of one link between two
 * rows. No committed scene nests a direct drawing.
 */
function nestsDirect(): Scene {
  const inner = [stubBox('zz_in_a', 40, 100), stubBox('zz_in_b', 140, 100), stubBox('zz_in_c', 90, 180)];
  const edges = [
    stubEdge('zz_in_a', 'zz_in_b', [[80, 140], [180, 140]], {weight: 16, bend: 162}),
    stubEdge('zz_in_b', 'zz_in_c', [[170, 140], [120, 180]], {weight: 1}),
  ];
  const host = stubBox('zz_host', 16, 40, {w: 300, h: 220, nested: {digest: 'sha256:zz', document: 'zz_inner.yaml', view: 'zz_view', layout: 'rows', x: 24, y: 80, w: 280, h: 170, boxes: inner, edges}});
  return {format: 'metaspec-scene/1', document: 'zz_outer.yaml', view: {id: 'zz_view', title: 'zz view', layout: 'rows', implicit: false}, width: 340, height: 280, rows: [], boxes: [host], edges: [], marks: [], legend: []};
}

describe('an expanded drawing of a direct view is drawn as a direct scene (story:rows-route-direct, D363 to D367)', () => {
  it('draws each nested edge by its curve, arc and weight, with no pill, behind the boxes, the arrowhead in user units', () => {
    const scene = nestsDirect();
    const {container} = render(<ui.GraphView data={scene} />);
    fireEvent.click(container.querySelector('[role="button"].sa-scene__expand')!);
    const drawing = container.querySelector('g.sa-scene__nested[data-nests="zz_host"]')!;
    const want: Record<string, {d: string; stroke: string}> = {
      // An arc inside one row: both control points at its bend (`directCurve` of GraphView).
      'zz_in_a->zz_in_b:zz_wire': {d: 'M80 140C80 162 180 162 180 140', stroke: 'stroke-width: 4.6;'},
      // A step between two x: one curve, its control points halfway; one link draws the CSS stroke.
      'zz_in_b->zz_in_c:zz_wire': {d: 'M170 140C170 160 120 160 120 180', stroke: ''},
    };
    for (const [id, w] of Object.entries(want)) {
      const g = drawing.querySelector(`g.sa-scene__edge[data-id="${id}"]`);
      expect(g, id).not.toBeNull();
      const path = g!.querySelector('path')!;
      expect(path.getAttribute('d'), `${id}: the path`).toBe(w.d);
      expect(path.getAttribute('style') ?? '', `${id}: the stroke`).toBe(w.stroke);
      expect(g!.querySelector('rect.sa-scene__pill'), `${id}: no pill`).toBeNull();
    }
    const layers = [...drawing.children].filter((c) => c.tagName.toLowerCase() === 'g');
    const edges = layers.findIndex((c) => c.querySelector(':scope > g.sa-scene__edge') !== null);
    const boxes = layers.findIndex((c) => c.querySelector(':scope > g.sa-scene__box') !== null);
    expect(edges, 'edges drawn').toBeGreaterThanOrEqual(0);
    expect(edges, 'the edges behind the boxes').toBeLessThan(boxes);
    expect(drawing.querySelector('marker')!.getAttribute('markerUnits')).toBe('userSpaceOnUse');
  });
});

/** The specificity of one selector: ids, then classes, attributes and pseudo-classes, then types (Selectors 4, section 17). */
function specificity(selector: string): [number, number, number] {
  const s = selector.replace(/::[\w-]+/g, '');
  const ids = (s.match(/#[\w-]+/g) ?? []).length;
  const classes = (s.match(/\.[\w-]+|\[[^\]]*\]/g) ?? []).length + (s.match(/:(?!not\()[\w-]+/g) ?? []).length;
  const types = (s.replace(/\[[^\]]*\]/g, '').match(/(?:^|[\s>+~(])[a-zA-Z][\w-]*/g) ?? []).length;
  return [ids, classes, types];
}

/**
 * The `outline` of `el` while it has the keyboard's focus, by the cascade of styles.css: of the rules
 * that set it and match the element focused, the one of the highest specificity, the later of two
 * equal. jsdom's computed style takes no specificity, so the cascade is taken here.
 */
function focusOutline(css: string, el: Element): {selector: string; outline: string} | undefined {
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(css);
  let best: {selector: string; outline: string; key: [number, number, number]} | undefined;
  for (const rule of [...sheet.cssRules]) {
    if (!(rule instanceof CSSStyleRule)) continue;
    const outline = rule.style.getPropertyValue('outline');
    if (!outline) continue;
    for (const selector of rule.selectorText.split(',').map((x) => x.trim())) {
      // The element is focused by the keyboard: a rule for :focus or :focus-visible applies.
      if (!el.matches(selector.replace(/:focus(-visible)?/g, '') || '*')) continue;
      const key = specificity(selector);
      const wins = !best || key[0] > best.key[0] || (key[0] === best.key[0] && (key[1] > best.key[1] || (key[1] === best.key[1] && key[2] >= best.key[2])));
      if (wins) best = {selector, outline, key};
    }
  }
  return best && {selector: best.selector, outline: best.outline};
}

describe('the focus ring of the expand button (story:graph-nested-expand)', () => {
  const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8');
  it.each(['navigate', 'select'] as const)('keeps its own colour in %s mode, not the link colour of the drawing\'s buttons', (mode) => {
    const {container} = render(<ui.GraphView data={nestsDirect()} interaction={mode} onSelect={() => {}} />);
    const button = container.querySelector('[role="button"].sa-scene__expand')!;
    expect(button).not.toBeNull();
    const won = focusOutline(css, button);
    expect(won, 'a rule sets the outline of the focused button').toBeDefined();
    expect(won!.outline, `${mode}: the rule that wins is ${won!.selector}`).toBe('2px solid var(--sa-finding)');
  });
});
