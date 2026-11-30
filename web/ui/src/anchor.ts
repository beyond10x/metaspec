/**
 * A view id as it stands in an HTML id or a fragment: each byte of its UTF-8 outside
 * `[A-Za-z0-9_/-]` is `~` and two lowercase hex digits (`~` is `~7e`), as metaspec's static page
 * writes it (`metaspec_layout::svg::view_key`). The key is injective and holds no whitespace; an
 * id made only of those characters keeps its text. Visible text keeps the raw id.
 */
export function viewKey(id: string): string {
  let out = '';
  for (const b of new TextEncoder().encode(id)) {
    const c = String.fromCharCode(b);
    out += /[A-Za-z0-9_/-]/.test(c) ? c : `~${b.toString(16).padStart(2, '0')}`;
  }
  return out;
}

/**
 * The id prefix of a view's drawing (D510): `v-` and its {@link viewKey} with `/` as `.`, which no
 * key holds, as metaspec's static page writes it (`metaspec_layout::svg::view_prefix`). It is a
 * function of the view id alone, so a scene draws the same ids whatever was mounted before it.
 */
export function viewPrefix(id: string): string {
  return `v-${viewKey(id).replace(/\//g, '.')}`;
}
