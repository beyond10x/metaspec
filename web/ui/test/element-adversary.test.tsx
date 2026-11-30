/**
 * Adversarial cases of `<metaspec-graph>` (story:graph-renderer-embed): the acceptance rows the
 * unit left as `it.todo`, and the claims of D475 (a move keeps the root, a property set before
 * the upgrade is taken) and D473 (the page's icons win over metaspec's) that no case of
 * element.test.tsx observes. On hand-written scenes of invented `zz_` words; no network.
 */
import {act, fireEvent} from '@testing-library/react';
import {afterEach, beforeAll, describe, expect, it} from 'vitest';
import '../src/element.js';
import type {MetaspecGraph} from '../src/element.js';
import type {GraphSwitchData, Presentation, Scene, SceneBox} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(async () => {
  await act(async () => {
    document.body.replaceChildren();
  });
  history.replaceState(null, '', '/');
});

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'blue', group: 'zz_group', container: false, on_border: false, ghost: false, findings: [], title: `${id} title`, x, y: 40, w: 120, h: 48, ...extra};
}

/** A scene as `metaspec docs build` writes it: part boxes with a focus route, one finding mark. */
function scene(id = 'zz_v', title = 'zz V'): Scene {
  return {
    format: 'metaspec-scene/1',
    document: 'zz/doc.yaml',
    view: {id, title, layout: 'layers', implicit: false},
    width: 480,
    height: 160,
    rows: [],
    boxes: [box('zz_alpha', 10, {icon: 'gate', findings: [1], focus: '/zz/focus/zz_alpha'}), box('zz_bravo', 180, {focus: '/zz/focus/zz_bravo'})],
    edges: [],
    marks: [{finding: 1, rule: 'zz_rule', gate: true, subject: 'zz_alpha', x: 120, y: 40, w: 22}],
    legend: [],
  };
}

async function mount(s: Scene | GraphSwitchData, parent: Element = document.body): Promise<MetaspecGraph> {
  const el = document.createElement('metaspec-graph');
  await act(async () => {
    el.scene = s;
    parent.append(el);
  });
  return el;
}

describe('<metaspec-graph> in a page that is not the docs site', () => {
  it('draws no link: no a[href] at all, so no #finding-, #view- or focus route of the docs site', async () => {
    const root = (await mount(scene())).shadowRoot!;
    expect(root.querySelectorAll('svg.sa-scene').length).toBe(1);
    const hrefs = [...root.querySelectorAll('a[href]')].map((a) => a.getAttribute('href'));
    expect(hrefs).toEqual([]);
  });

  it('a click on a part box sends metaspec-select {kind: part, id} and leaves location.hash unchanged', async () => {
    const el = await mount(scene());
    const seen: CustomEvent[] = [];
    document.addEventListener('metaspec-select', (e) => seen.push(e as CustomEvent));
    const before = location.hash;
    const alpha = el.shadowRoot!.querySelector('g[data-id="zz_alpha"]')!;
    await act(async () => {
      fireEvent.click(alpha);
    });
    const mark = el.shadowRoot!.querySelector('.sa-scene__mark') ?? alpha;
    await act(async () => {
      fireEvent.click(mark);
    });
    expect(location.hash).toBe(before);
    expect(seen.map((e) => e.detail)).toContainEqual(expect.objectContaining({kind: 'part', id: 'zz_alpha'}));
  });

  it('a move to another parent in one task keeps its root: the switch stays on the view the reader chose', async () => {
    const a = document.createElement('section');
    const b = document.createElement('section');
    document.body.append(a, b);
    const el = await mount({views: [scene('zz_v', 'zz V'), scene('zz_v/edges', 'zz V edges')]}, a);
    const root = el.shadowRoot!;
    await act(async () => {
      fireEvent.click(root.querySelectorAll('button.sa-switch__choice')[1]);
    });
    expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V edges of zz/doc.yaml');
    await act(async () => {
      b.append(el);
    });
    expect(el.parentElement).toBe(b);
    expect(root.querySelectorAll('svg.sa-scene').length).toBe(1);
    expect(root.querySelector('svg.sa-scene > title')!.textContent).toBe('zz V edges of zz/doc.yaml');
  });

  it('takes a presentation set before it was upgraded, and the page icon wins over metaspec`s', async () => {
    const other = document.implementation.createHTMLDocument('');
    const el = other.createElement('metaspec-graph') as unknown as {scene?: Scene; presentation?: Presentation};
    const presentation: Presentation = {blocks: {}, groups: [], icons: {gate: 'M0 0h14v14z'}, vocabulary: {}};
    el.presentation = presentation;
    el.scene = scene();
    await act(async () => {
      document.body.append(document.adoptNode(el as unknown as Element));
    });
    const path = (el as unknown as Element).shadowRoot!.querySelector('g[data-id="zz_alpha"] svg.sa-scene__icon-inner path');
    expect(path!.getAttribute('d')).toBe('M0 0h14v14z');
  });

  it('a scene given as its JSON text (a static attribute bound by Vue) raises no error in the page, and a scene after it draws', async () => {
    const errors: unknown[] = [];
    const onError = (e: ErrorEvent) => {
      errors.push(e.error ?? e.message);
      e.preventDefault();
    };
    window.addEventListener('error', onError);
    try {
      const el = document.createElement('metaspec-graph');
      await act(async () => {
        (el as unknown as {scene: unknown}).scene = JSON.stringify(scene());
        document.body.append(el);
      });
      await act(async () => {
        el.scene = scene();
      });
      expect(el.shadowRoot!.querySelectorAll('svg.sa-scene').length).toBe(1);
      expect(errors).toEqual([]);
    } finally {
      window.removeEventListener('error', onError);
    }
  });
});
