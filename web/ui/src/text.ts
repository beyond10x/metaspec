/**
 * Text widths as metaspec's layout estimates them (`text::width` and `text::fit` of
 * crates/metaspec-layout/src/text.rs), so the docs site cuts a label as the static page does
 * (D326). fixtures/text/fit.json holds the cases both must draw alike.
 */

/** The width of one character in em, by its class. */
function em(c: string): number {
  switch (c) {
    case 'i':
    case 'j':
    case 'l':
    case '.':
    case ',':
    case "'":
    case ':':
    case ';':
    case '|':
    case '!':
    case ' ':
    case 'I':
      return 0.3;
    case 'f':
    case 't':
    case 'r':
    case '(':
    case ')':
    case '[':
    case ']':
    case '-':
      return 0.4;
    case 'm':
    case 'w':
    case 'M':
    case 'W':
    case '…':
    case '—':
      return 0.88;
    case '_':
      return 0.55;
  }
  if (c >= 'A' && c <= 'Z') return 0.7;
  if (c >= '0' && c <= '9') return 0.6;
  return 0.58;
}

/** Estimated width in pixels of `s` in a sans-serif face of `size` pixels. */
export function width(s: string, size: number, bold: boolean): number {
  let sum = 0;
  for (const c of s) sum += em(c);
  return sum * size * (bold ? 1.07 : 1);
}

/**
 * `s` as it fits in `room` pixels: whole when it fits (to a hundredth of a pixel), else its
 * longest beginning that fits with `…` after it, or `…` alone.
 */
export function fit(s: string, room: number, size: number, bold: boolean): string {
  if (width(s, size, bold) <= room + 0.01) return s;
  let cut = '';
  for (const c of s) {
    if (width(`${cut}${c}…`, size, bold) > room + 0.01) break;
    cut += c;
  }
  return `${cut.trimEnd()}…`;
}

/** The width of the mark of finding `n`, as metaspec's layout draws it. */
export function markWidth(n: number): number {
  return width(`!${n}`, 10, true) + 10;
}

/** What the title of a finding's mark says after its subject: nothing when gated, else its outcome (D639), else "(not gated)". */
export function markNote(gate: boolean, outcome?: 'unknown' | 'excepted'): string {
  if (gate) return '';
  return outcome ? ` (${outcome})` : ' (not gated)';
}
