/**
 * ResultSections on the recorded results of both fixture packs (fixtures/expected/search/<pack>.json),
 * on the hand-written results of fixtures/expected/search/page/ and on the committed document page
 * that holds one: the rows of the variants with their edits, scores and verdicts, a failed
 * variant, the stop reason in words, the empty state, the filters in the address, and that the
 * component computes no comparison. No word of a pack is written here.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {readdirSync, readFileSync, statSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {ResultData, ResultSectionsData} from '../src/index.js';

const fixtures = resolve(process.cwd(), '../../fixtures');
const search = join(fixtures, 'expected/search');

function read<T>(path: string): T {
  return JSON.parse(readFileSync(path, 'utf8')) as T;
}

const recorded = readdirSync(search)
  .filter((n) => n.endsWith('.json'))
  .sort()
  .map((n) => [n.replace(/\.json$/, ''), read<ResultData>(join(search, n))] as const);
if (recorded.length < 2) throw new Error(`fixtures/expected/search holds ${recorded.length} recorded results`);

const page = (name: string) => read<ResultData>(join(search, 'page', `${name}.json`));

/** The hand-written result with a better, a worse and a failed variant: the one that is no stop-<reason> result. */
const failedName = (() => {
  const names = readdirSync(join(search, 'page'))
    .filter((n) => n.endsWith('.json') && !n.startsWith('stop-'))
    .map((n) => n.replace(/\.json$/, ''));
  if (names.length !== 1) throw new Error(`fixtures/expected/search/page holds ${names.length} results besides the stop results`);
  return names[0];
})();

const SENTENCES: Record<string, RegExp> = {
  deadline: /Stopped: the time limit passed\./,
  budget: /Stopped: the budget was used up after (\d+) candidates\./,
  no_better_neighbour: /Stopped: no better neighbour was left to move to\./,
  exhausted: /Stopped: every candidate was scored\./,
};

function rows(container: HTMLElement): HTMLTableRowElement[] {
  return [...container.querySelectorAll<HTMLTableRowElement>('.sa-result__variants tbody tr')];
}

afterEach(() => {
  cleanup();
  window.history.replaceState(null, '', '/');
});

describe('stop reason', () => {
  for (const reason of Object.keys(SENTENCES)) {
    it(`stop reason ${reason} is drawn in its own words`, () => {
      const result = page(`stop-${reason.replace(/_/g, '-')}`);
      expect(result.stop.reason).toBe(reason);
      const {container} = render(<ui.ResultSections data={{result}} />);
      const text = container.textContent ?? '';
      const found = Object.entries(SENTENCES).filter(([, re]) => re.test(text));
      expect(found.map(([r]) => r)).toEqual([reason]);
      if (reason === 'budget') {
        expect(Number(SENTENCES.budget.exec(text)?.[1])).toBe(result.stop.evaluated);
      }
    });
  }
});

