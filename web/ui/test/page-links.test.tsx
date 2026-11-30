/**
 * PageLinks (story:document-links, D327 to D330): one link per entry, its href as given, opened
 * with rel="noopener", its title drawn as text. On the committed pages of both fixture packs every
 * PageLinks tag draws the links of its data, and at least one does.
 */
import {cleanup, render} from '@testing-library/react';
import {readdirSync, readFileSync, statSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {afterEach, describe, expect, it} from 'vitest';
import * as ui from '../src/index.js';
import type {PageLinksData, Presentation} from '../src/index.js';

afterEach(cleanup);

const presentation = {} as Presentation;

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

function drawn(container: HTMLElement): {href: string | null; rel: string | null; text: string | null}[] {
  return [...container.querySelectorAll('a')].map((a) => ({href: a.getAttribute('href'), rel: a.getAttribute('rel'), text: a.textContent}));
}

describe('PageLinks', () => {
  it('draws each link with its href, rel="noopener" and its title as text', () => {
    const data: PageLinksData = {
      links: [
        {title: 'Notes <b>draft</b>', href: 'https://example.org/notes'},
        {title: 'Drawing', href: '../a%20b/c/index.html'},
      ],
    };
    const {container} = render(<ui.PageLinks data={data} presentation={presentation} />);
    expect(drawn(container)).toEqual([
      {href: 'https://example.org/notes', rel: 'noopener', text: 'Notes <b>draft</b>'},
      {href: '../a%20b/c/index.html', rel: 'noopener', text: 'Drawing'},
    ]);
    expect(container.querySelector('b')).toBeNull();
  });

  it('draws the links of every PageLinks tag of the committed pages', () => {
    const site = resolve(process.cwd(), '../../fixtures/expected/site');
    let tags = 0;
    for (const file of walk(site).filter((f) => f.includes('/pages/') && f.endsWith('.json'))) {
      const page = JSON.parse(readFileSync(file, 'utf8')) as {markdown: string; data: Record<string, PageLinksData>};
      for (const m of page.markdown.matchAll(/<PageLinks data=\{page\.data\["([^"]+)"\]\}/g)) {
        const data = page.data[m[1]];
        const {container} = render(<ui.PageLinks data={data} presentation={presentation} />);
        expect(drawn(container), `${file} ${m[1]}`).toEqual(data.links.map((l) => ({href: l.href, rel: 'noopener', text: l.title})));
        cleanup();
        tags += 1;
      }
    }
    expect(tags).toBeGreaterThan(2);
  });
});
