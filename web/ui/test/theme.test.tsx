/**
 * story:graph-theme-tokens: the host sets light or dark on `<metaspec-graph>` from the shared design
 * tokens (D500 to D509). The attribute `theme` picks the set; the page and live variables set on the
 * element override it; `palette.rs` is the one source of the colours. The rows that need a browser's
 * cascade (colours, layout, axe) are in web/site/e2e/element-theme.spec.ts. On stub scenes of
 * invented `zz_` words; no network.
 */
import {act} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import type {Scene, SceneBox} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  await act(async () => {
    document.body.replaceChildren();
  });
});

const read = (file: string) => readFileSync(resolve(process.cwd(), file), 'utf8');

function box(id: string, x: number): SceneBox {
  return {id, label: id, lines: [], colour: 'blue', group: 'zz_group', container: false, on_border: false, ghost: false, findings: [], title: id, x, y: 40, w: 120, h: 48};
}

/** A stub scene whose `boxes` counts its reads: a render reads it. */
function counted(): {scene: Scene; reads: () => number} {
  let n = 0;
  const boxes = [box('zz_alpha', 10), box('zz_bravo', 180)];
  const scene = {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id: 'zz_v', title: 'zz V', layout: 'layers', implicit: false},
    width: 320,
    height: 120,
    rows: [],
    get boxes() {
      n += 1;
      return boxes;
    },
    edges: [],
    marks: [],
    legend: [],
  } as unknown as Scene;
  return {scene, reads: () => n};
}

async function mount(scene?: Scene, attrs: Record<string, string> = {}): Promise<MetaspecGraph> {
  const el = document.createElement('metaspec-graph') as MetaspecGraph;
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  await act(async () => {
    if (scene) el.scene = scene;
    document.body.append(el);
  });
  return el;
}

/**
 * The `--sa-*` names declared (`--sa-x:`) and read (`var(--sa-x`) in a style sheet, and the
 * defaults: those declared with a value that reads no variable (D555).
 */
function names(css: string): {set: Set<string>; read: Set<string>; defaults: Set<string>} {
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, '');
  return {
    set: new Set([...plain.matchAll(/(--sa-[a-z0-9-]+)\s*:/g)].map((m) => m[1])),
    read: new Set([...plain.matchAll(/var\(\s*(--sa-[a-z0-9-]+)/g)].map((m) => m[1])),
    defaults: new Set([...plain.matchAll(/(--sa-[a-z0-9-]+)\s*:([^;{}]*)/g)].filter((m) => !m[2].includes('var(')).map((m) => m[1])),
  };
}

/** The custom properties declared by the rules whose whole selector is `:host`, and those of the colour classes. */
function declared(css: string): {host: Set<string>; colourClass: Set<string>} {
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const host = new Set<string>();
  const colourClass = new Set<string>();
  // The lookbehind leaves the closing brace to the next rule, so a rule right after another is read too.
  for (const m of plain.matchAll(/(?<=^|\})\s*([^{}]+)\{([^{}]*)\}/g)) {
    const selector = m[1].trim();
    const into = selector === ':host' ? host : /^(:host\(\[theme='dark'\]\) )?\.sa-c-[a-z]+$/.test(selector) ? colourClass : null;
    if (!into) continue;
    for (const d of m[2].matchAll(/(--[a-z0-9-]+)\s*:/g)) into.add(d[1]);
  }
  return {host, colourClass};
}

const sorted = (s: Iterable<string>) => [...s].sort();

