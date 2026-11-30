/**
 * pairSelection (story:graph-paired-layers, D480 to D489): what one view selected, as the refs to
 * hand to the other view's `selected`. Ids pair through the host's map, many to many; an id the map
 * does not name pairs with itself; a link pairs only by its own id; a group's members are paired.
 */
import {act, cleanup, fireEvent, render} from '@testing-library/react';
import {readdirSync, readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {useState} from 'react';
import {afterEach, beforeAll, describe, expect, it, vi} from 'vitest';
import * as element from '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {Pairs, Scene, SceneBox, Selection, SelectionRef} from '../src/index.js';

const src = resolve(__dirname, '../src');
const root = resolve(__dirname, '../../..');

const part = (id: string) => ({kind: 'part' as const, id});
const link = (id: string) => ({kind: 'link' as const, id});

describe('pairSelection', () => {
  it('row 1: an id with no pair pairs with the same id', () => {
    expect(ui.pairSelection([], 'a', part('zz_p'))).toEqual([part('zz_p')]);
    expect(ui.pairSelection([], 'b', part('zz_p'))).toEqual([part('zz_p')]);
  });

  it('row 2: a pair maps across in both directions, without the identity beside it', () => {
    const pairs: Pairs = [['zz_d1', 'zz_u1']];
    expect(ui.pairSelection(pairs, 'a', part('zz_d1'))).toEqual([part('zz_u1')]);
    expect(ui.pairSelection(pairs, 'b', part('zz_u1'))).toEqual([part('zz_d1')]);
  });

  it('row 3: many to one, from either side', () => {
    const pairs: Pairs = [
      ['zz_d1', 'zz_u1'],
      ['zz_d2', 'zz_u1'],
    ];
    expect(ui.pairSelection(pairs, 'b', part('zz_u1'))).toEqual([part('zz_d1'), part('zz_d2')]);
    expect(ui.pairSelection(pairs, 'a', part('zz_d2'))).toEqual([part('zz_u1')]);
  });

  it("row 4: a group's members are paired with its own id; a rolled-up link keeps its link ids", () => {
    const pairs: Pairs = [
      ['zz_d1', 'zz_u1'],
      ['zz_d2', 'zz_u2'],
      ['zz_a', 'zz_x'],
      ['zz_b', 'zz_y'],
    ];
    expect(ui.pairSelection(pairs, 'a', {kind: 'part', id: 'group:zz_g', members: ['zz_d1', 'zz_d2']})).toEqual([
      part('group:zz_g'),
      part('zz_u1'),
      part('zz_u2'),
    ]);
    const got = ui.pairSelection(pairs, 'a', {kind: 'link', id: 'zz_roll', links: ['zz_a->zz_b:zz_op']});
    expect(got).toEqual([link('zz_roll'), link('zz_a->zz_b:zz_op')]);
    expect(got).not.toContainEqual(link('zz_x->zz_y:zz_op'));
    expect(got.every((r) => r.kind === 'link')).toBe(true);
  });

  it('row 4: a link pairs by its identical id only, never through the part map', () => {
    const pairs: Pairs = [['zz_a->zz_b:zz_op', 'zz_other']];
    expect(ui.pairSelection(pairs, 'a', link('zz_a->zz_b:zz_op'))).toEqual([link('zz_a->zz_b:zz_op')]);
  });

  it('row 5: no duplicate refs, and the order of the pairs is kept', () => {
    const pairs: Pairs = [
      ['zz_d3', 'zz_u1'],
      ['zz_d1', 'zz_u1'],
      ['zz_d2', 'zz_u1'],
      ['zz_d1', 'zz_u1'],
    ];
    expect(ui.pairSelection(pairs, 'b', part('zz_u1'))).toEqual([part('zz_d3'), part('zz_d1'), part('zz_d2')]);
    const many = ui.pairSelection(pairs, 'a', [part('zz_d1'), part('zz_d2'), {kind: 'part', id: 'group:zz_g', members: ['zz_d3', 'zz_d1']}]);
    expect(many).toEqual([part('zz_u1'), part('group:zz_g')]);
    const same = ui.pairSelection([], 'a', [part('zz_k'), link('zz_k')]);
    expect(same).toEqual([part('zz_k'), link('zz_k')]);
  });

  it('row 5: a list of selections pairs each, in its order', () => {
    const pairs: Pairs = [
      ['zz_d1', 'zz_u1'],
      ['zz_d2', 'zz_u2'],
    ];
    expect(ui.pairSelection(pairs, 'a', [part('zz_d2'), part('zz_d1'), part('zz_n')])).toEqual([part('zz_u2'), part('zz_u1'), part('zz_n')]);
    expect(ui.pairSelection(pairs, 'a', [])).toEqual([]);
  });

  it('row 6: pure: frozen inputs pass and are unchanged', () => {
    const pairs = Object.freeze([Object.freeze(['zz_d1', 'zz_u1'] as const), Object.freeze(['zz_d2', 'zz_u1'] as const)]);
    const sel = Object.freeze({kind: 'part' as const, id: 'group:zz_g', members: Object.freeze(['zz_d1', 'zz_d2'])});
    const list = Object.freeze([sel, Object.freeze(link('zz_l'))]);
    const before = JSON.stringify([pairs, list]);
    const got = ui.pairSelection(pairs, 'a', list);
    expect(got).toEqual([part('group:zz_g'), part('zz_u1'), link('zz_l')]);
    expect(JSON.stringify([pairs, list])).toBe(before);
    expect(got[0]).not.toBe(sel);
    expect(Object.keys(got[0])).toEqual(['kind', 'id']);
  });

  it('row 6: pair.ts imports no react and reads no document', () => {
    const text = readFileSync(join(src, 'pair.ts'), 'utf8');
    // Its one import is the selection types, erased from the built file.
    expect(text.match(/^\s*import\s.*$/gm)).toEqual(["import type {Selection, SelectionRef} from './types.js';"]);
    expect(text).not.toMatch(/\brequire\(/);
    expect(text).not.toMatch(/react/i);
    expect(text).not.toMatch(/\bdocument\b/);
    expect(text).not.toMatch(/\bwindow\b/);
    expect(readFileSync(join(src, 'types.ts'), 'utf8')).not.toMatch(/^\s*import\s/m);
  });

  it('row 9: an id with no box in the other scene comes back as a ref, without an error', () => {
    const pairs: Pairs = [['zz_d1', 'zz_gone']];
    expect(() => ui.pairSelection(pairs, 'a', part('zz_d1'))).not.toThrow();
    expect(ui.pairSelection(pairs, 'a', part('zz_d1'))).toEqual([part('zz_gone')]);
  });

  it('row 11: no component imports pair.ts; index.ts and element.tsx re-export it (D486) and call it nowhere', () => {
    const importers = readdirSync(src)
      .filter((n) => /\.(ts|tsx)$/.test(n) && n !== 'pair.ts')
      .filter((n) => /from '\.\/pair\.js'/.test(readFileSync(join(src, n), 'utf8')))
      .sort();
    expect(importers).toEqual(['element.tsx', 'index.ts']);
    for (const n of importers) {
      const text = readFileSync(join(src, n), 'utf8');
      expect(text.match(/^.*from '\.\/pair\.js'.*$/gm), n).toEqual(["export {pairSelection, type Pairs, type Side} from './pair.js';"]);
      expect(text, n).not.toMatch(/pairSelection\(/);
    }
  });

  it('D486: the element entry exports the same function as the main entry', () => {
    expect(element.pairSelection).toBe(ui.pairSelection);
  });

  it('D487: a side other than a or b throws a TypeError that names it, before reading the selection', () => {
    const pairs: Pairs = [['zz_d1', 'zz_u1']];
    for (const side of ['left', 'A', '', 'zz_c']) {
      expect(() => ui.pairSelection(pairs, side as ui.Side, part('zz_d1')), side).toThrow(TypeError);
      expect(() => ui.pairSelection(pairs, side as ui.Side, null), side).toThrow(`side is '${side}'`);
    }
    expect(() => ui.pairSelection(pairs, undefined as unknown as ui.Side, part('zz_d1'))).toThrow("side is 'undefined'");
  });

  it('D488: null, as the element holds after a deselect, pairs with no refs from either side', () => {
    expect(ui.pairSelection([['zz_d1', 'zz_u1']], 'a', null)).toEqual([]);
    expect(ui.pairSelection([['zz_d1', 'zz_u1']], 'b', null)).toEqual([]);
    const host = document.createElement('metaspec-graph') as MetaspecGraph;
    host.selected = null;
    expect(host.selected).toBeNull();
    expect(element.pairSelection([], 'a', host.selected as null)).toEqual([]);
  });

  it('D489: the README names pairSelection with the two listeners, imported from the element entry', () => {
    const readme = readFileSync(resolve(__dirname, '../README.md'), 'utf8');
    const section = readme.slice(readme.indexOf('## The components'));
    const body = section.slice(0, section.indexOf('\n## ', 1));
    expect(body).toMatch(/`pairSelection\(pairs, side, selection\)`/);
    expect(body).toMatch(/import \{pairSelection\} from '@beyond10x\/metaspec-ui\/element';/);
    expect(body.match(/addEventListener\('metaspec-select'/g)).toHaveLength(2);
    expect(body).toMatch(/pairSelection\(pairs, 'a', e\.detail\)/);
    expect(body).toMatch(/pairSelection\(pairs, 'b', e\.detail\)/);
  });

  it('row 13: the design lists pairSelection with the host recipe, and the changelog has one entry', () => {
    const design = readFileSync(join(root, 'design/metaspec.md'), 'utf8');
    const section = design.slice(design.indexOf('## Decided: paired views'));
    expect(section.startsWith('## Decided: paired views')).toBe(true);
    const body = section.slice(0, section.indexOf('\n## ', 1));
    expect(body).toMatch(/pairSelection/);
    expect(body).toMatch(/addEventListener\('metaspec-select'/);
    expect(body).toMatch(/does not read/);
    expect(body.match(/import \{pairSelection\} from '[^']+'/g)).toEqual(["import {pairSelection} from '@beyond10x/metaspec-ui/element'"]);
    for (const d of ['D486', 'D487', 'D488', 'D489']) expect(body).toMatch(new RegExp(`\\*\\*${d}\\.\\*\\*`));    expect(design).toMatch(/`PageLinks`, `pairSelection`/);
    const changelog = readFileSync(join(root, 'CHANGELOG.md'), 'utf8');
    const unreleased = changelog.slice(changelog.indexOf('## Unreleased'), changelog.indexOf('\n## ', changelog.indexOf('## Unreleased') + 1));
    expect(unreleased.match(/story:graph-paired-layers/g)).toHaveLength(1);
  });
});

function box(id: string, x: number): SceneBox {
  return {
    id, label: id, lines: [], colour: 'slate', group: 'zz_g', container: false, on_border: false, ghost: false,
    findings: [], title: id, x, y: 20, w: 80, h: 40,
  };
}

/** A stub scene of three boxes in a row and no edge. */
function stub(view: string, ids: [string, string, string]): Scene {
  return {
    format: 'metaspec-scene/1', document: `zz/${view}.yaml`, view: {id: view, title: view, layout: 'rows', implicit: false},
    width: 400, height: 80, rows: [], boxes: ids.map((id, i) => box(id, 20 + 120 * i)), edges: [], marks: [], legend: [],
  };
}

const left = () => stub('zz_design', ['zz_d1', 'zz_d2', 'zz_d3']);
const right = () => stub('zz_deploy', ['zz_u1', 'zz_u2', 'zz_u3']);
/** zz_d1 and zz_d2 are packed in zz_u1; zz_d3 pairs with an id the right scene does not draw. */
const PAIRS: Pairs = [
  ['zz_d1', 'zz_u1'],
  ['zz_d2', 'zz_u1'],
  ['zz_d3', 'zz_gone'],
];

function boxIn(root: ParentNode, id: string): Element {
  const got = [...root.querySelectorAll('g.sa-scene__box')].filter((g) => g.getAttribute('data-id') === id);
  expect(got, `one box ${id}`).toHaveLength(1);
  return got[0];
}

/** The ids of the boxes under `root` that are marked selected, by `aria-pressed` and by class, each checked against the other. */
function selectedIn(root: ParentNode): string[] {
  return [...root.querySelectorAll('g.sa-scene__box')]
    .filter((g) => {
      const pressed = g.getAttribute('aria-pressed') === 'true';
      expect(g.classList.contains('sa-scene__box--selected'), `${g.getAttribute('data-id')}: class and aria-pressed agree`).toBe(pressed);
      return pressed;
    })
    .map((g) => g.getAttribute('data-id')!);
}

/** A React host: two views in select mode, one state, a selection in one sets both `selected`. */
function Host({onA, onB}: {onA: (s: Selection) => void; onB: (s: Selection) => void}) {
  const [a, setA] = useState<readonly SelectionRef[]>([]);
  const [b, setB] = useState<readonly SelectionRef[]>([]);
  return (
    <>
      <div data-side="a">
        <ui.GraphView data={left()} interaction="select" selected={a} onSelect={(s) => {
          onA(s);
          setA([s]);
          setB(ui.pairSelection(PAIRS, 'a', s));
        }} />
      </div>
      <div data-side="b">
        <ui.GraphView data={right()} interaction="select" selected={b} onSelect={(s) => {
          onB(s);
          setB([s]);
          setA(ui.pairSelection(PAIRS, 'b', s));
        }} />
      </div>
    </>
  );
}

function host() {
  const onA = vi.fn<(s: Selection) => void>();
  const onB = vi.fn<(s: Selection) => void>();
  const view = render(<Host onA={onA} onB={onB} />);
  const a = view.container.querySelector('[data-side="a"]')!;
  const b = view.container.querySelector('[data-side="b"]')!;
  return {a, b, onA, onB};
}

describe('paired views in a host (story:graph-paired-layers)', () => {
  beforeAll(() => {
    (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
  });

  afterEach(async () => {
    cleanup();
    await act(async () => {
      document.body.replaceChildren();
    });
    vi.restoreAllMocks();
  });

  it('row 7: a click in one GraphView marks its pairs in the other, and nothing else', () => {
    const {a, b} = host();
    expect([selectedIn(a), selectedIn(b)]).toEqual([[], []]);
    fireEvent.click(boxIn(a, 'zz_d1'));
    expect(boxIn(b, 'zz_u1').getAttribute('aria-pressed')).toBe('true');
    expect(boxIn(b, 'zz_u1').classList.contains('sa-scene__box--selected')).toBe(true);
    expect(selectedIn(a)).toEqual(['zz_d1']);
    expect(selectedIn(b)).toEqual(['zz_u1']);
    fireEvent.click(boxIn(b, 'zz_u1'));
    expect(selectedIn(a)).toEqual(['zz_d1', 'zz_d2']);
    expect(selectedIn(b)).toEqual(['zz_u1']);
  });

  it('row 8: setting selected on the other view calls neither onSelect', () => {
    const {a, b, onA, onB} = host();
    fireEvent.click(boxIn(a, 'zz_d2'));
    expect([onA.mock.calls.length, onB.mock.calls.length]).toEqual([1, 0]);
    expect(onA.mock.calls).toEqual([[{kind: 'part', id: 'zz_d2'}]]);
    expect(selectedIn(b)).toEqual(['zz_u1']);
    fireEvent.click(boxIn(b, 'zz_u1'));
    expect([onA.mock.calls.length, onB.mock.calls.length]).toEqual([1, 1]);
    expect(selectedIn(a)).toEqual(['zz_d1', 'zz_d2']);
  });

  it('row 9: a paired id with no box in the other scene marks nothing there and raises no error', () => {
    const errors = vi.spyOn(console, 'error');
    const {a, b, onA, onB} = host();
    fireEvent.click(boxIn(b, 'zz_u2'));
    expect(selectedIn(a)).toEqual([]);
    fireEvent.click(boxIn(a, 'zz_d3'));
    expect(selectedIn(a)).toEqual(['zz_d3']);
    expect(selectedIn(b)).toEqual([]);
    expect([onA.mock.calls.length, onB.mock.calls.length]).toEqual([1, 1]);
    expect(errors).not.toHaveBeenCalled();
  });

  it('row 10: two <metaspec-graph> elements paired by the host listeners of the design recipe', async () => {
    const mount = async (scene: Scene) => {
      const el = document.createElement('metaspec-graph') as MetaspecGraph;
      await act(async () => {
        el.scene = scene;
        document.body.append(el);
      });
      return el;
    };
    const l = await mount(left());
    const r = await mount(right());
    const shadow = (el: MetaspecGraph) => el.shadowRoot!;
    const events: string[] = [];
    l.addEventListener('metaspec-select', (e) => events.push(`a ${e.detail.id}`));
    r.addEventListener('metaspec-select', (e) => events.push(`b ${e.detail.id}`));
    const onLeft = (e: HTMLElementEventMap['metaspec-select']) => {
      l.selected = e.detail;
      r.selected = element.pairSelection(PAIRS, 'a', e.detail);
    };
    const onRight = (e: HTMLElementEventMap['metaspec-select']) => {
      r.selected = e.detail;
      l.selected = element.pairSelection(PAIRS, 'b', e.detail);
    };
    l.addEventListener('metaspec-select', onLeft);
    r.addEventListener('metaspec-select', onRight);

    await act(async () => {
      fireEvent.click(boxIn(shadow(l), 'zz_d1'));
    });
    expect(events).toEqual(['a zz_d1']);
    expect(boxIn(shadow(r), 'zz_u1').getAttribute('aria-pressed')).toBe('true');
    expect(selectedIn(shadow(r))).toEqual(['zz_u1']);
    expect(selectedIn(shadow(l))).toEqual(['zz_d1']);

    await act(async () => {
      fireEvent.click(boxIn(shadow(r), 'zz_u1'));
    });
    expect(events).toEqual(['a zz_d1', 'b zz_u1']);
    expect(selectedIn(shadow(l))).toEqual(['zz_d1', 'zz_d2']);
    expect(selectedIn(shadow(r))).toEqual(['zz_u1']);

    // Without the listeners the two elements are independent: a click still dispatches, and neither view changes.
    l.removeEventListener('metaspec-select', onLeft);
    r.removeEventListener('metaspec-select', onRight);
    await act(async () => {
      fireEvent.click(boxIn(shadow(l), 'zz_d3'));
      fireEvent.click(boxIn(shadow(r), 'zz_u3'));
    });
    expect(events).toEqual(['a zz_d1', 'b zz_u1', 'a zz_d3', 'b zz_u3']);
    expect(selectedIn(shadow(l))).toEqual(['zz_d1', 'zz_d2']);
    expect(selectedIn(shadow(r))).toEqual(['zz_u1']);
  });
});
