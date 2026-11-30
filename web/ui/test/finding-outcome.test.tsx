/**
 * A drawn finding with an outcome (story:finding-outcome, D639): the title of its mark on the graph
 * and on a matrix reads "(unknown)" or "(excepted)" in place of "(not gated)", as its gate cell
 * in the list of findings does (D616). On a hand-written scene of invented words.
 */
import {cleanup, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Matrix, MatrixHead, Scene, SceneBox} from '../src/index.js';

afterEach(cleanup);

const marks = [
  {finding: 1, rule: 'zz_rule', gate: true, subject: 'part:zz_a'},
  {finding: 2, rule: 'zz_rule', gate: false, subject: 'part:zz_b'},
  {finding: 3, rule: 'zz_rule', gate: false, subject: 'part:zz_c', outcome: 'unknown' as const},
  {finding: 4, rule: 'zz_rule', gate: false, subject: 'part:zz_a', outcome: 'excepted' as const},
];

const titles = ['finding 1: zz_rule', 'finding 2: zz_rule (not gated)', 'finding 3: zz_rule (unknown)', 'finding 4: zz_rule (excepted)'];

describe('the mark of a finding with an outcome', () => {
  it('reads the outcome in the title of a graph mark', () => {
    const box = (id: string, x: number, findings: number[]): SceneBox => ({
      id, label: id, lines: [], colour: 'slate', group: 'g', container: false,
      on_border: false, ghost: false, findings, title: id, x, y: 20, w: 80, h: 30,
    });
    const scene: Scene = {
      format: 'metaspec-scene/1', document: 'zz/x.yaml', view: {id: 'zz_v', title: 'zz V', layout: 'rows', implicit: false},
      width: 400, height: 80, rows: [],
      boxes: [box('zz_a', 10, [1, 4]), box('zz_b', 110, [2]), box('zz_c', 210, [3])],
      edges: [],
      marks: marks.map((m, i) => ({...m, x: 20 + 100 * i, y: 20, w: 18})),
      legend: [],
    };
    const {container} = render(<ui.GraphView data={scene} />);
    const got = [...container.querySelectorAll('g.sa-scene__mark > title')].map((t) => t.textContent);
    expect(got).toEqual([
      `${titles[0]} on part:zz_a`,
      'finding 2: zz_rule on part:zz_b (not gated)',
      'finding 3: zz_rule on part:zz_c (unknown)',
      'finding 4: zz_rule on part:zz_a (excepted)',
    ]);
  });

  it('reads the outcome in the title of a matrix mark', () => {
    const head = (id: string, findings: number[]): MatrixHead => ({id, block: 'zz_k', block_label: 'zz_k', colour: 'c1', group: 'zz_k', findings, title: id});
    const matrix: Matrix = {
      targets: [head('zz_b', [2])],
      callers: [head('zz_a', [1, 4]), head('zz_c', [3])],
      cells: [
        {caller: 'zz_a', target: 'zz_b', names: ['zz_op'], links: ['zz_a->zz_b:zz_op'], findings: []},
        {caller: 'zz_c', target: 'zz_b', names: ['zz_op'], links: ['zz_c->zz_b:zz_op'], findings: []},
      ],
      parts: [],
      links: [],
      marks,
    } as Matrix;
    const scene: Scene = {
      format: 'metaspec-scene/1', document: 'zz/x.yaml', view: {id: 'zz_m', title: 'zz M', layout: 'matrix', implicit: false},
      width: 0, height: 0, rows: [], boxes: [], edges: [], marks: [], legend: [], matrix,
    };
    const {container} = render(<ui.GraphView data={scene} />);
    const got = new Map([...container.querySelectorAll('.sa-badge')].map((b) => [b.textContent, b.getAttribute('title')]));
    expect([1, 2, 3, 4].map((n) => got.get(`!${n}`))).toEqual(titles);
  });
});