describe('the host sets light or dark (story:graph-theme-tokens)', () => {
  it('theme:attr: theme="dark" and el.theme = "dark" are the same state, unknown or missing is light, and the property reflects the attribute', async () => {
    const byAttr = await mount(undefined, {theme: 'dark'});
    const byProp = await mount();
    expect(byProp.theme, 'missing').toBe('light');
    expect(byProp.hasAttribute('theme')).toBe(false);
    byProp.theme = 'dark';
    for (const el of [byAttr, byProp]) {
      expect(el.theme).toBe('dark');
      expect(el.getAttribute('theme')).toBe('dark');
      expect(el.matches("[theme='dark']")).toBe(true);
    }
    byProp.theme = 'light';
    expect(byProp.getAttribute('theme')).toBe('light');
    expect(byProp.theme).toBe('light');
    byAttr.setAttribute('theme', 'zz_unknown');
    expect(byAttr.theme, 'unknown').toBe('light');
    byAttr.setAttribute('theme', 'DARK');
    expect(byAttr.theme, 'the value is matched as written').toBe('light');
    byAttr.theme = null;
    expect(byAttr.hasAttribute('theme')).toBe(false);
    expect(byAttr.theme).toBe('light');
  });

  it('theme:upgrade: a theme a page set before the element was defined is taken when it is attached', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    // What a page that sets the property before the definition leaves: an own property over the setter.
    Object.defineProperty(el, 'theme', {value: 'dark', writable: true, configurable: true, enumerable: true});
    await act(async () => {
      document.body.append(el);
    });
    expect(Object.prototype.hasOwnProperty.call(el, 'theme')).toBe(false);
    expect(el.getAttribute('theme')).toBe('dark');
    expect(el.theme).toBe('dark');
  });

  it('theme:no-rerender: a theme and then a variable set on the element draw nothing again', async () => {
    const {scene, reads} = counted();
    const el = await mount(scene);
    const root = el.shadowRoot!;
    const body = root.querySelector('g[data-id="zz_alpha"] > rect.sa-scene__body') as Element & {zz_mark?: string};
    expect(body).not.toBeNull();
    body.zz_mark = 'zz_kept';
    const before = reads();
    expect(before, 'a render reads boxes').toBeGreaterThan(0);
    const records: MutationRecord[] = [];
    const observer = new MutationObserver((r) => records.push(...r));
    observer.observe(root, {subtree: true, childList: true, attributes: true, characterData: true});
    await act(async () => {
      el.setAttribute('theme', 'dark');
    });
    await act(async () => {
      el.theme = 'light';
      el.style.setProperty('--sa-bg', 'rgb(1, 2, 3)');
    });
    records.push(...observer.takeRecords());
    observer.disconnect();
    expect(reads(), 'boxes read again').toBe(before);
    expect(records.map((r) => `${r.type} ${(r.target as Element).nodeName}`)).toEqual([]);
    const same = root.querySelector('g[data-id="zz_alpha"] > rect.sa-scene__body') as Element & {zz_mark?: string};
    expect(same).toBe(body);
    expect(same.zz_mark).toBe('zz_kept');
  });

  it("theme:shadow-css: the shadow sheet has :host([theme='dark']) with its colour classes, and no html[data-theme and no :root", async () => {
    const el = await mount();
    const css = [...el.shadowRoot!.querySelectorAll('style')].map((s) => s.textContent ?? '').join('\n');
    expect(css).toContain(":host([theme='dark']){");
    expect(css).toContain(":host([theme='dark']) .sa-c-blue{");
    expect(css).not.toContain('html[data-theme');
    expect(css).not.toMatch(/:root/);
    // The dark set of the page colours, the backdrop under a set theme, and the dark scrollbars.
    expect(css).toMatch(/:host\(\[theme='dark'\]\)\{--sa-bg:#0f1115;/);
    expect(css).toMatch(/:host\(\[theme\]\)[^{]*\{background:var\(--sa-bg\)\}/);
    expect(css).toMatch(/:host\(\[theme='dark'\]\)\{color-scheme:dark\}/);
    // D556: a set theme takes light first, so a light element does not inherit a dark page's scheme.
    const light = css.indexOf(':host([theme]){color-scheme:light}');
    expect(light, 'light scheme on a set theme').toBeGreaterThanOrEqual(0);
    expect(light, 'ahead of the dark rule').toBeLessThan(css.indexOf(":host([theme='dark']){color-scheme:dark}"));
  });

  it('theme:host-declares-what-it-reads: every variable the shadow sheet reads is declared on :host or by a colour class, but the two font variables of the page (D507, D509, D555)', async () => {
    const el = await mount();
    const css = [...el.shadowRoot!.querySelectorAll('style')].map((s) => s.textContent ?? '').join('\n');
    const plain = css.replace(/\/\*[\s\S]*?\*\//g, '');
    const read = new Set([...plain.matchAll(/var\(\s*(--[a-z0-9-]+)/g)].map((m) => m[1]));
    const {host, colourClass} = declared(css);
    expect(host.size, 'the :host rules declare variables').toBeGreaterThan(10);
    const fromOutside = sorted([...read].filter((n) => !host.has(n) && !colourClass.has(n)));
    expect(fromOutside, 'read from an ancestor').toEqual(['--b10x-font-mono', '--b10x-font-sans']);
    expect(sorted([...colourClass].filter((n) => !host.has(n))), 'the colour classes declare').toEqual(['--sa-fill', '--sa-stroke']);
    // The check sees what it is for.
    expect(sorted(declared(':host{--zz-a:1}\n:host([theme]){--zz-b:1}\n.sa-c-zz{--zz-c:1}\n.zz{--zz-d:1}').host)).toEqual(['--zz-a']);
    expect(sorted(declared(':host{--zz-a:1}\n:host {\n  --zz-e:1\n}').host), 'a :host rule right after another').toEqual(['--zz-a', '--zz-e']);
  });

  it('theme:contract-list: the variables web/ui/README.md lists are the --sa-* variables styles.css reads from outside and palette.css sets, none missing, none extra', () => {
    const readme = read('README.md');
    const listed = new Set([...readme.matchAll(/^\| `(--sa-[a-z0-9-]+)` \|/gm)].map((m) => m[1]));
    const styles = names(read('src/styles.css'));
    const palette = names(read('src/palette.css'));
    // What styles.css reads and does not derive itself is a host's input; so is a default it declares (D555).
    // The viewport writes the frame's open height itself (D529); no host sets it.
    const written = new Set(['--sa-graph-open-height']);
    const inputs = new Set([...styles.read].filter((n) => !written.has(n) && (!styles.set.has(n) || styles.defaults.has(n))));
    expect(sorted(listed)).toEqual(sorted(new Set([...inputs, ...palette.set])));
    expect(sorted([...palette.set].filter((n) => !inputs.has(n))), 'palette.css sets a variable no style reads').toEqual([]);
    const own = ['--sa-follow-dim', '--sa-graph-height', '--sa-inactive-opacity'];
    expect(sorted([...inputs].filter((n) => !palette.set.has(n))), 'read with no value in the palette').toEqual(own);
    expect(sorted(styles.defaults), 'the defaults of styles.css').toEqual(sorted([...own, ...written]));
    for (const tone of ['ok', 'info', 'warn', 'bad', 'idle']) expect(palette.set.has(`--sa-live-${tone}`), tone).toBe(true);
  });

  it('theme:no-literal: styles.css has no hex, rgb( or hsl( colour outside the fallbacks of its derived tokens', () => {
    const lines = read('src/styles.css')
      .replace(/\/\*[\s\S]*?\*\//g, (c) => c.replace(/[^\n]/g, ' '))
      .split('\n');
    const allowed = /^\s*--sa-(card|edge|rule):/;
    const literal = /#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(/;
    const found = lines.map((l, i) => ({l, n: i + 1})).filter(({l}) => literal.test(l) && !allowed.test(l));
    expect(found.map(({l, n}) => `${n}: ${l.trim()}`)).toEqual([]);
    expect(lines.filter((l) => allowed.test(l)).length, 'the allowlist names lines that exist').toBe(3);
  });
});
