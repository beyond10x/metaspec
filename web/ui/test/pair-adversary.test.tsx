/**
 * story:graph-paired-layers, attacked: `pairSelection` on the edges of its map (an id named only on
 * the other side, empty ids, ids that are names of `Object.prototype`), a side that is neither `a`
 * nor `b`, no selection, the element's attribute path, and the design's host recipe for two
 * `<metaspec-graph>` elements read against what a page that loads only the element can import.
 */
import {act, cleanup, fireEvent} from '@testing-library/react';
import {existsSync, readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import * as ui from '../src/index.js';
import type {Pairs, Scene, SceneBox, Selection, Side} from '../src/index.js';

const pkg = resolve(__dirname, '..');
const src = join(pkg, 'src');
const root = resolve(pkg, '../..');

const part = (id: string) => ({kind: 'part' as const, id});

describe('pairSelection, attacked', () => {
  it('an id a pair names only on the other side still pairs with itself (D482: "no pair names on that side")', () => {
    const pairs: Pairs = [['zz_x', 'zz_y']];
    expect(ui.pairSelection(pairs, 'a', part('zz_y'))).toEqual([part('zz_y')]);
    expect(ui.pairSelection(pairs, 'b', part('zz_x'))).toEqual([part('zz_x')]);
    expect(ui.pairSelection(pairs, 'a', part('zz_x'))).toEqual([part('zz_y')]);
  });

  it('ids that are names of Object.prototype pair like any other id', () => {
    expect(ui.pairSelection([], 'a', [part('constructor'), part('toString'), part('__proto__')])).toEqual([
      part('constructor'),
      part('toString'),
      part('__proto__'),
    ]);
    expect(ui.pairSelection([['constructor', 'zz_u']], 'a', part('constructor'))).toEqual([part('zz_u')]);
  });

  it('the empty id is an id: it pairs, and is paired to', () => {
    expect(ui.pairSelection([['', 'zz_u']], 'a', part(''))).toEqual([part('zz_u')]);
    expect(ui.pairSelection([['zz_d', '']], 'a', part('zz_d'))).toEqual([part('')]);
  });

  it('a side that is neither a nor b is refused, not read as b', () => {
    // The design's recipe names the two elements `left` and `right`; a plain-JS host can pass those words.
    const pairs: Pairs = [['zz_d1', 'zz_u1']];
    expect(() => ui.pairSelection(pairs, 'left' as Side, part('zz_d1'))).toThrow();
  });

  it('no selection (null, as the element\'s `selected` holds after a deselect) pairs with no refs', () => {
    expect(ui.pairSelection([['zz_d1', 'zz_u1']], 'a', null as unknown as Selection)).toEqual([]);
  });
});

function box(id: string, x: number): SceneBox {
  return {
    id, label: id, lines: [], colour: 'slate', group: 'zz_g', container: false, on_border: false, ghost: false,
    findings: [], title: id, x, y: 20, w: 80, h: 40,
  };
}

function stub(view: string, ids: string[]): Scene {
  return {
    format: 'metaspec-scene/1', document: `zz/${view}.yaml`, view: {id: view, title: view, layout: 'rows', implicit: false},
    width: 400, height: 80, rows: [], boxes: ids.map((id, i) => box(id, 20 + 120 * i)), edges: [], marks: [], legend: [],
  };
}

function selectedIn(root: ParentNode): string[] {
  return [...root.querySelectorAll('g.sa-scene__box')].filter((g) => g.getAttribute('aria-pressed') === 'true').map((g) => g.getAttribute('data-id')!);
}

describe('paired <metaspec-graph> elements, attacked', () => {
  afterEach(async () => {
    cleanup();
    await act(async () => {
      document.body.replaceChildren();
    });
  });

  it('a host that sets the paired refs as the `selected` attribute (JSON text) marks the same boxes, and no event comes back', async () => {
    const mount = async (scene: Scene) => {
      const el = document.createElement('metaspec-graph') as MetaspecGraph;
      await act(async () => {
        el.scene = scene;
        document.body.append(el);
      });
      return el;
    };
    const l = await mount(stub('zz_design', ['zz_d1', 'zz_d2', 'zz_d3']));
    const r = await mount(stub('zz_deploy', ['zz_u1', 'zz_u2', 'zz_u3']));
    const pairs: Pairs = [['zz_d1', 'zz_u1'], ['zz_d2', 'zz_u1']];
    const events: string[] = [];
    l.addEventListener('metaspec-select', (e) => {
      events.push(`a ${e.detail.id}`);
      l.setAttribute('selected', JSON.stringify(e.detail));
      r.setAttribute('selected', JSON.stringify(ui.pairSelection(pairs, 'a', e.detail)));
    });
    r.addEventListener('metaspec-select', (e) => {
      events.push(`b ${e.detail.id}`);
      r.setAttribute('selected', JSON.stringify(e.detail));
      l.setAttribute('selected', JSON.stringify(ui.pairSelection(pairs, 'b', e.detail)));
    });
    const hit = (el: MetaspecGraph, id: string) => el.shadowRoot!.querySelector(`g.sa-scene__box[data-id="${id}"]`)!;
    await act(async () => {
      fireEvent.click(hit(r, 'zz_u1'));
    });
    expect(events).toEqual(['b zz_u1']);
    expect(selectedIn(l.shadowRoot!)).toEqual(['zz_d1', 'zz_d2']);
    expect(selectedIn(r.shadowRoot!)).toEqual(['zz_u1']);
  });
});

/** The relative and bare specifiers a source file imports at run time (type-only imports are erased). */
function runtimeImports(file: string): string[] {
  const text = readFileSync(file, 'utf8')
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '')
    .replace(/^\s*import\s+type\s[^;]*;/gm, '')
    .replace(/^\s*export\s+type\s[^;]*;/gm, '');
  const out: string[] = [];
  for (const m of text.matchAll(/(?:^|\s)(?:import|export)\s(?:[^'";]*?\sfrom\s)?'([^']+)'/gm)) out.push(m[1]);
  return out;
}

/** The bare packages reached from `entry` through its relative imports, as a page without a bundler must fetch them. */
function barePackages(entry: string): string[] {
  const bare = new Set<string>();
  const seen = new Set<string>();
  const walk = (file: string) => {
    if (seen.has(file)) return;
    seen.add(file);
    for (const spec of runtimeImports(file)) {
      if (!spec.startsWith('.')) {
        bare.add(spec);
        continue;
      }
      const base = resolve(file, '..', spec.replace(/\?raw$/, ''));
      if (base.endsWith('.css')) continue;
      const stem = base.replace(/\.js$/, '');
      const hit = [`${stem}.ts`, `${stem}.tsx`].find(existsSync);
      if (hit) walk(hit);
    }
  };
  walk(entry);
  return [...bare].sort();
}

describe('the host recipe for two <metaspec-graph> elements (design, "Decided: paired views")', () => {
  it('imports pairSelection from an entry that a page loading only dist/element.js can load (README: "the page needs nothing else")', () => {
    const design = readFileSync(join(root, 'design/metaspec.md'), 'utf8');
    const section = design.slice(design.indexOf('## Decided: paired views'));
    const recipe = section.slice(0, section.indexOf('\n## ', 1));
    const spec = recipe.match(/import \{pairSelection\} from '([^']+)'/)?.[1];
    expect(spec, 'the recipe imports pairSelection').toBeDefined();
    const name = JSON.parse(readFileSync(join(pkg, 'package.json'), 'utf8')).name as string;
    const exportsMap = JSON.parse(readFileSync(join(pkg, 'package.json'), 'utf8')).exports as Record<string, string | {default: string}>;
    const subpath = spec === name ? '.' : `.${spec!.slice(name.length)}`;
    const target = exportsMap[subpath];
    expect(target, `package.json exports ${subpath}`).toBeDefined();
    const built = typeof target === 'string' ? target : target.default;
    if (built === './dist/element.js') {
      // The bundle holds React: the element entry must export the function itself.
      expect(readFileSync(join(src, 'element.tsx'), 'utf8')).toMatch(/export\s[^;]*\bpairSelection\b/);
      return;
    }
    const stem = join(src, built.replace(/^\.\/dist\//, '').replace(/\.js$/, ''));
    const entry = [`${stem}.ts`, `${stem}.tsx`].find(existsSync)!;
    // React ships CommonJS only; a page with no bundler and no React of its own cannot import a module that reaches it.
    expect(barePackages(entry), `bare packages reached from ${subpath} (${built})`).toEqual([]);
  });
});
