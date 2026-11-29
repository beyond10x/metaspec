/**
 * ResultSections with figures (metaspec-score/1 `figures`, KPI values per subject of an axis): a
 * recorded result of a fixture pack, given invented figures and the verdicts of them under their
 * written names. The baseline lists its figures beside its KPI values; each figure is a column of
 * the variants with the value and the verdict the result records. No word of a pack is written here.
 */
import {cleanup, render} from '@testing-library/react';
import {readFileSync, readdirSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {ResultData, ScoreFigure} from '../src/index.js';

const search = resolve(process.cwd(), '../../fixtures/expected/search');
const first = readdirSync(search)
  .filter((n) => n.endsWith('.json'))
  .sort()[0];
const recorded = JSON.parse(readFileSync(join(search, first), 'utf8')) as ResultData;

const figure = (subject: string, value: number): ScoreFigure => ({
  id: 'zz_k',
  axis: 'zz_axis',
  subject,
  value,
  direction: 'higher',
  gate: false,
  source: 'simulate',
});

afterEach(() => {
  cleanup();
  window.history.replaceState(null, '', '/');
});

describe('ResultSections with figures', () => {
  it('draws the figures of the baseline and a column per figure with the recorded verdict', () => {
    const result = structuredClone(recorded);
    const ran = result.variants.findIndex((v) => v.score.state === 'ran');
    expect(ran).toBeGreaterThanOrEqual(0);
    result.baseline.score.figures = [figure('zz s', 2)];
    const v = result.variants[ran];
    v.score.figures = [figure('zz s', 3)];
    // The written name: a space of a part is `~s`.
    v.score.verdicts = {...(v.score.verdicts ?? {}), 'zz_k of zz_axis zz~ss': 'better'};

    const {container} = render(<ui.ResultSections data={{result, units: {zz_k: 'zz_unit'}}} />);

    const baseline = container.querySelector('.sa-result__baseline .sa-result__figures');
    expect(baseline, 'a table of the baseline figures').not.toBeNull();
    const row = baseline?.querySelector('tbody tr');
    expect([...(row?.querySelectorAll('td') ?? [])].map((c) => c.textContent)).toEqual([
      'zz_k',
      'zz_axis',
      'zz s',
      '2',
      'zz_unit',
      'higher is better',
    ]);

    const headers = [...container.querySelectorAll('.sa-result__variants thead th')].map((h) => h.textContent);
    expect(headers.some((h) => h?.startsWith('zz_k · zz_axis zz s (zz_unit)'))).toBe(true);
    const rows = [...container.querySelectorAll<HTMLTableRowElement>('.sa-result__variants tbody tr')];
    const drawn = rows.find((r) => r.querySelector('th')?.textContent === v.id);
    const cell = drawn?.querySelector('[data-figure="zz_k of zz_axis zz~ss"]');
    expect(cell?.textContent).toBe('3 better');
    for (const other of rows.filter((r) => r !== drawn)) {
      expect(other.querySelector('[data-figure="zz_k of zz_axis zz~ss"]')?.textContent).toBe('');
    }
  });
});
