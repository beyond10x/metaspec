// Adversary of story:scene-nested-interactive (D594, acceptance 5): the committed static pages of
// `metaspec render` whose drawings changed from role img to role group have no serious or critical
// axe-core violation inside a drawing. The docs site does not load these pages, so the UX lane
// does not check them otherwise.
import AxeBuilder from '@axe-core/playwright';
import {expect, test} from '@playwright/test';
import {readdirSync, statSync} from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';

const expected = path.resolve(__dirname, '../../../fixtures/expected');
const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'];
const serious = (v: {impact?: string | null}) => v.impact === 'serious' || v.impact === 'critical';

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = path.join(dir, n);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

for (const pack of ['harbor', 'orchard']) {
  test(`static pages of ${pack}: no serious axe violation inside a drawing`, async ({page}) => {
    const pages = walk(path.join(expected, pack, 'pages')).filter((f) => f.endsWith('.html')).sort();
    expect(pages.length).toBeGreaterThan(0);
    const found: string[] = [];
    let groups = 0;
    for (const file of pages) {
      await page.goto(pathToFileURL(file).href);
      groups += await page.locator('svg.scene[role="group"]').count();
      if ((await page.locator('svg.scene').count()) === 0) continue;
      const r = await new AxeBuilder({page}).include('svg.scene').withTags(tags).options({resultTypes: ['violations']}).setLegacyMode().analyze();
      for (const v of r.violations.filter(serious)) found.push(`${path.relative(expected, file)}: ${v.id}: ${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(', ')}`);
    }
    expect(groups).toBeGreaterThan(0);
    expect(found).toEqual([]);
  });
}
