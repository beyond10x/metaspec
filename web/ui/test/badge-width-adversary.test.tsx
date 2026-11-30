/**
 * Adversary case of story:badge-width (D313): a badge cut to its caller's box draws its label
 * with `…` and a `<title>` that begins with the whole label, on the docs site as on the static
 * page. The want is the badge's drawing on the committed static page of the same view
 * (fixtures/expected/<pack>/pages/<class>/<doc>.html), which `metaspec render` writes.
 */
import {cleanup, render} from '@testing-library/react';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {GraphSwitchData, Presentation} from '../src/index.js';

const fixtures = resolve(process.cwd(), '../../fixtures/expected');

afterEach(() => cleanup());

/** The `<text>` and `<title>` of each hub badge of a static page, by the badge's link id. */
function staticBadges(html: string): Map<string, {text: string; title: string}> {
  const out = new Map<string, {text: string; title: string}>();
  const unesc = (s: string) => s.replace(/&gt;/g, '>').replace(/&lt;/g, '<').replace(/&quot;/g, '"').replace(/&amp;/g, '&');
  const re = /<g class="hublink[^"]*" id="[^"]*" data-id="([^"]*)"><title>([^<]*)<\/title><rect[^>]*\/><text[^>]*>([^<]*)<\/text>/g;
  for (const m of html.matchAll(re)) out.set(unesc(m[1]), {title: unesc(m[2]), text: unesc(m[3])});
  return out;
}

describe('a badge cut to its box on the docs site (D313)', () => {
  it('draws the label the static page draws, with … and the whole label first in its title', () => {
    const page = JSON.parse(readFileSync(join(fixtures, 'site/orchard/pages/layout/hillside.json'), 'utf8'));
    const site = JSON.parse(readFileSync(join(fixtures, 'site/orchard/site.json'), 'utf8')) as {presentation: Presentation};
    const data = page.data['scene-1'] as GraphSwitchData;
    const [hubs] = data.views;
    const want = staticBadges(readFileSync(join(fixtures, 'orchard/pages/layout/hillside.html'), 'utf8'));
    const cut = [...want.values()].filter((b) => b.text.endsWith('…'));
    expect(cut.length, 'the static page draws a cut badge').toBeGreaterThan(0);
    const {container} = render(<ui.GraphSwitch data={data} presentation={site.presentation} />);
    for (const b of hubs.badges ?? []) {
      const g = container.querySelector(`g.sa-scene__badge[data-id="${b.id}"]`);
      expect(g, b.id).not.toBeNull();
      const w = want.get(b.id);
      expect(w, `${b.id} on the static page`).toBeDefined();
      expect(g!.querySelector('text')!.textContent, `${b.id}: the label drawn in a pill of ${b.at.w} px`).toBe(w!.text);
      if (w!.text !== b.label) {
        expect(g!.querySelector('title')!.textContent!.split('\n')[0], `${b.id}: the title begins with the whole label`).toBe(b.label);
      }
    }
  });
});
