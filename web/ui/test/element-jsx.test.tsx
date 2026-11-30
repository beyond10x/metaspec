/**
 * Adversarial case of `<metaspec-graph>` (story:graph-renderer-embed): the README's React 19 use,
 * `<metaspec-graph scene={scene} />`, in a TSX file of a React page. Vitest runs it; `tsc
 * --noEmit` of check:web typechecks it as a consumer's compiler would, with the element's types.
 */
import {act, render} from '@testing-library/react';
import {beforeAll, expect, it} from 'vitest';
import '../src/element.js';
import type {Scene} from '../src/index.js';

beforeAll(() => {
  (globalThis as {IS_REACT_ACT_ENVIRONMENT?: boolean}).IS_REACT_ACT_ENVIRONMENT = true;
});

const scene: Scene = {
  format: 'metaspec-scene/1',
  document: 'zz/doc.yaml',
  view: {id: 'zz_v', title: 'zz V', layout: 'layers', implicit: false},
  width: 200,
  height: 100,
  rows: [],
  boxes: [{id: 'zz_alpha', label: 'zz_alpha', lines: [], colour: 'blue', group: 'zz', container: false, on_border: false, ghost: false, findings: [], title: 'zz_alpha', x: 10, y: 30, w: 120, h: 48}],
  edges: [],
  marks: [],
  legend: [],
};

it('a React 19 page renders <metaspec-graph scene={scene} /> as the README shows, typed', async () => {
  let container!: HTMLElement;
  await act(async () => {
    container = render(<metaspec-graph scene={scene} />).container;
  });
  const el = container.querySelector('metaspec-graph')!;
  expect(el.shadowRoot!.querySelectorAll('svg.sa-scene').length).toBe(1);
});
