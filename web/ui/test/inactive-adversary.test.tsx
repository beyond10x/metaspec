/**
 * Adversary cases for story:graph-inactive-parts. A dimmed part stays a link or a button (D537), so
 * its text and focus ring fall under the contrast rules of design/metaspec.md ("text on a fill at
 * least 4.5:1", UX floor WCAG 2.2 AA). Stubbed scenes and committed CSS only; no network.
 */
import {act, cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene, SceneBox, SceneEdge} from '../src/index.js';

afterEach(() => cleanup());

function box(id: string, x: number, y: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {
    id, label: id, lines: [], colour: 'blue', group: 'g', container: false, on_border: false, ghost: false,
    findings: [], title: id, x, y, w: 80, h: 40, ...extra,
  };
}

function edge(id: string, from: string, to: string, extra: Partial<SceneEdge> = {}): SceneEdge {
  return {
    id, from, to, label: id, points: [[40, 40], [40, 100]], label_at: {x: 20, y: 60, w: 40, h: 18}, findings: [], title: id,
    ...extra,
  };
}

function scene(boxes: SceneBox[], edges: SceneEdge[], more: Partial<Scene> = {}): Scene {
  return {
    format: 'metaspec-scene/1', document: 'doc', view: {id: 'v', title: 'View', layout: 'rows', implicit: false},
    width: 640, height: 360, rows: [], boxes, edges, marks: [], legend: [], ...more,
  };
}

type Rgb = [number, number, number];
const hex = (s: string): Rgb => [1, 3, 5].map((i) => parseInt(s.slice(i, i + 2), 16)) as Rgb;
const over = (c: Rgb, under: Rgb, a: number): Rgb => c.map((v, i) => a * v + (1 - a) * under[i]) as Rgb;
function lum(c: Rgb): number {
  const f = c.map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2];
}
function ratio(a: Rgb, b: Rgb): number {
  const [x, y] = [lum(a), lum(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** The opacity a host gets by default on a dimmed box group: the fallback of the rule on `.sa-scene__box--inactive`. */
function inactiveOpacity(css: string, focus: boolean): number {
  const rules = [...css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^}]*)\}/g)].map((m) => ({selector: m[1].trim(), body: m[2]}));
  const pick = (want: (s: string) => boolean) =>
    rules.filter((r) => r.selector.split(',').some((s) => want(s.trim())) && /(?:^|;)\s*opacity\s*:/.test(r.body)).at(-1);
  const rule = (focus ? pick((s) => s.includes('sa-scene__box--inactive') && s.includes(':focus')) : undefined) ?? pick((s) => s === '.sa-scene__box--inactive');
  const value = /(?:^|;)\s*opacity\s*:\s*([^;]+)/.exec(rule?.body ?? '')?.[1].trim() ?? '1';
  return Number(/^var\(--sa-inactive-opacity,\s*([0-9.]+)\)$/.exec(value)?.[1] ?? value);
}

