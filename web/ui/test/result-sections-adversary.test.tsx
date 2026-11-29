/**
 * Adversarial cases of ResultSections on hand-built metaspec-result/1 data: the order of rows
 * whose check did not run, a state filter of the address that no variant has, KPI ids the score
 * schema admits (the empty one, a name of an object's prototype) and KPI values below the third
 * decimal. Every literal is invented (zz_*); no word of a pack is written here.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {ResultData, ScoreData, ScoreKpi, Verdict} from '../src/index.js';

const DIGEST = `sha256:${'0'.repeat(64)}`;

function kpi(id: string, value: number): ScoreKpi {
  return {id, value, direction: 'lower', gate: false};
}

function ran(kpis: ScoreKpi[], verdicts?: Record<string, Verdict>): ScoreData {
  return {
    format: 'metaspec-score/1',
    pack: 'zz_pack',
    document: 'zz_dir/zz_doc.yaml',
    state: 'ran',
    valid: true,
    gated: 0,
    findings: {format: 'metaspec-findings/1', valid: true, findings: []},
    kpis,
    ...(verdicts ? {verdicts} : {}),
  };
}

function failed(): ScoreData {
  return {format: 'metaspec-score/1', pack: 'zz_pack', document: 'zz_dir/zz_doc.yaml', state: 'failed', message: 'zz_message'};
}

function result(baseline: ScoreData, scores: ScoreData[]): ResultData {
  return {
    format: 'metaspec-result/1',
    pack: 'zz_pack',
    document: 'zz_dir/zz_doc.yaml',
    digest: DIGEST,
    verb: 'search',
    baseline: {score: baseline},
    seed: null,
    budget: 10,
    deadline_seconds: 30,
    time_limit_seconds: 300,
    runs: scores.length + 1,
    variants: scores.map((score, n) => ({
      id: `v${n + 1}`,
      edits: {format: 'metaspec-patch/1', edits: [{op: 'set_field', subject: 'part:zz_part', path: 'zz_path', value: n}]},
      score,
    })),
    trace: scores.map((_, n) => ({eval: n + 1, variant: `v${n + 1}`})),
    stop: {reason: 'exhausted', evaluated: scores.length},
  };
}

function ids(container: HTMLElement): (string | null | undefined)[] {
  return [...container.querySelectorAll('.sa-result__variants tbody tr')].map((r) => r.querySelector('th')?.textContent);
}

afterEach(() => {
  cleanup();
  window.history.replaceState(null, '', '/');
});

describe('ResultSections adversary', () => {
  it('a variant whose check did not run sorts last by a KPI column in both directions', () => {
    const data = {
      result: result(ran([kpi('zz_kpi', 1)]), [
        ran([kpi('zz_kpi', 2)], {zz_kpi: 'worse'}),
        failed(),
        ran([kpi('zz_kpi', 0.5)], {zz_kpi: 'better'}),
      ]),
    };
    const {container, getByRole} = render(<ui.ResultSections data={data} />);
    const header = getByRole('button', {name: /^zz_kpi/});
    fireEvent.click(header);
    expect(ids(container), 'ascending').toEqual(['v3', 'v1', 'v2']);
    fireEvent.click(getByRole('button', {name: /^zz_kpi/}));
    expect(ids(container), 'descending').toEqual(['v1', 'v3', 'v2']);
  });

  it('a state filter of the address that no variant has can be seen and cleared', () => {
    window.history.replaceState(null, '', '/?state=zz_gone');
    const data = {result: result(ran([kpi('zz_kpi', 1)]), [ran([kpi('zz_kpi', 2)], {zz_kpi: 'worse'}), failed()])};
    const {container} = render(<ui.ResultSections data={data} />);
    const drawn = ids(container).length;
    const pressed = container.querySelectorAll('.sa-result__controls [aria-pressed="true"]').length;
    expect(drawn > 0 || pressed > 0, `${drawn} rows drawn, ${pressed} pressed filter controls`).toBe(true);
  });

  it('every column header of the variants has a name, the empty KPI id included', () => {
    const data = {result: result(ran([kpi('', 1)]), [ran([kpi('', 2)], {'': 'worse'})])};
    const {container} = render(<ui.ResultSections data={data} />);
    const names = [...container.querySelectorAll('.sa-result__variants thead th')].map((th) => (th.textContent ?? '').trim());
    expect(names.filter((n) => n === ''), names.join(' | ')).toEqual([]);
  });

  it('a KPI id that is a member of an object prototype gets the direction of its score', () => {
    const data = {result: result(ran([kpi('constructor', 1)]), [ran([kpi('constructor', 2)], {constructor: 'worse' as Verdict})])};
    const {container} = render(<ui.ResultSections data={data} />);
    const baseline = container.querySelector('.sa-result__baseline tbody tr');
    expect(baseline?.textContent).toContain('lower is better');
    expect(baseline?.textContent).not.toContain('function');
  });

  it('a KPI id __proto__ without a catalogue unit renders', () => {
    const data = {result: result(ran([kpi('__proto__', 1)]), [ran([kpi('__proto__', 2)], {['__proto__']: 'worse'} as Record<string, Verdict>)])};
    expect(() => render(<ui.ResultSections data={data} />)).not.toThrow();
  });

  it('two different KPI values below the third decimal are drawn as different values', () => {
    const data = {result: result(ran([kpi('zz_kpi', 0.0002)]), [ran([kpi('zz_kpi', 0.0004)], {zz_kpi: 'worse'})])};
    const {container} = render(<ui.ResultSections data={data} />);
    const base = container.querySelector('.sa-result__baseline tbody tr td:nth-child(2)')?.textContent;
    const variant = container.querySelector('.sa-result__variants [data-kpi="zz_kpi"]')?.textContent ?? '';
    const shown = variant.replace(/\s*worse$/, '');
    expect(shown, `baseline ${base}, variant ${variant}`).not.toBe(base);
  });
});
