/**
 * ResultSections on the hand-written results of fixtures/expected/search/best/: the front block
 * with its members, the mark of the front and of the best variant in the table, the strategy and
 * the beam width, a variant that is not feasible shown as such and never marked, and the member
 * baseline of the front drawn as the baseline row. The component reads `front`, `best` and
 * `feasible`; it computes no order. No word of a pack is written here.
 */
import {cleanup, render, within} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {ResultData} from '../src/index.js';

const best = join(resolve(process.cwd(), '../../fixtures'), 'expected/search/best');

function read(name: string): ResultData {
  return JSON.parse(readFileSync(join(best, `${name}.json`), 'utf8')) as ResultData;
}

function front(container: HTMLElement): HTMLElement {
  const block = container.querySelector<HTMLElement>('.sa-result__front');
  if (!block) throw new Error('no front block');
  return block;
}

/** The members of the front block, in the order drawn. */
function members(container: HTMLElement): string[] {
  return [...front(container).querySelectorAll<HTMLElement>('[data-front]')].map((m) => m.dataset.front ?? '');
}

function row(container: HTMLElement, id: string): HTMLTableRowElement {
  const found = container.querySelector<HTMLTableRowElement>(`.sa-result__variants tbody tr#variant-${id}`);
  if (!found) throw new Error(`no row of ${id}`);
  return found;
}

afterEach(() => {
  cleanup();
  window.history.replaceState(null, '', '/');
});

describe('front and best: a beam result whose front is one variant', () => {
  const result = read('beam-best');
  const winner = result.best!;
  const infeasible = result.variants.find((v) => v.score.feasible === false)!;

  it('the fixture is the one the story names', () => {
    expect(result.strategy).toBe('beam');
    expect(result.beam_width).toBe(2);
    expect(result.front).toEqual([winner]);
    expect(infeasible).toBeDefined();
  });

  it('lists the front as its own block above the table, with exactly its one variant', () => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    expect(members(container)).toEqual([winner]);
    const table = container.querySelector('.sa-result__variants')!;
    expect(front(container).compareDocumentPosition(table) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(within(front(container)).getByRole('link', {name: winner}).getAttribute('href')).toBe(`#variant-${winner}`);
  });

  it('marks the front and the best variant by a named mark, not by colour alone', () => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    const r = row(container, winner);
    expect(within(r).getByRole('img', {name: 'in the front'}).textContent).toBe('front');
    expect(within(r).getByRole('img', {name: 'best variant'}).textContent).toBe('best');
    expect(within(front(container)).getByRole('img', {name: 'best variant'}).textContent).toBe('best');
    expect(container.querySelectorAll('.sa-result__mark--best').length).toBe(2);
  });

  it('shows the strategy beam and the beam width 2', () => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    const facts = container.querySelector('.sa-result__facts')?.textContent ?? '';
    expect(facts).toContain('strategy beam');
    expect(facts).toContain('beam width 2');
  });

  it('shows the variant that is not feasible as such and never marks it', () => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    const r = row(container, infeasible.id);
    expect(r.querySelector('[data-col="mark"]')?.textContent).toBe('not feasible');
    expect(r.querySelector('.sa-result__mark')).toBeNull();
    expect(members(container)).not.toContain(infeasible.id);
  });

  it('never marks a variant that is not feasible, even when the result names it in the front and as best', () => {
    const changed = structuredClone(result);
    changed.front = [infeasible.id];
    changed.best = infeasible.id;
    const {container} = render(<ui.ResultSections data={{result: changed}} />);
    expect(row(container, infeasible.id).querySelector('.sa-result__mark')).toBeNull();
    expect(members(container)).toEqual([]);
    expect(container.querySelector('.sa-result__mark')).toBeNull();
  });

  it('computes no order: the marks follow the front and best the result records', () => {
    const changed = structuredClone(result);
    const other = changed.variants.find((v) => v.id !== winner)!;
    other.score.feasible = true;
    changed.front = [other.id];
    changed.best = other.id;
    const {container} = render(<ui.ResultSections data={{result: changed}} />);
    expect(members(container)).toEqual([other.id]);
    expect(row(container, winner).querySelector('.sa-result__mark')).toBeNull();
    expect(within(row(container, other.id)).getByRole('img', {name: 'best variant'})).toBeTruthy();
  });
});

describe('front and best: the baseline and an incomparable variant', () => {
  const result = read('baseline-front');
  const variant = result.front!.find((m) => m !== 'baseline')!;

  it('the fixture is the one the story names', () => {
    expect(result.front).toEqual(['baseline', variant]);
    expect(result.best).toBeUndefined();
    expect((result.baseline.score.kpis ?? []).length).toBe(2);
  });

  it('draws the baseline row and the incomparable variant in the front block, and no best mark', () => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    expect(members(container)).toEqual(['baseline', variant]);
    const baseline = front(container).querySelector('[data-front="baseline"]')!;
    expect(baseline.textContent).toContain('the document as written');
    expect(baseline.querySelector('.sa-result__mark')).toBeNull();
    expect(within(row(container, variant)).getByRole('img', {name: 'in the front'})).toBeTruthy();
    expect(container.querySelector('.sa-result__mark--best')).toBeNull();
    expect(container.textContent).not.toContain('best variant');
  });
});