/** The page variables and the fill of each colour class of the committed palette, per theme. */
function palette(): {theme: string; bg: Rgb; fg: Rgb; link: Rgb; fills: [string, Rgb][]}[] {
  const css = readFileSync(resolve(process.cwd(), '../../fixtures/expected/site/palette.css'), 'utf8');
  const vars = (body: string) => Object.fromEntries([...body.matchAll(/--sa-([a-z-]+):(#[0-9a-f]{6})/g)].map((m) => [m[1], m[2]]));
  const light = vars(/:root\{([^}]*)\}/.exec(css)![1]);
  const dark = vars(/html\[data-theme='dark'\]\{([^}]*)\}/.exec(css)![1]);
  const fills = (dk: boolean) =>
    [...css.matchAll(/^(html\[data-theme='dark'\] )?\.sa-c-([a-z]+)\{--sa-fill:(#[0-9a-f]{6})/gm)]
      .filter((m) => Boolean(m[1]) === dk)
      .map((m) => [m[2], hex(m[3])] as [string, Rgb]);
  return [
    {theme: 'light', bg: hex(light.bg), fg: hex(light.fg), link: hex(light.link), fills: fills(false)},
    {theme: 'dark', bg: hex(dark.bg), fg: hex(dark.fg), link: hex(dark.link), fills: fills(true)},
  ];
}

describe('adversary: story:graph-inactive-parts', () => {
  it('adversary:contrast: a dimmed box that is still a button keeps 4.5:1 for its label and 3:1 for its focus ring, both themes', () => {
    // Reachability: the dimmed box is an enabled button in select mode (D537), so no "inactive
    // component" exemption applies.
    const {container} = render(<ui.GraphView data={scene([box('X', 20, 0)], [])} interaction="select" inactive={['X']} />);
    const x = container.querySelector('g.sa-scene__box[data-id="X"]')!;
    expect(x.classList.contains('sa-scene__box--inactive')).toBe(true);
    expect(x.getAttribute('role')).toBe('button');
    expect(x.hasAttribute('aria-disabled')).toBe(false);

    const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8');
    const a = inactiveOpacity(css, false);
    const af = inactiveOpacity(css, true);
    expect(a, 'the dimmed box must stay visible').toBeGreaterThan(0);
    const fails: string[] = [];
    for (const t of palette()) {
      expect(t.fills.length, t.theme).toBeGreaterThan(5);
      for (const [name, fill] of t.fills) {
        const r = ratio(over(t.fg, t.bg, a), over(fill, t.bg, a));
        if (r < 4.5) fails.push(`${t.theme} ${name}: label ${r.toFixed(2)}:1 at opacity ${a}`);
      }
      const ring = ratio(over(t.link, t.bg, af), t.bg);
      if (ring < 3) fails.push(`${t.theme}: focus ring ${ring.toFixed(2)}:1 at opacity ${af}`);
    }
    expect(fails).toEqual([]);
  });

  it('adversary:write-kinds: a toggle writes only class, data-inactive and the text of a <title>, in both modes', () => {
    const data = scene(
      [box('A', 20, 0), box('X', 200, 0), box('B', 380, 0), box('hub', 500, 200, {hub: true})],
      [edge('A->X', 'A', 'X'), edge('X->B', 'X', 'B')],
      {badges: [{id: 'X->hub', from: 'X', to: 'hub', label: 'call', at: {x: 210, y: 25, w: 50, h: 18}, findings: [], title: 'X->hub'}]},
    );
    for (const mode of ['navigate', 'select'] as const) {
      const {container, rerender, unmount} = render(<ui.GraphView data={data} interaction={mode} />);
      const svg = container.querySelector('svg.sa-scene')!;
      const observer = new MutationObserver(() => {});
      observer.observe(svg, {subtree: true, childList: true, attributes: true, characterData: true});
      for (const inactive of [['X'], []]) {
        act(() => rerender(<ui.GraphView data={data} interaction={mode} inactive={inactive} />));
        const records = observer.takeRecords();
        expect(records.length).toBeGreaterThan(0);
        for (const r of records) {
          const at = r.target.nodeType === 1 ? (r.target as Element) : r.target.parentElement!;
          if (r.type === 'attributes') expect(['class', 'data-inactive'], `${mode}: ${r.attributeName}`).toContain(r.attributeName);
          else expect(at.closest('title'), `${mode}: ${r.type} on ${at.outerHTML}`).not.toBeNull();
        }
      }
      observer.disconnect();
      unmount();
    }
  });

  it('adversary:every-group-of-an-edge: each element drawn for a dimmed edge (its pill too, direct edges included) carries the dim', () => {
    // A direct edge (rows `route: direct`, edges with a `weight`) with a finding: on the integration
    // branch its pill is drawn a second time, in the marks layer, as its own `g[data-id]`.
    const weighted = (e: SceneEdge, w: number) => ({...e, weight: w}) as SceneEdge;
    const data = scene(
      [box('A', 20, 0), box('X', 200, 0), box('B', 380, 0)],
      [weighted(edge('A->B', 'A', 'B', {findings: [1]}), 1), weighted(edge('X->B', 'X', 'B', {findings: [2]}), 3), weighted(edge('A->X', 'A', 'X'), 1)],
      {marks: [
        {finding: 1, rule: 'r', gate: true, subject: 'link:A->B', x: 30, y: 69, w: 22},
        {finding: 2, rule: 'r', gate: true, subject: 'link:X->B', x: 30, y: 69, w: 22},
      ]},
    );
    for (const mode of ['navigate', 'select'] as const) {
      const {container, unmount} = render(<ui.GraphView data={data} interaction={mode} inactive={['X']} />);
      for (const id of ['X->B', 'A->X']) {
        const drawn = [...container.querySelectorAll(`g[data-id="${id}"]`)];
        expect(drawn.length, `${mode} ${id}`).toBeGreaterThan(0);
        for (const g of drawn) {
          expect(g.classList.contains('sa-scene__edge--inactive'), `${mode} ${id}: ${g.getAttribute('class')}`).toBe(true);
          expect(g.getAttribute('data-inactive'), `${mode} ${id}`).toBe('true');
        }
      }
      for (const g of container.querySelectorAll('g[data-id="A->B"]')) expect(g.classList.contains('sa-scene__edge--inactive'), `${mode} A->B`).toBe(false);
      unmount();
    }
  });
});
