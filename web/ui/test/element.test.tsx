/**
 * The web component `<metaspec-graph>` (story:graph-renderer-embed, D470 to D476): one element that
 * draws a scene (metaspec-scene/1) or a view with its edges view (GraphSwitchData) in its own
 * shadow root, for a page that is not the docs site (plain HTML, Vue, React). On hand-written
 * scenes of invented `zz_` words; no network.
 */
import {act, fireEvent} from '@testing-library/react';
import {afterEach, beforeAll, describe, expect, it, vi} from 'vitest';
import '../src/element.js';
import {dispatchSelect, MetaspecGraph, readInactive, readPresentation, readScene, selectProps, shadowCss} from '../src/element.js';
import type {GraphSwitchData, Matrix, MatrixHead, Scene, SceneBox, SceneEdge} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  await act(async () => {
    document.body.replaceChildren();
  });
});

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {
    id,
    label: id,
    lines: [],
    colour: 'blue',
    group: 'zz_group',
    container: false,
    on_border: false,
    ghost: false,
    findings: [],
    title: `${id} title`,
    x,
    y: 40,
    w: 120,
    h: 48,
    ...extra,
  };
}

function edge(from: string, to: string): SceneEdge {
  return {
    id: `${from}->${to}:zz_op`,
    from,
    to,
    label: 'zz_op',
    points: [
      [0, 64],
      [10, 64],
    ],
    label_at: {x: 0, y: 56, w: 40, h: 18},
    findings: [],
    title: `${from} to ${to} title`,
  };
}

/** 3 boxes, 2 edges, 1 mark, 1 legend entry. */
function stub(id = 'zz_v', title = 'zz V'): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id, title, layout: 'layers', implicit: false},
    width: 480,
    height: 160,
    rows: [],
    boxes: [box('zz_alpha', 10, {icon: 'gate', findings: [1]}), box('zz_bravo', 180), box('zz_charlie', 350)],
    edges: [edge('zz_alpha', 'zz_bravo'), edge('zz_bravo', 'zz_charlie')],
    marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_alpha', x: 120, y: 40, w: 22}],
    legend: [{label: 'zz Kilo', colour: 'blue', icon: 'gate', blocks: ['zz_kilo']}],
  };
}

function head(id: string): MatrixHead {
  return {id, block: 'zz_kilo', block_label: 'zz kilo', colour: 'blue', group: 'zz kilo', findings: [], title: id};
}

function matrixStub(): Scene {
  const matrix: Matrix = {
    targets: [head('zz_t1'), head('zz_t2')],
    callers: [head('zz_c1'), head('zz_c2'), head('zz_c3')],
    cells: [{caller: 'zz_c1', target: 'zz_t1', names: ['zz_op'], links: ['zz_c1->zz_t1:zz_op'], findings: []}],
    parts: [],
    links: [],
    marks: [],
  };
  return {...stub('zz_m', 'zz M'), width: 0, height: 0, boxes: [], edges: [], marks: [], legend: [], view: {id: 'zz_m', title: 'zz M', layout: 'matrix', implicit: false}, matrix};
}

function switchStub(): GraphSwitchData {
  return {views: [stub('zz_v', 'zz V'), stub('zz_v/edges', 'zz V edges')]};
}

async function mount(scene: Scene | GraphSwitchData): Promise<MetaspecGraph> {
  const el = document.createElement('metaspec-graph') as MetaspecGraph;
  await act(async () => {
    el.scene = scene;
    document.body.append(el);
  });
  return el;
}

function shadow(el: Element): ShadowRoot {
  const root = el.shadowRoot;
  if (!root) throw new Error('metaspec-graph has no open shadow root');
  return root;
}

