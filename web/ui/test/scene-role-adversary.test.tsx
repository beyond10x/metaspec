/**
 * Adversary of story:scene-nested-interactive (D593 to D599): every kind of drawn element that can
 * be focusable, alone and together, in GraphView, after a re-render, in GraphSwitch and in the
 * `<metaspec-graph>` element. No interactive element may have an ancestor of role `img`, a drawing
 * with no interactive element outside select mode stays `img`, and the accessible name still
 * resolves after the role change. On hand-written scenes of invented `zz_` words.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {GraphSwitchData, Scene, SceneBox, SceneEdge, SceneMark} from '../src/index.js';

afterEach(async () => {
  cleanup();
  await act(async () => {
    document.body.replaceChildren();
  });
});

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y: 20, w: 120, h: 60, ...extra};
}

function edge(from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {id: `${from}->${to}:zz_op`, from, to, label: 'zz_op', points: [[140, 50], [200, 50]], label_at: {x: 150, y: 40, w: 40, h: 18}, findings: [], title: `${from} to ${to}`, ...extra};
}

const nested = {x: 30, y: 50, w: 80, h: 20, digest: 'sha256:00', document: 'zz/inner.yaml', view: 'zz_inner', layout: 'nested', boxes: [box('zz_in', 34, {y: 52, w: 30, h: 14, nested: {x: 36, y: 54, w: 20, h: 8, digest: 'sha256:01', document: 'zz/deep.yaml', view: 'zz_deep', layout: 'nested', boxes: [], edges: []}})], edges: []};

const features = ['focus', 'collapsed', 'nested', 'mark', 'badge', 'pill', 'select', 'live'] as const;
type Feature = (typeof features)[number];

function scene(on: ReadonlySet<Feature>): Scene {
  const a = box('zz_a', 20, {
    ...(on.has('focus') ? {focus: '/zz/zz_a'} : {}),
    ...(on.has('nested') ? {nested} : {}),
    ...(on.has('mark') ? {findings: [1]} : {}),
  });
  const b = box('zz_b', 200, on.has('collapsed') ? {collapsed: {parts: 2, view: 'zz/zz_b', findings: []}} : {});
  const c = box('zz_c', 380);
  const pill = on.has('pill');
  const edges = [edge('zz_a', 'zz_c', pill ? {weight: 2, findings: [2]} : {})];
  const marks: SceneMark[] = [];
  if (on.has('mark')) marks.push({finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_a', x: 130, y: 20, w: 22});
  if (pill) marks.push({finding: 2, rule: 'zz_rule', gate: true, subject: 'link:zz_a->zz_c:zz_op', x: 160, y: 49, w: 22});
  return {
    format: 'metaspec-scene/1', document: 'zz/doc.yaml', view: {id: 'zz_v', title: 'Zz', layout: 'layers', implicit: false},
    width: 520, height: 120, rows: [], boxes: [a, b, c], edges,
    badges: on.has('badge') ? [{id: 'zz_a->zz_h:zz_op', from: 'zz_a', to: 'zz_h', label: 'zz_h', title: 'to zz_h', at: {x: 24, y: 60, w: 60, h: 18}, findings: []}] : [],
    marks, legend: [],
  };
}

const INTERACTIVE = 'a[href], [tabindex], [role="button"], button';

function check(svg: SVGSVGElement, what: string, select: boolean): void {
  const held = [...svg.querySelectorAll(INTERACTIVE)];
  for (const el of held) expect(el.parentElement!.closest('[role="img"]'), `${what}: ${el.outerHTML.slice(0, 80)} sits inside role img`).toBeNull();
  if (held.length > 0) expect(svg.getAttribute('role'), what).toBe('group');
  if (!select && held.length === 0) expect(svg.getAttribute('role'), what).toBe('img');
  const ids = (svg.getAttribute('aria-labelledby') ?? '').split(' ');
  expect(ids.length, what).toBe(2);
  expect(svg.querySelector(`:scope > title[id="${ids[0]}"]`)?.textContent, what).toBe('Zz of zz/doc.yaml');
  expect(svg.querySelector(`:scope > desc[id="${ids[1]}"]`)?.textContent ?? '', what).not.toBe('');
}

function subsets(): Feature[][] {
  const out: Feature[][] = [];
  for (let m = 0; m < 1 << features.length; m++) out.push(features.filter((_, i) => m & (1 << i)));
  return out;
}

function draw(on: Feature[]) {
  const set = new Set(on);
  const data = scene(set);
  const store = set.has('live') ? ui.createLiveStore({legend: {status: {kind: 'state', values: [{value: 'up', tone: 'ok', word: 'up'}]}}, scenes: data}) : undefined;
  if (store) store.apply({part_id: 'zz_c', kind: 'state', value: 'up', at: 1});
  return render(<ui.GraphView data={data} {...(store ? {live: store} : {})} {...(set.has('select') ? {interaction: 'select' as const, onSelect: () => {}, selected: []} : {})} />);
}

describe('the role of a drawing against every focusable kind (adversary)', () => {
  it('in every combination of focus, collapsed, nested, mark, badge, direct pill, select and live, collapsed and expanded', () => {
    for (const on of subsets()) {
      const what = on.join('+') || 'plain';
      const {container} = draw(on);
      const svg = container.querySelector('svg.sa-scene') as SVGSVGElement;
      check(svg, what, on.includes('select'));
      for (const b of [...svg.querySelectorAll('[role="button"][aria-expanded="false"]')]) fireEvent.click(b);
      for (const b of [...svg.querySelectorAll('[role="button"][aria-expanded="false"]')]) fireEvent.click(b);
      check(svg, `${what} expanded`, on.includes('select'));
      cleanup();
    }
  });

  it('keeps no stale role when the scene of one GraphView gains and loses its links', () => {
    const steps: Feature[][] = [[], ['focus'], [], ['collapsed'], [], ['mark'], [], ['nested'], [], ['select'], []];
    const {container, rerender} = render(<ui.GraphView data={scene(new Set())} />);
    for (const on of steps) {
      const set = new Set(on);
      rerender(<ui.GraphView data={scene(set)} {...(set.has('select') ? {interaction: 'select' as const, onSelect: () => {}, selected: []} : {})} />);
      check(container.querySelector('svg.sa-scene') as SVGSVGElement, `after ${on.join('+') || 'plain'}`, set.has('select'));
    }
  });

  it('in GraphSwitch, on either view, after each switch', () => {
    const plain = scene(new Set());
    const linked = {...scene(new Set(['focus', 'collapsed'])), view: {id: 'zz_v/edges', title: 'Zz', layout: 'layers', implicit: true}};
    const data: GraphSwitchData = {views: [plain, linked]};
    const {container} = render(<ui.GraphSwitch data={data} />);
    const svg = () => container.querySelector('svg.sa-scene') as SVGSVGElement;
    check(svg(), 'switch, hubs', false);
    fireEvent.click(container.querySelectorAll('button.sa-switch__choice')[1]);
    check(svg(), 'switch, edges', false);
    expect(svg().getAttribute('role')).toBe('group');
    fireEvent.click(container.querySelectorAll('button.sa-switch__choice')[0]);
    check(svg(), 'switch, hubs again', false);
    expect(svg().getAttribute('role')).toBe('img');
  });

  it('in <metaspec-graph>, as its scene is replaced', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      el.scene = scene(new Set());
      document.body.append(el);
    });
    const svg = () => el.shadowRoot!.querySelector('svg.sa-scene') as SVGSVGElement;
    check(svg(), 'element, plain', true);
    // The element always draws in select mode (selectProps): its parts are buttons, so a group.
    expect(svg().getAttribute('role')).toBe('group');
    for (const on of [['focus'], ['collapsed'], ['nested'], ['mark'], []] as Feature[][]) {
      await act(async () => {
        el.scene = scene(new Set(on));
      });
      check(svg(), `element, ${on.join('+') || 'plain'}`, true);
    }
    expect(svg().getAttribute('role')).toBe('group');
  });
});
