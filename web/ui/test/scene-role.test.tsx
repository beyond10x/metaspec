/**
 * The role of a drawing (story:scene-nested-interactive, D593 to D595). WAI-ARIA 1.2 gives the
 * role `img` "children presentational: true", and axe's rule nested-interactive refuses an
 * element of that role that holds a link or a focusable element. A drawing that holds one is
 * `group`; a drawing that holds none stays `img`. Checked on made-up scenes and on every drawing
 * of the committed pages of both fixture packs (fixtures/expected/site).
 */
import {cleanup, render} from '@testing-library/react';
import {existsSync, readdirSync, readFileSync, statSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {GraphSwitchData, Presentation, Scene, SceneBox} from '../src/index.js';

afterEach(() => cleanup());

function box(id: string, x: number, extra: Partial<SceneBox> = {}): SceneBox {
  return {id, label: id, lines: [], colour: 'slate', group: 'g', container: false, on_border: false, ghost: false, findings: [], title: id, x, y: 20, w: 120, h: 40, ...extra};
}

function scene(boxes: SceneBox[]): Scene {
  return {
    format: 'metaspec-scene/1', document: 'd/zz.yaml', view: {id: 'zz', title: 'Zz', layout: 'rows', implicit: false},
    width: 600, height: 100, rows: [], boxes, edges: [], badges: [], marks: [], legend: [],
  };
}

const role = (c: HTMLElement) => c.querySelector('svg.sa-scene')!.getAttribute('role');
const interactive = (c: HTMLElement) => c.querySelector('svg.sa-scene')!.querySelectorAll('a[href], [tabindex], [role="button"]').length;

describe('a drawing that holds a link is a group (story:scene-nested-interactive)', () => {
  it('a scene whose one link is a box with a focus page, with no marks, is a group', () => {
    const {container} = render(<ui.GraphView data={scene([box('zz_a', 20, {focus: '/zz/zz_a'}), box('zz_b', 200)])} />);
    expect(container.querySelector('svg.sa-scene a')).not.toBeNull();
    expect(role(container)).toBe('group');
  });

  it('a scene whose one link is a collapsed region, with no marks, is a group', () => {
    const collapsed = {parts: 2, view: 'zz/zz_r', findings: []};
    const {container} = render(<ui.GraphView data={scene([box('zz_r', 20, {collapsed}), box('zz_b', 200)])} />);
    expect(container.querySelector('svg.sa-scene a')).not.toBeNull();
    expect(role(container)).toBe('group');
  });

  it('a scene that draws no link stays an image', () => {
    const {container} = render(<ui.GraphView data={scene([box('zz_a', 20), box('zz_b', 200)])} />);
    expect(interactive(container)).toBe(0);
    expect(role(container)).toBe('img');
  });
});

const expected = resolve(process.cwd(), '../../fixtures/expected/site');

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

describe('every drawing of the committed pages', () => {
  it('is an image exactly when it holds no link and no focusable element', () => {
    let groups = 0;
    let images = 0;
    for (const pack of readdirSync(expected).filter((n) => existsSync(join(expected, n, 'site.json'))).sort()) {
      const site = JSON.parse(readFileSync(join(expected, pack, 'site.json'), 'utf8')) as {presentation: Presentation};
      for (const file of walk(join(expected, pack, 'pages')).filter((f) => f.endsWith('.json'))) {
        const page = JSON.parse(readFileSync(file, 'utf8')) as {data?: Record<string, unknown>};
        const drawings = Object.entries(page.data ?? {})
          .filter(([k]) => k.startsWith('scene-'))
          .flatMap(([, v]) => ('views' in (v as object) ? (v as GraphSwitchData).views : [v as Scene]))
          .filter((s) => !s.matrix);
        for (const s of drawings) {
          const {container} = render(<ui.GraphView data={s} presentation={site.presentation} />);
          const held = interactive(container);
          expect(role(container), `${file} ${s.view.id}: ${held} interactive elements`).toBe(held > 0 ? 'group' : 'img');
          if (held > 0) groups += 1;
          else images += 1;
          cleanup();
        }
      }
    }
    expect(groups).toBeGreaterThan(10);
    expect(images).toBeGreaterThan(0);
  });
});
