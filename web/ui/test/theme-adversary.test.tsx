/**
 * Adversary cases for story:graph-theme-tokens (D500 to D509): the element's own sheet against the
 * contract web/ui/README.md and design/metaspec.md write about it. Committed CSS and the element's
 * constants only; no network.
 */
import {act} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import {HOST_RESET, THEME_HOST} from '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  await act(async () => {
    document.body.replaceChildren();
  });
});

const read = (file: string) => readFileSync(resolve(process.cwd(), file), 'utf8');
const plain = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, '');

async function sheet(): Promise<string> {
  const el = document.createElement('metaspec-graph') as MetaspecGraph;
  await act(async () => {
    document.body.append(el);
  });
  return [...el.shadowRoot!.querySelectorAll('style')].map((s) => s.textContent ?? '').join('\n');
}

/** The custom properties declared by rules whose whole selector is `:host`. */
function onHost(css: string): Set<string> {
  const out = new Set<string>();
  for (const m of plain(css).matchAll(/(?<=^|\})\s*([^{}]+)\{([^{}]*)\}/g)) {
    if (m[1].trim() !== ':host') continue;
    for (const d of m[2].matchAll(/(--[a-z0-9-]+)\s*:/g)) out.add(d[1]);
  }
  return out;
}

// CSS named colours (CSS Color 4) and the system colours; `transparent` and `currentColor` are no colour of their own.
const NAMED =
  'aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen accentcolor accentcolortext activetext buttonborder buttonface buttontext canvas canvastext field fieldtext graytext highlight highlighttext linktext mark marktext selecteditem selecteditemtext visitedtext';
const NAMED_SET = new Set(NAMED.split(' '));

/** Each declaration value of a sheet that names a colour other than by a variable: a named colour, a system colour, or a colour function but color-mix. */
function colourWords(css: string): string[] {
  const found: string[] = [];
  const declarations = [...plain(css).matchAll(/\{([^{}]*)\}/g)].flatMap((b) => b[1].split(';'));
  for (const d of declarations) {
    const m = /^\s*(-?-?[a-z][a-z0-9-]*)\s*:\s*([\s\S]+)$/i.exec(d);
    if (!m) continue;
    const [prop, value] = [m[1].toLowerCase(), m[2]];
    if (prop.startsWith('--sa-card') || prop.startsWith('--sa-edge') || prop.startsWith('--sa-rule')) continue;
    if (/^font|^--sa-(sans|mono)$/.test(prop)) continue;
    const bare = value.replace(/'[^']*'|"[^"]*"/g, ' ');
    for (const w of bare.toLowerCase().match(/[a-z]+(?:-[a-z]+)*\(?/g) ?? []) {
      if (NAMED_SET.has(w) || /^(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|light-dark)\($/.test(w)) found.push(`${prop}: ${value.trim()}`);
    }
  }
  return found;
}

describe('adversary: the host sets light or dark (story:graph-theme-tokens)', () => {
  it('adv:host-sets-every-variable: every variable web/ui/README.md lists for the element is declared on :host, so an ancestor never reaches the drawing (D507)', async () => {
    const readme = read('README.md');
    const listed = [...readme.matchAll(/^\| `(--sa-[a-z0-9-]+)` \| ([^|]*)\|/gm)].filter((m) => !/not on the element/.test(m[2])).map((m) => m[1]);
    expect(listed.length, 'the README lists variables').toBeGreaterThan(10);
    expect(readme, 'the README promises it').toContain('It reads no variable an ancestor sets');
    const host = onHost(await sheet());
    expect(listed.filter((n) => !host.has(n)), 'listed, set on no :host rule, so inherited from an ancestor').toEqual([]);
  });

  it('adv:no-colour-word: styles.css and the element rules of its own name no colour by keyword or by a colour function (D506)', () => {
    expect(colourWords(read('src/styles.css')), 'styles.css').toEqual([]);
    expect(colourWords(HOST_RESET), 'HOST_RESET').toEqual([]);
    expect(colourWords(THEME_HOST), 'THEME_HOST').toEqual([]);
    // The check sees what it is for.
    expect(colourWords('.zz{fill: red; stroke: oklch(0.5 0.1 200); color: CanvasText; white-space: nowrap; font: 12px Tahoma}')).toEqual(['fill: red', 'stroke: oklch(0.5 0.1 200)', 'color: CanvasText']);
  });

  it('adv:sheet-order: the reset, the components, the light set, the dark set and the theme rules come in that order in the shadow sheet', async () => {
    const css = await sheet();
    const at = (s: string) => {
      const i = css.indexOf(s);
      expect(i, s).toBeGreaterThanOrEqual(0);
      return i;
    };
    const order = [at(HOST_RESET), at(':host {\n  --sa-card'), at(':host{--sa-bg:#ffffff;'), at(":host([theme='dark']){--sa-bg:#0f1115;"), at(":host([theme='dark']) .sa-c-blue{"), at(THEME_HOST)];
    expect(order).toEqual([...order].sort((a, b) => a - b));
    expect(css.lastIndexOf(":host([theme='dark']){--sa-bg"), 'one dark page set').toBe(order[3]);
  });

  it('adv:values: the getter reads light for every value but dark, and the setter writes what it is given', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      document.body.append(el);
    });
    for (const v of ['Dark', 'DARK', '', 'auto', ' dark', 'dark ', 'light', 'zz_dark']) {
      el.setAttribute('theme', v);
      expect(el.theme, JSON.stringify(v)).toBe('light');
      el.theme = v;
      expect(el.getAttribute('theme'), JSON.stringify(v)).toBe(v);
      expect(el.theme, JSON.stringify(v)).toBe('light');
    }
    el.theme = 'dark';
    el.setAttribute('theme', 'light');
    expect(el.theme, 'property then attribute').toBe('light');
    el.theme = 'dark';
    el.removeAttribute('theme');
    expect(el.theme, 'attribute removed').toBe('light');
    el.theme = 'dark';
    el.theme = undefined;
    expect(el.hasAttribute('theme')).toBe(false);
    expect((el.constructor as typeof HTMLElement & {observedAttributes: readonly string[]}).observedAttributes, 'theme is not observed (D502)').not.toContain('theme');
  });
});
