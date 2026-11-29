---
format: aep.planning-md/3
id: review-result:pbf-scope-pass-2
kind: review-result
status: active
title: aep:plan-critic-scope, pass 2, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
Pass 2 on `story:part-block-field` (revision 8, parent `epic:cloudspec-pack`, revision 5) finds nothing blocking. Every outcome the epic promises for it is claimed, and I found nothing drafted beyond them. Nothing was written or moved.

## Pass-1 findings

1. **Epic had no bullet for the field list (blocker): resolved.**
   - `.engineering/planning/epic/cloudspec-pack.md:43-47` now has the bullet. It says a part's block word is read from the first field `blocks.field` lists that the part has, for example `[block, kind]`, D70.
   - The same bullet says `packs/cloudspec.yaml` maps cloudspec's kind words to blocks through `blocks.aliases`, and that metaspec reads no pack format file. It cites `story:part-block-field` and D72.
   - The story's `decomposes` edge to the epic and its `blocks.field` scope now match that bullet.
2. **The `format.json` drift row (warning): resolved.** The epic bullet names that row as the guard (`cloudspec-pack.md:45-47`, D72). The story records it as D72 (`part-block-field.md:154`) and defines it as `field:aliases_follow_format` (`:299`). It is now a promised outcome, not an addition.
3. **Mapping or list values passed over (warning): resolved.** The story records it as the coordinator's D73 (`part-block-field.md:115`). Two tests pin it, at `:251` and `:253`.

## Scope against the epic

- **Epic bullet, read from `block` or `kind`:** claimed by `blocks.field`, one name or an ordered list, defaulting to `[block]`. A first-listed-wins rule is stated and tested.
- **Epic bullet, kind words to blocks:** claimed by `field: [block, kind]` and the seven new aliases in `packs/cloudspec.yaml`. The rows `field:declared`, `field:pack_check`, `field:aliased_on_page` and `field:kept_on_page` cover it.
- **Epic bullet, no pack format file read:** claimed by the "Should metaspec read `format.json`? No" paragraph. D72 and the `jq` row are the guard.
- **Nothing beyond the epic:**
  - The default-path baselines (`words.txt`, `graphs/`) back the "pack that doesn't write it keeps its bytes" claim.
  - Schema, `Blocks`, `Part.fields` handling and inheritance are all needed to deliver the field.
  - The `design/metaspec.md` and `spec/domains/packs.yaml` entries are prose and models for the same field.
  - Format-2 `[kind]`, a list merge, field paths, multi-word parts, `$defs/marker` and `kpis` are all excluded under "Not in this story".
- **Reading of "has":** the epic says "that the part has". The story says "has and reads as one word". The story narrows only through D73, which it records, so this is a nit and not a defect.
- **Out of my lane:** I did not judge the dependency edges or the D71 order. Those belong to the design and parallel-safety critics. Whether the deferred format-2 row is acceptable belongs to the acceptance critic.

`approve`

```findings
[]
```
