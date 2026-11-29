/**
 * The port of metaspec's `text::fit` (D326) against the shared cases of fixtures/text/fit.json,
 * which crates/metaspec-layout/tests/cases/text_fit.rs reads too: a label is cut alike on the
 * static page and on the docs site.
 */
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {describe, expect, it} from 'vitest';
import {fit, width} from '../src/text.js';

type Case = {label: string; room: number; size: number; bold: boolean; drawn: string};

const file = JSON.parse(readFileSync(resolve(process.cwd(), '../../fixtures/text/fit.json'), 'utf8')) as {cases: Case[]};

describe('fit, as metaspec cuts a label (D326)', () => {
  it('draws every shared case as the vector file says', () => {
    expect(file.cases.length).toBeGreaterThanOrEqual(10);
    for (const c of file.cases) {
      expect(fit(c.label, c.room, c.size, c.bold), `${JSON.stringify(c.label)} in ${c.room} px at ${c.size} px`).toBe(c.drawn);
    }
  });

  it('measures a cut label within its room', () => {
    for (const c of file.cases.filter((k) => k.drawn !== k.label)) {
      expect(width(c.drawn, c.size, c.bold)).toBeLessThanOrEqual(Math.max(c.room, width('…', c.size, c.bold)) + 0.01);
    }
  });
});