describe('ResultSections', () => {
  it.each(recorded)('draws one row per variant of the recorded result of %s, with its edits and verdicts', (_name, result) => {
    const {container} = render(<ui.ResultSections data={{result}} />);
    const drawn = rows(container);
    expect(drawn.length).toBe(result.variants.length);
    result.variants.forEach((v, n) => {
      const row = drawn[n];
      expect(row.querySelector('th')?.textContent).toBe(v.id);
      const lines = [...row.querySelectorAll('.sa-result__edit')].map((e) => e.textContent);
      expect(lines.length).toBe(v.edits.edits.length);
      v.edits.edits.forEach((e, k) => {
        if (e.op === 'set_field') expect(lines[k]).toBe(`${e.subject} ${e.path}: – -> ${typeof e.value === 'string' ? e.value : JSON.stringify(e.value)}`);
      });
      for (const [id, verdict] of Object.entries(v.score.verdicts ?? {})) {
        const cell = row.querySelector(`[data-kpi="${id}"]`);
        expect(cell?.textContent, `${v.id} ${id}`).toContain(verdict.replace('_', ' '));
      }
    });
    expect(container.textContent).toContain(`${result.runs} tool runs`);
  });

  it('draws a better, a worse and a failed variant; the failed one shows its state and no values', () => {
    const result = page(failedName);
    const written = [{subject: 'part:zz_one', path: 'zz_size', value: 'zz_written'}];
    const subject = result.variants[0].edits.edits[0];
    if (subject.op === 'set_field') written.push({subject: subject.subject, path: subject.path, value: 'zz_as_written'});
    const units = Object.fromEntries((result.baseline.score.kpis ?? []).map((k) => [k.id, `zz_unit_${k.id}`]));
    const {container} = render(<ui.ResultSections data={{result, units, written}} />);
    const drawn = rows(container);
    expect(drawn.length).toBe(3);
    expect(container.querySelectorAll('.sa-result__better').length).toBeGreaterThan(0);
    expect(container.querySelectorAll('.sa-result__worse').length).toBeGreaterThan(0);
    // The value as written stands before the arrow.
    expect(drawn[0].querySelector('.sa-result__edit')?.textContent).toContain(': zz_as_written -> ');
    const failed = result.variants.findIndex((v) => v.score.state === 'failed');
    expect(failed).toBeGreaterThanOrEqual(0);
    const row = drawn[failed];
    expect(row.textContent).toContain('failed');
    for (const k of result.baseline.score.kpis ?? []) {
      expect(row.querySelector(`[data-kpi="${k.id}"]`)?.textContent, k.id).toBe('');
    }
    expect(row.querySelector('[data-col="valid"]')?.textContent).toBe('');
    expect(row.querySelector('[data-col="gated"]')?.textContent).toBe('');
    // The baseline: its KPI values with the unit and the direction of the catalogue row.
    const baseline = container.querySelector('.sa-result__baseline');
    for (const k of result.baseline.score.kpis ?? []) {
      expect(baseline?.textContent, k.id).toContain(`zz_unit_${k.id}`);
      expect(baseline?.textContent, k.id).toContain(`${k.direction} is better`);
    }
    expect(container.textContent).toContain(`seed ${result.seed}`);
    expect(container.textContent).toContain(`budget ${result.budget}`);
  });

  it('computes no comparison: the verdicts drawn are those of the result, whatever the values', () => {
    const result = structuredClone(page(failedName));
    const v = result.variants[0];
    const id = Object.keys(v.score.verdicts ?? {})[0];
    // The recorded verdict is changed and the value kept: the page draws the recorded one.
    const before = v.score.verdicts![id];
    const swapped = before === 'better' ? 'worse' : 'better';
    v.score.verdicts![id] = swapped;
    const {container} = render(<ui.ResultSections data={{result}} />);
    const cell = rows(container)[0].querySelector(`[data-kpi="${id}"]`);
    expect(cell?.textContent).toContain(swapped);
    expect(cell?.querySelector(`.sa-result__${swapped}`)).not.toBeNull();
  });

  it('says that no result was given when there is none', () => {
    const {container} = render(<ui.ResultSections data={null} />);
    expect(container.textContent).toContain('No run result');
    expect(container.querySelector('.sa-result__variants')).toBeNull();
  });

  it('sorts the rows and keeps every filter in the address', () => {
    const result = page(failedName);
    const {container, getByLabelText, getByRole} = render(<ui.ResultSections data={{result}} />);
    const ids = () => rows(container).map((r) => r.querySelector('th')?.textContent);
    expect(ids()).toEqual(['v1', 'v2', 'v3']);
    fireEvent.click(getByRole('button', {name: /^variant/}));
    expect(ids()).toEqual(['v3', 'v2', 'v1']);
    fireEvent.click(getByRole('button', {name: /^failed/}));
    expect(ids()).toEqual(['v3']);
    expect(window.location.search).toContain('state=failed');
    fireEvent.change(getByLabelText('Search'), {target: {value: 'v2'}});
    expect(window.location.search).toContain('q=v2');
    cleanup();

    window.history.replaceState(null, '', '/?state=ran');
    const again = render(<ui.ResultSections data={{result}} />);
    expect(rows(again.container).map((r) => r.querySelector('th')?.textContent)).toEqual(['v1', 'v2']);
  });

  it('the committed document page with a result draws it from its page data', () => {
    const site = join(fixtures, 'expected/site');
    const walk = (dir: string): string[] =>
      readdirSync(dir).flatMap((n) => (statSync(join(dir, n)).isDirectory() ? walk(join(dir, n)) : [join(dir, n)]));
    const withResult = walk(site)
      .filter((p) => p.includes('/pages/') && p.endsWith('.json'))
      .map((p) => read<{data: Record<string, unknown>}>(p))
      .map((p) => p.data.result as ResultSectionsData | null | undefined)
      .filter((d): d is ResultSectionsData => !!d);
    expect(withResult.length).toBeGreaterThan(1);
    for (const data of withResult) {
      const {container} = render(<ui.ResultSections data={data} />);
      expect(rows(container).length).toBe(data.result.variants.length);
      const edit = container.querySelector('.sa-result__edit')?.textContent ?? '';
      expect(edit).not.toContain(': – -> ');
      cleanup();
    }
  });
});
