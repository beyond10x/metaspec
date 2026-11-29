/**
 * The heads of MatrixTable wrap (story:view-wrap-width, D271), attacked: no rule of styles.css
 * that matches a head cell of the matrix, or anything drawn inside one (the part's id is drawn in
 * a `code`), keeps `white-space: nowrap`, so a long part name can break and the table narrows.
 * Matched with Element.matches on the drawn table, not by reading selectors. On a hand-written
 * scene of invented words.
 */
import {cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Matrix, MatrixHead, Scene} from '../src/index.js';

afterEach(cleanup);

const css = readFileSync(resolve(process.cwd(), 'src/styles.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');

/** The rules of styles.css outside at-rules: [one selector, declarations]. */
const rules: [string, string][] = css
  .split('}')
  .map((r) => r.split('{'))
  .filter((p) => p.length === 2)
  .flatMap(([s, b]) => s.split(',').map((one): [string, string] => [one.trim(), b.trim()]));

function head(id: string, block: string): MatrixHead {
  return {id, block, block_label: block, colour: 'c1', group: block, findings: [], title: id};
}

function scene(): Scene {
  const caller = 'zz-a-caller-with-a-long-long-name';
  const target = 'zz-a-target-with-a-long-long-name';
  const matrix = {
    targets: [head(target, 'zz_kilo')],
    callers: [head(caller, 'zz_lima')],
    cells: [{caller, target, names: ['zz_op'], links: [`${caller}->${target}:zz_op`], findings: []}],
    parts: [],
    links: [],
    marks: [],
  } as unknown as Matrix;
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
  } as Scene;
}

describe('MatrixTable heads, attacked', () => {
  it('no nowrap rule matches a head or the part name drawn inside it', () => {
    const {container} = render(<ui.GraphView data={scene()} />);
    const heads = [...container.querySelectorAll('th.sa-matrix__head')];
    expect(heads.length).toBe(2);
    const inside = heads.flatMap((h) => [h, ...h.querySelectorAll('*')]);
    expect(inside.some((e) => e.tagName === 'CODE')).toBe(true);
    const hits: string[] = [];
    for (const [selector, body] of rules) {
      if (!/white-space\s*:\s*nowrap/.test(body)) continue;
      for (const e of inside) {
        let m = false;
        try {
          m = e.matches(selector);
        } catch {
          m = false;
        }
        if (m) hits.push(`${selector} matches <${e.tagName.toLowerCase()}> in a head`);
      }
    }
    expect(hits).toEqual([]);
  });
});