describe('<metaspec-graph>', () => {
  it('is defined after the import and draws in its shadow root only', async () => {
    expect(customElements.get('metaspec-graph')).toBe(MetaspecGraph);
    const el = await mount(stub());
    expect(shadow(el).querySelectorAll('svg.sa-scene').length).toBe(1);
    expect(el.querySelector('svg')).toBeNull();
    expect(el.children.length).toBe(0);
  });

  it('draws one box per box and one edge per edge, at the scene size, with its titles', async () => {
    const scene = stub();
    const root = shadow(await mount(scene));
    expect(root.querySelectorAll('g.sa-scene__box').length).toBe(3);
    expect(root.querySelectorAll('g.sa-scene__edge').length).toBe(2);
    const svg = root.querySelector('svg.sa-scene')!;
    expect(svg.getAttribute('width')).toBe('480');
    expect(svg.getAttribute('height')).toBe('160');
    const titles = [...root.querySelectorAll('g.sa-scene__box > title, g.sa-scene__edge > title')].map((t) => t.textContent);
    expect(titles).toEqual([...scene.boxes.map((b) => b.title), ...scene.edges.map((e) => e.title)]);
    expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V of zz/doc.yaml');
    expect(root.querySelectorAll('.sa-legend li').length).toBe(1);
  });

  it('draws a matrix scene as a table: one column head per target, one row head per caller', async () => {
    const root = shadow(await mount(matrixStub()));
    expect(root.querySelectorAll('th[scope=col]').length).toBe(2);
    expect(root.querySelectorAll('th[scope=row]').length).toBe(3);
  });

  it('draws a GraphSwitchData as the switch; the second choice shows the /edges view', async () => {
    const root = shadow(await mount(switchStub()));
    const buttons = [...root.querySelectorAll('button.sa-switch__choice')];
    expect(buttons.length).toBe(2);
    expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V of zz/doc.yaml');
    fireEvent.click(buttons[1]);
    expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V edges of zz/doc.yaml');
    expect(root.querySelector('figure.sa-graph')!.id).toBe('view-zz_v/edges');
  });

  it('gives two embeds of one scene the same ids, each resolved inside its own shadow root (D510)', async () => {
    const a = shadow(await mount(stub()));
    const b = shadow(await mount(stub()));
    const own = (r: ShadowRoot) => [...r.querySelectorAll('[id]')].map((e) => e.id);
    for (const r of [a, b]) {
      const ids = own(r);
      expect(new Set(ids).size).toBe(ids.length);
      const refs = [
        ...[...r.querySelectorAll('[aria-labelledby]')].flatMap((e) => e.getAttribute('aria-labelledby')!.split(/\s+/)),
        ...[...r.querySelectorAll('[marker-end]')].map((e) => /^url\(#(.+)\)$/.exec(e.getAttribute('marker-end')!)![1]),
      ];
      expect(refs.length).toBeGreaterThan(2);
      for (const ref of refs) {
        expect(r.getElementById(ref), ref).not.toBeNull();
        expect(document.getElementById(ref), ref).toBeNull();
      }
    }
    expect(own(a).length).toBeGreaterThan(0);
    expect(own(b)).toEqual(own(a));
  });

  it('draws an icon of metaspec as its path with no presentation given', async () => {
    const root = shadow(await mount(stub()));
    const icon = root.querySelector('g[data-id="zz_alpha"] svg.sa-scene__icon-inner')!;
    expect(icon.querySelector('path')).not.toBeNull();
    expect(icon.querySelector('text.sa-monogram')).toBeNull();
  });

  it('styles its shadow root with :host and the palette, and no :root selector', async () => {
    const root = shadow(await mount(stub()));
    const css = [...root.querySelectorAll('style')].map((s) => s.textContent ?? '').join('\n');
    expect(css).toMatch(/:host\s*\{/);
    expect(css).toMatch(/\.sa-c-blue\s*\{/);
    expect(css).not.toMatch(/:root/);
  });

  it('turns :root into :host in a style sheet', () => {
    expect(shadowCss(':root{--a:1}\n.x{}', ':root{--b:2}')).toBe(':host{--a:1}\n.x{}\n:host{--b:2}');
  });

  it('unmounts on removal, draws again when attached again, and keeps one root when .scene is set twice', async () => {
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      const el = await mount(stub());
      const root = shadow(el);
      await act(async () => {
        el.remove();
      });
      expect(root.querySelector('svg.sa-scene')).toBeNull();
      await act(async () => {
        document.body.append(el);
      });
      expect(root.querySelectorAll('svg.sa-scene').length).toBe(1);
      await act(async () => {
        el.scene = stub('zz_w', 'zz W');
      });
      await act(async () => {
        el.scene = stub('zz_x', 'zz X');
      });
      expect(root.querySelectorAll('svg.sa-scene').length).toBe(1);
      expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz X of zz/doc.yaml');
      expect(errors).not.toHaveBeenCalled();
    } finally {
      errors.mockRestore();
    }
  });

  it('takes a scene set on it before it was upgraded', async () => {
    const other = document.implementation.createHTMLDocument('');
    const el = other.createElement('metaspec-graph') as unknown as {scene?: Scene};
    el.scene = stub();
    await act(async () => {
      document.body.append(document.adoptNode(el as unknown as Element));
    });
    expect(el).toBeInstanceOf(MetaspecGraph);
    expect(shadow(el as unknown as Element).querySelectorAll('svg.sa-scene').length).toBe(1);
  });

  it('exposes scene, presentation and selected as properties', async () => {
    const el = await mount(stub());
    const p = {blocks: {}, groups: [], icons: {}, vocabulary: {}};
    await act(async () => {
      el.presentation = p;
      el.selected = {kind: 'part', id: 'zz_bravo'};
    });
    expect((el.scene as Scene).view.id).toBe('zz_v');
    expect(el.presentation).toBe(p);
    expect(el.selected).toEqual({kind: 'part', id: 'zz_bravo'});
  });

  it('passes selected on as an array: one ref, an array of two parts, or none', async () => {
    const two = [
      {kind: 'part', id: 'zz_alpha'},
      {kind: 'part', id: 'zz_charlie'},
    ] as const;
    const host = document.createElement('div');
    expect(selectProps(host, two).selected).toEqual(two);
    expect(selectProps(host, {kind: 'link', id: 'zz_alpha->zz_bravo:zz_op'}).selected).toEqual([{kind: 'link', id: 'zz_alpha->zz_bravo:zz_op'}]);
    expect(selectProps(host, null).selected).toEqual([]);
    expect(selectProps(host, undefined).selected).toEqual([]);
    const el = await mount(stub());
    await act(async () => {
      el.selected = two;
    });
    expect(el.selected).toBe(two);
    expect(shadow(el).querySelectorAll('svg.sa-scene').length).toBe(1);
  });

  it('dispatches a selection as a composed, bubbling metaspec-select from the host', () => {
    const outer = document.createElement('div');
    const el = document.createElement('metaspec-graph');
    outer.append(el);
    document.body.append(outer);
    const seen: CustomEvent[] = [];
    outer.addEventListener('metaspec-select', (e) => seen.push(e as CustomEvent));
    dispatchSelect(el, {kind: 'part', id: 'zz_alpha'});
    expect(seen.length).toBe(1);
    expect(seen[0].bubbles).toBe(true);
    expect(seen[0].composed).toBe(true);
    expect(seen[0].detail).toEqual({kind: 'part', id: 'zz_alpha'});
  });

  it('a click on a part box dispatches metaspec-select {kind: part, id} and leaves location.hash unchanged', async () => {
    const el = await mount(linked());
    const seen: CustomEvent[] = [];
    el.addEventListener('metaspec-select', (e) => seen.push(e as CustomEvent));
    const before = location.hash;
    await act(async () => {
      fireEvent.click(shadow(el).querySelector('g[data-id="zz_bravo"]')!);
    });
    expect(location.hash).toBe(before);
    expect(seen.map((e) => e.detail)).toEqual([{kind: 'part', id: 'zz_bravo'}]);
  });

  it('draws no a[href^="#finding-"] and no a[href^="#view-"]: no link at all, in a scene, a switch or a matrix', async () => {
    for (const data of [linked(), {views: [linked(), linked('zz_v/edges', 'zz V edges')]} as GraphSwitchData, matrixStub()]) {
      const root = shadow(await mount(data));
      expect(root.querySelector('.sa-scene, .sa-matrix, table')).not.toBeNull();
      expect([...root.querySelectorAll('a, [href]')].map((a) => a.outerHTML.slice(0, 80))).toEqual([]);
    }
  });
});

/** The stub as `metaspec docs build` writes it for the docs site: boxes with a focus route, a collapsed region. */
function linked(id = 'zz_v', title = 'zz V'): Scene {
  const s = stub(id, title);
  return {
    ...s,
    boxes: [
      box('zz_alpha', 10, {icon: 'gate', findings: [1], focus: '/zz/focus/zz_alpha'}),
      box('zz_bravo', 180, {focus: '/zz/focus/zz_bravo'}),
      box('zz_charlie', 350, {collapsed: {view: 'zz_v/zz_charlie', parts: 2, findings: []}}),
    ],
  };
}

describe('<metaspec-graph> shadow sheet (D477)', () => {
  it('resets on :host every text property a page passes on through inheritance', async () => {
    const root = shadow(await mount(stub()));
    const css = [...root.querySelectorAll('style')].map((s) => s.textContent ?? '').join('\n');
    const hosts = [...css.matchAll(/:host\s*\{([^}]*)\}/g)].map((m) => m[1]);
    const reset = hosts.find((body) => /direction\s*:/.test(body));
    expect(reset, 'a :host rule that sets direction').toBeDefined();
    const decls = Object.fromEntries(
      reset!
        .split(';')
        .map((d) => d.split(':').map((x) => x.trim()))
        .filter((d) => d.length === 2 && d[0]),
    );
    expect(decls).toMatchObject({
      direction: 'ltr',
      'letter-spacing': 'normal',
      'word-spacing': 'normal',
      'text-transform': 'none',
      'font-style': 'normal',
      'font-variant': 'normal',
      'line-height': 'normal',
      'text-align': 'start',
    });
  });
});

/** The metaspec-error events the element sends, and any error that reaches the page. */
function watch(el: EventTarget): {reasons: string[]; page: unknown[]; stop: () => void} {
  const reasons: string[] = [];
  const page: unknown[] = [];
  const onError = (e: Event) => reasons.push((e as CustomEvent<{reason: string}>).detail.reason);
  const onPage = (e: ErrorEvent) => {
    page.push(e.error ?? e.message);
    e.preventDefault();
  };
  el.addEventListener('metaspec-error', onError);
  window.addEventListener('error', onPage);
  return {
    reasons,
    page,
    stop: () => {
      el.removeEventListener('metaspec-error', onError);
      window.removeEventListener('error', onPage);
    },
  };
}

function drawn(el: Element): number {
  return shadow(el).querySelectorAll('svg.sa-scene, table').length;
}

describe('<metaspec-graph> input (D478)', () => {
  it('takes a scene as its JSON text, set as a property', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    await act(async () => {
      (el as {scene: unknown}).scene = JSON.stringify(stub());
      document.body.append(el);
    });
    expect(drawn(el)).toBe(1);
    expect((el.scene as Scene).view.id).toBe('zz_v');
  });

  it('takes scene, presentation and selected from their attributes, and draws again when one changes', async () => {
    expect(MetaspecGraph.observedAttributes).toEqual(['scene', 'presentation', 'selected', 'inactive', 'follow', 'min-label-px']);
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    const w = watch(el);
    try {
      await act(async () => {
        el.setAttribute('scene', JSON.stringify(stub()));
        el.setAttribute('presentation', JSON.stringify({blocks: {}, groups: [], icons: {gate: 'M0 0h14v14z'}, vocabulary: {}}));
        el.setAttribute('selected', JSON.stringify({kind: 'part', id: 'zz_bravo'}));
        document.body.append(el);
      });
      const root = shadow(el);
      expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V of zz/doc.yaml');
      expect(root.querySelector('g[data-id="zz_alpha"] svg.sa-scene__icon-inner path')!.getAttribute('d')).toBe('M0 0h14v14z');
      expect(root.querySelector('g[data-id="zz_bravo"]')!.getAttribute('aria-pressed')).toBe('true');
      await act(async () => {
        el.setAttribute('scene', JSON.stringify(switchStub()));
      });
      expect(root.querySelectorAll('button.sa-switch__choice').length).toBe(2);
      await act(async () => {
        el.removeAttribute('scene');
      });
      expect(drawn(el)).toBe(0);
      expect(w.reasons).toEqual([]);
    } finally {
      w.stop();
    }
  });

  it('takes a scene attribute set before it was upgraded', async () => {
    const other = document.implementation.createHTMLDocument('');
    other.body.innerHTML = `<metaspec-graph scene='${JSON.stringify(stub())}'></metaspec-graph>`;
    const el = other.body.firstElementChild!;
    await act(async () => {
      document.body.append(document.adoptNode(el));
    });
    expect(el).toBeInstanceOf(MetaspecGraph);
    expect(drawn(el)).toBe(1);
  });

  const notScenes: [string, unknown][] = [
    ['text that is not JSON', '{"format": "metaspec-scene/1"'],
    ['the empty text', ''],
    ['a number', 42],
    ['an array', []],
    ['an object of another format', {...stub(), format: 'zz-scene/9'}],
    ['a scene without a view', {...stub(), view: undefined}],
    ['a scene whose view has no title', {...stub(), view: {id: 'zz_v', layout: 'layers', implicit: false}}],
    ['a scene whose boxes are no list', {...stub(), boxes: {}}],
    ['a scene with a box that is no object', {...stub(), boxes: [null]}],
    ['a scene whose width is no number', {...stub(), width: '480'}],
    ['a scene with a matrix that is no object', {...stub(), matrix: 'zz'}],
    ['the JSON text of an object of another format', JSON.stringify({format: 'zz-scene/9'})],
    ['a switch of one view', {views: [stub()]}],
    ['a switch whose second view is no scene', {views: [stub(), {format: 'metaspec-scene/1'}]}],
  ];

  for (const [what, input] of notScenes) {
    it(`draws nothing, throws nothing and sends metaspec-error for a scene that is ${what}`, async () => {
      const el = await mount(stub());
      expect(drawn(el)).toBe(1);
      const w = watch(el);
      try {
        await act(async () => {
          expect(() => {
            (el as {scene: unknown}).scene = input;
          }).not.toThrow();
        });
        expect(drawn(el)).toBe(0);
        expect(el.scene).toBeUndefined();
        expect(w.reasons.length).toBe(1);
        expect(w.reasons[0]).toMatch(/^scene\b/);
        expect(w.page).toEqual([]);
      } finally {
        w.stop();
      }
    });
  }

  const notPresentations: [string, unknown][] = [
    ['text that is not JSON', '{'],
    ['a number', 7],
    ['an array', []],
    ['a table without icons', {blocks: {}, groups: [], vocabulary: {}}],
    ['a table whose blocks are a list', {blocks: [], groups: [], icons: {}, vocabulary: {}}],
    ['a table whose groups are no list', {blocks: {}, groups: {}, icons: {}, vocabulary: {}}],
    ['a table with an icon that is no path', {blocks: {}, groups: [], icons: {gate: 3}, vocabulary: {}}],
  ];

  for (const [what, input] of notPresentations) {
    it(`draws nothing, throws nothing and sends metaspec-error for a presentation that is ${what}`, async () => {
      const el = await mount(stub());
      const w = watch(el);
      try {
        await act(async () => {
          expect(() => {
            (el as {presentation: unknown}).presentation = input;
          }).not.toThrow();
        });
        expect(drawn(el)).toBe(0);
        expect(el.presentation).toBeUndefined();
        expect(w.reasons.length).toBe(1);
        expect(w.reasons[0]).toMatch(/^presentation\b/);
        expect(w.page).toEqual([]);
        await act(async () => {
          el.presentation = {blocks: {}, groups: [], icons: {}, vocabulary: {}};
        });
        expect(drawn(el)).toBe(1);
      } finally {
        w.stop();
      }
    });
  }

  it('sends metaspec-error for a selected that is no ref, and draws with none selected', async () => {
    const el = await mount(stub());
    const w = watch(el);
    try {
      for (const input of ['zz_alpha', [{kind: 'zz', id: 'zz_alpha'}], {kind: 'part'}, 5]) {
        await act(async () => {
          (el as {selected: unknown}).selected = input;
        });
        expect(drawn(el)).toBe(1);
        expect(shadow(el).querySelector('[aria-pressed="true"]')).toBeNull();
      }
      expect(w.reasons.length).toBe(4);
      for (const r of w.reasons) expect(r).toMatch(/^selected\b/);
      expect(w.page).toEqual([]);
    } finally {
      w.stop();
    }
  });

  it('sends metaspec-error, not a page error, when a scene of the right shape fails to draw', async () => {
    const el = await mount(stub());
    const w = watch(el);
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      const broken = {...stub(), edges: [{...edge('zz_alpha', 'zz_bravo'), points: 'zz'}]};
      await act(async () => {
        (el as {scene: unknown}).scene = broken;
      });
      expect(drawn(el)).toBe(0);
      expect(w.reasons.length).toBe(1);
      expect(w.reasons[0]).toMatch(/^scene\b/);
      expect(w.page).toEqual([]);
      await act(async () => {
        el.scene = stub('zz_w', 'zz W');
      });
      expect(shadow(el).querySelector('svg.sa-scene > title')!.textContent).toBe('zz W of zz/doc.yaml');
    } finally {
      errors.mockRestore();
      w.stop();
    }
  });

  it('sends metaspec-error for bad input set before it is attached, and draws nothing then', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    const w = watch(el);
    try {
      await act(async () => {
        (el as {scene: unknown}).scene = 'zz';
        document.body.append(el);
      });
      expect(drawn(el)).toBe(0);
      expect(w.reasons.length).toBe(1);
      expect(w.page).toEqual([]);
    } finally {
      w.stop();
    }
  });

  it('takes every scene and presentation of the committed site as valid', async () => {
    const {readFileSync, readdirSync, statSync} = await import('node:fs');
    const {join, resolve} = await import('node:path');
    const walk = (dir: string): string[] => readdirSync(dir).flatMap((n) => (statSync(join(dir, n)).isDirectory() ? walk(join(dir, n)) : [join(dir, n)]));
    const site = resolve(process.cwd(), '../../fixtures/expected/site');
    let scenes = 0;
    let presentations = 0;
    for (const f of walk(site).filter((p) => p.endsWith('.json'))) {
      const j = JSON.parse(readFileSync(f, 'utf8')) as {data?: Record<string, unknown>; presentation?: unknown};
      for (const [k, v] of Object.entries(j.data ?? {})) {
        if (!/^scene-\d+$/.test(k)) continue;
        scenes += 1;
        expect(readScene(v), `${f} ${k}`).toEqual({ok: true, value: v});
      }
      if (j.presentation !== undefined) {
        presentations += 1;
        expect(readPresentation(j.presentation), f).toEqual({ok: true, value: j.presentation});
      }
    }
    expect(scenes).toBeGreaterThan(50);
    expect(presentations).toBe(2);
  });
});

