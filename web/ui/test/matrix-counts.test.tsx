/**
 * MatrixTable with `cells: count` (story:region-matrix-counts, D237): every cell draws its count and
 * carries its shade, the diagonal cell of a collapsed region counts the links inside it, and the
 * matrix says its total; a matrix without counts draws none of it. On a hand-written scene of
 * invented words.
 */
import {cleanup, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Matrix, MatrixHead, Scene} from '../src/index.js';

afterEach(cleanup);

function head(id: string, block: string, collapsed?: MatrixHead['collapsed']): MatrixHead {
  return {id, block, block_label: block, colour: 'c1', group: block, findings: [], title: id, collapsed};
}

const hold = head('zz_hold', 'zz_kilo', {parts: 2, view: 'zz_m/zz_hold', findings: [], members: []} as MatrixHead['collapsed']);

function scene(counted: boolean): Scene {
  const matrix: Matrix = {
    targets: [hold, head('zz_hub', 'zz_mike')],
    callers: counted ? [hold, head('zz_a', 'zz_lima'), head('zz_b', 'zz_lima')] : [head('zz_a', 'zz_lima'), head('zz_b', 'zz_lima')],
    cells: [
      ...(counted ? [{caller: 'zz_hold', target: 'zz_hold', names: ['zz_op'], links: ['zz_t1->zz_t2:zz_op', 'zz_t2->zz_t1:zz_op', 'zz_t1->zz_t1:zz_op'], findings: [], count: 3, shade: 1}] : []),
      {caller: 'zz_a', target: 'zz_hold', names: ['zz_op ×2'], links: ['zz_a->zz_t1:zz_op', 'zz_a->zz_t2:zz_op'], findings: [], count: 2, ...(counted ? {shade: 1} : {})},
      {caller: 'zz_a', target: 'zz_hub', names: Array.from({length: 12}, (_, k) => `zz_op${k}`), links: Array.from({length: 12}, (_, k) => `zz_a->zz_hub:zz_op${k}`), findings: [], ...(counted ? {count: 12, shade: 4} : {})},
      {caller: 'zz_b', target: 'zz_hub', names: ['zz_op'], links: ['zz_b->zz_hub:zz_op'], findings: [], ...(counted ? {count: 1, shade: 1} : {})},
    ],
    parts: [],
    links: [{id: 'zz_b->zz_ghost:zz_op', from: 'zz_b', to: 'zz_ghost', label: 'zz_op', findings: [], title: 'zz_b->zz_ghost:zz_op'}],
    marks: [],
    ...(counted ? {total: 19} : {}),
  } as Matrix;
  return {
    format: 'metaspec-scene/1',
    document: 'zz/x.yaml',
    view: {id: 'zz_m', title: 'zz M', layout: 'matrix', implicit: false},
    width: 0,
    height: 0,
    rows: [],
    boxes: [],
    edges: [],
    marks: [],
    legend: [],
    matrix,
  };
}

describe('MatrixTable with cells: count', () => {
  it('draws the count and the shade of every cell and the total', () => {
    const s = scene(true);
    const {container} = render(<ui.GraphView data={s} />);
    const cells = container.querySelectorAll('td.sa-matrix__cell');
    const m = s.matrix as Matrix & {cells: {count: number; shade: number}[]; total: number};
    expect(cells.length).toBe(m.cells.length);
    m.cells.forEach((c, i) => {
      expect(cells[i].classList.contains(`sa-matrix__shade-${c.shade}`), `${c.caller} ${c.target}`).toBe(true);
      expect(cells[i].querySelector('.sa-matrix__count')?.textContent, `${c.caller} ${c.target}`).toBe(String(c.count));
    });
    const diagonal = container.querySelectorAll('tbody tr')[1].querySelectorAll('td')[0];
    expect(diagonal.querySelector('.sa-matrix__count')?.textContent, 'the diagonal cell of the region').toBe('3');
    expect(container.querySelector('.sa-matrix__total')?.textContent).toContain('19 links in total');
  });

  it('draws no count, shade or total without them', () => {
    const {container} = render(<ui.GraphView data={scene(false)} />);
    expect(container.querySelectorAll('td.sa-matrix__cell').length).toBe(3);
    expect(container.querySelector('.sa-matrix__count')).toBeNull();
    expect(container.querySelector('[class*="sa-matrix__shade-"]')).toBeNull();
    expect(container.querySelector('.sa-matrix__total')).toBeNull();
    expect(container.textContent).not.toContain('in total');
  });
});
