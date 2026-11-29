/**
 * Adversarial cases of the front and the best variant in ResultSections: every result under
 * fixtures/expected/search/ (the machine-written ones of the strategies and the gate, the
 * recorded ones of both packs, the hand-written ones) is drawn and compared with what it records:
 * the front block lists exactly `front` in its order, a row carries the mark "front" exactly when
 * its id is in `front` and the mark "best" exactly when it is `best`, a row whose score records
 * `feasible` false reads "not feasible" and carries no mark, the facts name `strategy` and
 * `beam_width` exactly when the result has them, and a result written before the order has no
 * front block, no column of marks and no mark. A link of the front block reaches its row also when
 * a filter of the table is set. No word of a pack is written here.
 */
import {cleanup, fireEvent, render, within} from '@testing-library/react';
import {readdirSync, readFileSync, statSync} from 'node:fs';
import {join, relative, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {ResultData} from '../src/index.js';

const search = join(resolve(process.cwd(), '../../fixtures'), 'expected/search');

function walk(dir: string): string[] {
  return readdirSync(dir)
    .sort()
    .flatMap((n) => {
      const p = join(dir, n);
      return statSync(p).isDirectory() ? walk(p) : n.endsWith('.json') ? [p] : [];
    });
}

const results = walk(search)
  .map((p) => [relative(search, p), JSON.parse(readFileSync(p, 'utf8')) as ResultData] as const)
  .filter(([, r]) => r.format === 'metaspec-result/1');
if (results.length < 20) throw new Error(`fixtures/expected/search holds ${results.length} results`);

const ordered = results.filter(([, r]) => r.front !== undefined || r.best !== undefined);
const before = results.filter(([, r]) => r.front === undefined && r.best === undefined && r.variants.every((v) => v.score.feasible === undefined));
if (ordered.length < 10) throw new Error(`${ordered.length} results record a front or a best variant`);
if (before.length < 1) throw new Error('no result written before the order');

function row(container: HTMLElement, id: string): HTMLTableRowElement {
  const found = container.querySelector<HTMLTableRowElement>(`.sa-result__variants tbody tr#variant-${id}`);
  if (!found) throw new Error(`no row of ${id}`);
  return found;
}

function names(el: HTMLElement): string[] {
  return within(el)
    .queryAllByRole('img')
    .map((m) => m.getAttribute('aria-label') ?? '');
}

afterEach(() => {
  cleanup();
  window.history.replaceState(null, '', '/');
});

describe('every result that records an order is drawn as it records it', () => {
  for (const [name, result] of ordered) {
    it(`${name}: the front block, the marks of each row and the facts`, () => {
      const {container} = render(<ui.ResultSections data={{result}} />);
      const block = container.querySelector<HTMLElement>('.sa-result__front');
      expect(block, 'front block').not.toBeNull();
      const members = [...block!.querySelectorAll<HTMLElement>('[data-front]')].map((m) => m.dataset.front);
      expect(members).toEqual(result.front ?? []);
      for (const v of result.variants) {
        const r = row(container, v.id);
        const cell = r.querySelector<HTMLElement>('[data-col="mark"]');
        expect(cell, `${v.id} mark cell`).not.toBeNull();
        if (v.score.feasible === false) {
          expect(cell!.textContent, v.id).toBe('not feasible');
          expect(names(r), v.id).toEqual([]);
          continue;
        }
        const want = [...((result.front ?? []).includes(v.id) ? ['in the front'] : []), ...(result.best === v.id ? ['best variant'] : [])];
        expect(names(r), v.id).toEqual(want);
        for (const m of within(r).queryAllByRole('img')) expect((m.textContent ?? '').trim(), `${v.id}: a mark has a word`).not.toBe('');
      }
      const table = container.querySelector<HTMLElement>('.sa-result__variants')!;
      expect(within(table).queryAllByRole('img', {name: 'best variant'}).length).toBe(result.best === undefined ? 0 : 1);
      const facts = container.querySelector('.sa-result__facts')?.textContent ?? '';
      if (result.strategy === undefined) expect(facts).not.toContain('strategy');
      else expect(facts).toContain(`strategy ${result.strategy.replace(/_/g, ' ')}`);
      if (result.beam_width === undefined) expect(facts).not.toContain('beam width');
      else expect(facts).toContain(`beam width ${result.beam_width}`);
    });
  }
});

describe('a result written before the order', () => {
  for (const [name, result] of before) {
    it(`${name}: no front block, no column of marks and no mark`, () => {
      const {container} = render(<ui.ResultSections data={{result}} />);
      expect(container.querySelector('.sa-result__front')).toBeNull();
      const heads = [...container.querySelectorAll('.sa-result__variants thead th')].map((th) => (th.textContent ?? '').trim());
      expect(heads).not.toContain('front and best');
      expect(container.querySelector('[data-col="mark"]')).toBeNull();
      expect(within(container).queryAllByRole('img')).toEqual([]);
      const facts = container.querySelector('.sa-result__facts')?.textContent ?? '';
      expect(facts).not.toContain('strategy');
      expect(facts).not.toContain('beam width');
    });
  }
});

describe('the links of the front block', () => {
  it('each link of the front block reaches its row, also when the search of the table hides that row', () => {
    const [, result] = results.find(([n]) => n === join('best', 'beam-best.json'))!;
    const winner = result.best!;
    const other = result.variants.find((v) => v.id !== winner)!;
    const {container} = render(<ui.ResultSections data={{result}} />);
    const box = within(container).getByRole('searchbox');
    fireEvent.change(box, {target: {value: other.id}});
    expect(container.querySelector(`tr#variant-${winner}`), 'the search hides the row of the best variant').toBeNull();
    const block = container.querySelector<HTMLElement>('.sa-result__front')!;
    expect([...block.querySelectorAll<HTMLElement>('[data-front]')].map((m) => m.dataset.front)).toEqual([winner]);
    for (const a of within(block).queryAllByRole('link')) {
      const href = a.getAttribute('href') ?? '';
      const target = () => container.querySelector(href);
      if (!target()) fireEvent.click(a);
      expect(target(), `the link ${href} of the front block reaches no row`).not.toBeNull();
    }
  });
});