describe('<metaspec-graph> inactive (story:inactive-nested, D604, D605)', () => {
  /** The ids of the dimmed box groups in the element's shadow root. */
  const dimmedBoxes = (el: Element) => [...shadow(el).querySelectorAll('g.sa-scene__box.sa-scene__box--inactive')].map((g) => g.getAttribute('data-id'));

  it('inactive:element: the attribute of JSON text and the property dim the parts they name; removing the attribute removes the dimming', async () => {
    const el = document.createElement('metaspec-graph') as MetaspecGraph;
    const w = watch(el);
    try {
      await act(async () => {
        el.setAttribute('scene', JSON.stringify(stub()));
        el.setAttribute('inactive', '["zz_alpha"]');
        document.body.append(el);
      });
      expect(dimmedBoxes(el)).toEqual(['zz_alpha']);
      expect(shadow(el).querySelector('g.sa-scene__box[data-id="zz_alpha"]')!.getAttribute('data-inactive')).toBe('true');
      expect(shadow(el).querySelectorAll('g.sa-scene__edge--inactive').length).toBe(1);
      expect(el.inactive).toEqual(['zz_alpha']);
      await act(async () => {
        el.inactive = ['zz_bravo', 'zz_charlie'];
      });
      expect(dimmedBoxes(el)).toEqual(['zz_bravo', 'zz_charlie']);
      await act(async () => {
        el.setAttribute('inactive', '["zz_charlie"]');
      });
      expect(dimmedBoxes(el)).toEqual(['zz_charlie']);
      await act(async () => {
        el.removeAttribute('inactive');
      });
      expect(dimmedBoxes(el)).toEqual([]);
      expect(shadow(el).querySelector('[data-inactive]')).toBeNull();
      expect(el.inactive).toBeUndefined();
      await act(async () => {
        el.inactive = JSON.stringify(['zz_bravo']);
      });
      expect(dimmedBoxes(el)).toEqual(['zz_bravo']);
      await act(async () => {
        el.inactive = null;
      });
      expect(dimmedBoxes(el)).toEqual([]);
      expect(w.reasons).toEqual([]);
    } finally {
      w.stop();
    }
  });

  it('inactive:element-error: a malformed inactive sends metaspec-error with its reason, draws no dimming and keeps the scene drawn', async () => {
    const el = await mount(stub());
    const w = watch(el);
    try {
      const bad: unknown[] = ['zz_alpha', '{"zz_alpha": true}', [1], ['zz_alpha', null], {id: 'zz_alpha'}, 5, 'null'];
      for (const input of bad) {
        await act(async () => {
          el.inactive = ['zz_alpha'];
        });
        expect(dimmedBoxes(el)).toEqual(['zz_alpha']);
        await act(async () => {
          (el as {inactive: unknown}).inactive = input;
        });
        expect(drawn(el), String(input)).toBe(1);
        expect(dimmedBoxes(el), String(input)).toEqual([]);
        expect(el.inactive).toBeUndefined();
      }
      await act(async () => {
        el.setAttribute('inactive', 'zz_alpha');
      });
      expect(drawn(el)).toBe(1);
      expect(dimmedBoxes(el)).toEqual([]);
      expect(w.reasons.length).toBe(bad.length + 1);
      for (const r of w.reasons) expect(r).toMatch(/^inactive\b/);
      expect(w.page).toEqual([]);
      // A refused inactive blocks no other input (D604).
      await act(async () => {
        el.selected = {kind: 'part', id: 'zz_bravo'};
      });
      expect(shadow(el).querySelector('g[data-id="zz_bravo"]')!.getAttribute('aria-pressed')).toBe('true');
    } finally {
      w.stop();
    }
  });

  it('inactive:element-upgrade: an inactive set on the element before it was upgraded is taken', async () => {
    const other = document.implementation.createHTMLDocument('');
    const el = other.createElement('metaspec-graph') as unknown as {scene?: Scene; inactive?: string[]};
    el.scene = stub();
    el.inactive = ['zz_charlie'];
    await act(async () => {
      document.body.append(document.adoptNode(el as unknown as Element));
    });
    expect(el).toBeInstanceOf(MetaspecGraph);
    expect(dimmedBoxes(el as unknown as Element)).toEqual(['zz_charlie']);
  });

  it('inactive:element-read: readInactive takes a list of strings or its JSON text, and none for null or undefined', () => {
    expect(readInactive(undefined)).toEqual({ok: true, value: undefined});
    expect(readInactive(null)).toEqual({ok: true, value: undefined});
    expect(readInactive(['zz_a'])).toEqual({ok: true, value: ['zz_a']});
    expect(readInactive('[]')).toEqual({ok: true, value: []});
    expect(readInactive('["zz_a","zz_b"]')).toEqual({ok: true, value: ['zz_a', 'zz_b']});
    expect(readInactive('zz_a')).toEqual({ok: false, reason: expect.stringMatching(/^inactive is not JSON/)});
    expect(readInactive([1])).toEqual({ok: false, reason: 'inactive is not a list of part ids'});
  });
});
