/**
 * story:graph-nested-expand: a part that nests a document expands and collapses in place. The
 * scenes are the committed scenes of the invented packs under fixtures/nests/
 * (fixtures/expected/nests/<pack>/<document>.<view>.json), which the layout tests write. The
 * room of the nested drawing is reserved in the scene, so expanding changes only the state of
 * GraphView: no other box moves.
 */
import {cleanup, fireEvent, render} from '@testing-library/react';
import {readdirSync, readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {Scene, SceneBox} from '../src/index.js';

const root = resolve(process.cwd(), '../../fixtures/expected/nests');

afterEach(() => cleanup());

/** Every committed scene that has a box with a nested drawing, by its file. */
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

/** The body rect of each drawn box outside every nested drawing: `<id> x y w h`. */
function outerRects(container: HTMLElement): string[] {
  return [...container.querySelectorAll('g.sa-scene__box')]
    .filter((g) => !g.closest('.sa-scene__nested'))
    .map((g) => {
      const r = g.querySelector('rect.sa-scene__body')!;
      return `${g.getAttribute('data-id')} ${['x', 'y', 'width', 'height'].map((a) => r.getAttribute(a)).join(' ')}`;
    });
}

function innerBoxes(container: HTMLElement, id: string): Element[] {
  const drawing = container.querySelector(`g.sa-scene__nested[data-nests="${id}"]`);
  return drawing ? [...drawing.querySelectorAll(':scope > g > g.sa-scene__box')] : [];
}

describe('a part that nests a document (story:graph-nested-expand)', () => {
  const all = scenes();

  it('has committed scenes of both invented packs', () => {
    expect(new Set(all.map(([f]) => f.split('/')[0])).size).toBeGreaterThanOrEqual(2);
  });

  it.each(all)('%s: the button toggles aria-expanded and the inner boxes, and no other box moves', (_file, scene) => {
    const {container} = render(<ui.GraphView data={scene} />);
    for (const p of scene.boxes.filter((b): b is SceneBox & {nested: NonNullable<SceneBox['nested']>} => b.nested !== undefined)) {
      const button = container.querySelector(`[role="button"].sa-scene__expand[data-id="${p.id}"]`);
      expect(button, p.id).not.toBeNull();
      // The button sits outside any link of the box (P8).
      expect(button!.closest('a')).toBeNull();
      expect(button!.getAttribute('aria-expanded')).toBe('false');
      expect(innerBoxes(container, p.id)).toHaveLength(0);
      const before = outerRects(container);

      fireEvent.click(button!);
      expect(button!.getAttribute('aria-expanded')).toBe('true');
      const shown = innerBoxes(container, p.id);
      expect(shown.map((g) => g.getAttribute('data-id'))).toEqual(p.nested.boxes.map((b) => b.id));
      shown.forEach((g, i) => {
        const r = g.querySelector('rect.sa-scene__body')!;
        const b = p.nested.boxes[i];
        expect([r.getAttribute('x'), r.getAttribute('y')]).toEqual([String(b.x), String(b.y)]);
        // Every inner box lies inside the border of the part.
        expect(b.x >= p.x && b.x + b.w <= p.x + p.w && b.y >= p.y && b.y + b.h <= p.y + p.h).toBe(true);
      });
      expect(container.querySelectorAll(`g.sa-scene__nested[data-nests="${p.id}"] .sa-scene__edge`)).toHaveLength(p.nested.edges.length);
      expect(outerRects(container)).toEqual(before);

      fireEvent.keyDown(button!, {key: 'Enter'});
      expect(button!.getAttribute('aria-expanded')).toBe('false');
      expect(innerBoxes(container, p.id)).toHaveLength(0);
      expect(outerRects(container)).toEqual(before);
    }
  });

  it('draws no button in a scene without nested drawings', () => {
    const plain = all[0][1];
    const scene: Scene = {...plain, boxes: plain.boxes.map(({nested: _n, ...b}) => b)};
    const {container} = render(<ui.GraphView data={scene} />);
    expect(container.querySelectorAll('.sa-scene__expand')).toHaveLength(0);
    expect(container.querySelectorAll('.sa-scene__nested')).toHaveLength(0);
  });
});
