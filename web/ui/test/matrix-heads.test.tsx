/**
 * The heads of MatrixTable wrap (story:view-wrap-width, D271): no rule of styles.css that matches a
 * head cell (`th.sa-matrix__head`, a column's or a row's part) or anything drawn inside it (the
 * part's id is a `code`) keeps `white-space: nowrap`, so a table with long part names narrows; the
 * cells keep theirs. Matched with Element.matches on the drawn table. On a hand-written scene of
 * invented words.
 */
import {cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Matrix, MatrixHead, Scene} from '../src/index.js';

afterEach(cleanup);

const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');

/** The selectors of the rules of styles.css outside at-rules that keep `white-space: nowrap`, one each. */
const nowrap: string[] = css
  .split('}')
  .map((r) => r.split('{'))
  .filter((p) => p.length === 2 && /white-space\s*:\s*nowrap/.test(p[1]))
  .flatMap(([s]) => s.split(',').map((one) => one.trim()));

/** The selectors of `nowrap` that match `e`. */
function matching(e: Element): string[] {
  return nowrap.filter((s) => {
    try {
      return e.matches(s);
    } catch {
      return false;
    }
  });
}

function head(id: string, block: string): MatrixHead {
  return {id, block, block_label: block, colour: 'c1', group: block, findings: [], title: id};
}

function scene(): Scene {
  const matrix: Matrix = {
    targets: [head('zz_a_target_with_a_long_long_name', 'zz_kilo')],
    callers: [head('zz_a_caller_with_a_long_long_name', 'zz_lima')],
    cells: [
      {
        caller: 'zz_a_caller_with_a_long_long_name',
        target: 'zz_a_target_with_a_long_long_name',
        names: ['zz_op'],
        links: ['zz_a_caller_with_a_long_long_name->zz_a_target_with_a_long_long_name:zz_op'],
        findings: [],
      },
    ],
    parts: [],
    links: [],
    marks: [],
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

describe('MatrixTable heads', () => {
  it('draws the column and row heads as th.sa-matrix__head', () => {
    const {container} = render(<ui.GraphView data={scene()} />);
    const heads = container.querySelectorAll('th.sa-matrix__head');
    expect(heads.length).toBe(2);
    expect([...heads].map((h) => h.getAttribute('scope'))).toEqual(['col', 'row']);
  });

  it('matches no nowrap rule on a head or inside it, and one on each cell', () => {
    const {container} = render(<ui.GraphView data={scene()} />);
    const heads = [...container.querySelectorAll('th.sa-matrix__head')];
    const inside = heads.flatMap((h) => [h, ...h.querySelectorAll('*')]);
    expect(inside.some((e) => e.tagName === 'CODE')).toBe(true);
    expect(inside.flatMap((e) => matching(e).map((s) => `${s} on <${e.tagName.toLowerCase()}>`))).toEqual([]);
    const cells = [...container.querySelectorAll('td.sa-matrix__cell')];
    expect(cells.length).toBe(1);
    for (const c of cells) expect(matching(c).length).toBeGreaterThan(0);
  });
});
