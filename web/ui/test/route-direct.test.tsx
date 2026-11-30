/**
 * story:rows-route-direct (D360 to D365): the docs site draws a direct scene as the static page
 * does. The wants are the committed static SVGs of the same scenes
 * (fixtures/expected/route-direct/<name>.svg), which crates/metaspec-layout writes: per edge
 * the path, the stroke width and whether it has a pill, drawn over the boxes with the marks
 * (D366); the edges before the boxes; an arrowhead in user units. A layered scene keeps a pill per edge and its edges after the boxes.
 */
import {cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene} from '../src/index.js';

const fixtures = resolve(process.cwd(), '../../fixtures/expected');

afterEach(() => cleanup());

type Drawn = {d: string; stroke: number; pill: boolean};

/** Per edge of a static SVG, by its link id: its path, stroke width (1.4 without a style) and whether the layer of the marks holds its pill. */
function staticEdges(svg: string): Map<string, Drawn> {
  const out = new Map<string, Drawn>();
  const unesc = (s: string) => s.replace(/&gt;/g, '>').replace(/&lt;/g, '<').replace(/&quot;/g, '"').replace(/&amp;/g, '&');
  const re = /<g class="edge[^"]*" id="[^"]*" data-id="([^"]*)"><title>[^<]*<\/title><path d="([^"]*)"[^>]*?(?: style="stroke-width:([0-9.]+)")?\/>/g;
  for (const m of svg.matchAll(re)) out.set(unesc(m[1]), {d: m[2], stroke: m[3] ? Number(m[3]) : 1.4, pill: false});
  const marks = svg.slice(svg.indexOf('<g class="marks">'));
  const pills = /<g class="edge[^"]* marked" data-id="([^"]*)"><title>[^<]*<\/title><rect class="pill"/g;
  for (const m of marks.matchAll(pills)) out.get(unesc(m[1]))!.pill = true;
  return out;
}

describe('a direct scene on the docs site', () => {
  for (const name of ['tangled', 'rolled']) {
    it(`draws ${name} as the static page does`, () => {
      const scene = JSON.parse(readFileSync(join(fixtures, `route-direct/${name}.json`), 'utf8')) as Scene;
      const want = staticEdges(readFileSync(join(fixtures, `route-direct/${name}.svg`), 'utf8'));
      expect(want.size, 'the static SVG draws every edge').toBe(scene.edges.length);
      expect(scene.edges.every((e) => e.weight !== undefined), 'every edge has a weight').toBe(true);
      const {container} = render(<ui.GraphView data={scene} />);
      const svg = container.querySelector('svg.sa-scene')!;
      const groups = [...svg.children].filter((c) => c.tagName.toLowerCase() === 'g');
      // The layer of the marks, drawn last: the pills of the edges with a finding (D366).
      const marks = groups[groups.length - 1];
      for (const e of scene.edges) {
        const g = container.querySelector(`g.sa-scene__edge[data-id="${e.id}"]`);
        expect(g, e.id).not.toBeNull();
        const w = want.get(e.id)!;
        const path = g!.querySelector('path')!;
        expect(path.getAttribute('d'), `${e.id}: the path`).toBe(w.d);
        const style = path.getAttribute('style') ?? '';
        const stroke = /stroke-width:\s*([0-9.]+)/.exec(style);
        expect(stroke ? Number(stroke[1]) : 1.4, `${e.id}: the stroke of weight ${e.weight}`).toBe(w.stroke);
        expect(g!.querySelector('rect.sa-scene__pill'), `${e.id}: no pill under the boxes`).toBeNull();
        const pill = marks.querySelector(`g.sa-scene__edge[data-id="${e.id}"] rect.sa-scene__pill`);
        expect(pill !== null, `${e.id}: a pill over the boxes only with a finding`).toBe(w.pill);
        expect(w.pill, e.id).toBe(e.findings.length > 0);
      }
      const edges = groups.findIndex((c) => c.querySelector('g.sa-scene__edge') !== null);
      const boxes = groups.findIndex((c) => c.querySelector('g.sa-scene__box') !== null);
      expect(edges, 'edges drawn').toBeGreaterThanOrEqual(0);
      expect(edges, 'the edges behind the boxes').toBeLessThan(boxes);
      expect(svg.querySelector('marker')!.getAttribute('markerUnits')).toBe('userSpaceOnUse');
    });
  }

  it('draws a marked edge at least 2.4 px, wider only by a weight drawn wider (D367)', () => {
    const scene = JSON.parse(readFileSync(join(fixtures, 'route-direct/rolled.json'), 'utf8')) as Scene;
    const marked = {...scene, edges: scene.edges.map((e) => ({...e, findings: [1]}))};
    const {container} = render(<ui.GraphView data={marked} />);
    const weights = new Set(marked.edges.map((e) => e.weight));
    expect(weights.has(1) && weights.has(4), 'edges of weight 1 and 4').toBe(true);
    for (const e of marked.edges) {
      const path = container.querySelector(`g.sa-scene__edge--marked[data-id="${e.id}"] path`)!;
      const stroke = /stroke-width:\s*([0-9.]+)/.exec(path.getAttribute('style') ?? '');
      // No style leaves the CSS of a marked edge, 2.4 px.
      const got = stroke ? Number(stroke[1]) : 2.4;
      const want = Math.max(2.4, Math.round(Math.min(1.4 + 0.8 * Math.log2(e.weight!), 6) * 100) / 100);
      expect(got, `${e.id} of weight ${e.weight}`).toBe(want);
    }
  });

  it('keeps a layered scene as it was: a pill per edge, the edges over the boxes', () => {
    const page = JSON.parse(readFileSync(join(fixtures, 'site/orchard/pages/layout/hillside.json'), 'utf8'));
    const views = Object.values(page.data as Record<string, unknown>)
      .flatMap((d) => ((d as {views?: Scene[]}).views ?? [d as Scene]))
      .filter((s) => (s as Scene).view?.layout === 'rows' && (s as Scene).edges?.length > 0) as Scene[];
    expect(views.length).toBeGreaterThan(0);
    for (const scene of views) {
      expect(scene.edges.every((e) => e.weight === undefined)).toBe(true);
      const {container} = render(<ui.GraphView data={scene} />);
      const svg = container.querySelector('svg.sa-scene')!;
      expect(svg.querySelectorAll('g.sa-scene__edge rect.sa-scene__pill').length).toBe(scene.edges.length);
      expect(svg.querySelector('marker')!.getAttribute('markerUnits')).toBeNull();
      const groups = [...svg.children].filter((c) => c.tagName.toLowerCase() === 'g');
      const edges = groups.findIndex((c) => c.querySelector('g.sa-scene__edge') !== null);
      const boxes = groups.findIndex((c) => c.querySelector('g.sa-scene__box') !== null);
      expect(boxes).toBeLessThan(edges);
      cleanup();
    }
  });
});
