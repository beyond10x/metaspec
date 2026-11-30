/**
 * Adversary pass 1 on story:graph-variant-diff (D498): GraphView given a `change` it does not
 * know, as a scene of another metaspec release or another writer may carry. Stub scenes of
 * invented `zz_` words. No network.
 */
import {cleanup, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene, SceneBox} from '../src/index.js';

afterEach(() => cleanup());

function box(id: string, x: number, more: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'blue', group: 'zz_group', container: false, on_border: false, ghost: false, findings: [], title: `${id} title`, x, y: 10, w: 120, h: 40, ...more};
}

function scene(): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id: 'zz_v', title: 'zz V', layout: 'nested', implicit: false},
    width: 400,
    height: 80,
    rows: [],
    boxes: [box('zz_a', 10), box('zz_b', 200)],
    edges: [
      {
        id: 'zz_a->zz_b:zz_op',
        from: 'zz_a',
        to: 'zz_b',
        label: 'zz_op',
        points: [
          [130, 30],
          [200, 30],
        ],
        label_at: {x: 145, y: 21, w: 40, h: 18},
        findings: [],
        title: 'zz_a to zz_b',
      },
    ],
    marks: [],
    legend: [],
  };
}

describe('two variants of a document: a change GraphView does not know (adversary)', () => {
  it('vdiff-web-adv:stray: an unknown change word draws no `undefined` class or title line', () => {
    const s = scene();
    (s.boxes[0] as {change?: string}).change = 'zz_moved';
    (s.edges[0] as {change?: string}).change = 'zz_moved';
    const {container} = render(<ui.GraphView data={s} />);
    const html = container.innerHTML;
    expect(html).not.toContain('undefined');
    for (const g of container.querySelectorAll('g.sa-scene__box, g.sa-scene__edge')) {
      expect(g.getAttribute('class'), g.getAttribute('data-id') ?? '').not.toMatch(/--undefined\b/);
      expect(g.querySelector(':scope > title')!.textContent, g.getAttribute('data-id') ?? '').not.toMatch(/undefined/);
    }
  });
});
