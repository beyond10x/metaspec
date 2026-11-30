/**
 * Adversary cases of story:graph-nested-expand on the committed scenes of fixtures/expected/nests/.
 * WAI-ARIA 1.2 gives the role `img` "children presentational: true": a control inside an element
 * of that role is not exposed to assistive technology. The expand button must be reachable.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {readdirSync, readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene} from '../src/index.js';

const root = resolve(process.cwd(), '../../fixtures/expected/nests');

afterEach(() => cleanup());

function scenes(): [string, Scene][] {
  const out: [string, Scene][] = [];
  for (const pack of readdirSync(root).sort()) {
    for (const file of readdirSync(join(root, pack)).sort()) {
      const scene = JSON.parse(readFileSync(join(root, pack, file), 'utf8')) as Scene;
      if (scene.boxes.some((b) => b.nested)) out.push([`${pack}/${file}`, scene]);
    }
  }
  return out;
}

describe('the expand button is exposed to assistive technology (story:graph-nested-expand)', () => {
  it.each(scenes())('%s: no expand button sits inside an element of role img', (_file, scene) => {
    const {container} = render(<ui.GraphView data={scene} />);
    const buttons = [...container.querySelectorAll('[role="button"].sa-scene__expand')];
    expect(buttons.length).toBeGreaterThan(0);
    for (const b of buttons) {
      expect(b.closest('[role="img"]'), b.getAttribute('data-id') ?? '').toBeNull();
    }
  });
});

describe('an expanded drawing of a rows view is the view as alone (D462)', () => {
  // The nested document of orchard-nests, drawn alone in its view of layout rows, has two bands
  // (its page data, `rows` of that scene). The room is reserved at that drawing's full height,
  // bands included; expanded, the drawing shows the boxes in the bands' places without them.
  it('orchard-nests/outer.work.json: the expanded rows drawing draws its bands and their titles', () => {
    const scene = scenes().find(([f]) => f === 'orchard-nests/outer.work.json')![1];
    const part = scene.boxes.find((b) => b.nested)!;
    expect(part.nested!.layout).toBe('rows');
    const {container} = render(<ui.GraphView data={scene} />);
    fireEvent.click(container.querySelector('[role="button"].sa-scene__expand')!);
    const drawing = container.querySelector('g.sa-scene__nested')!;
    expect(drawing.querySelectorAll('.sa-scene__band-title').length).toBeGreaterThan(0);
  });
});
