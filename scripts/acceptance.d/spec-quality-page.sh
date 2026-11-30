# spec-quality-page: the rows of the quality page with both reports, sourced by
# scripts/acceptance.sh after kpi-quality-catalogue-shape.sh, whose reports
# $work/quality/<pack>/kpis.json it reads (it uses row, $metaspec, $work, $root, $org and
# $agentic, and the trust file of the run that acceptance.sh exports as XDG_STATE_HOME). The
# specification report is written here, with the ess on PATH, to
# $work/quality/<pack>/page-spec.json: this file is sourced before spec-quality-static.sh (name
# order), whose spec.json does not exist yet.
#
# For harbor, orchard, orgspec and agenticspec:
#
#   quality:spec-page            `metaspec render --quality <kpis.json> --quality <spec.json>`
#                                exits 0 and writes quality.html.
#   quality:spec-page-sections   the sections of the page, in page order, are kpi_catalogue then
#                                specification, one each.
#   quality:spec-page-kpis       the measures of the KPI section (one row `id="measure-<id>"`
#                                each) are the measurements of the KPI report, every one and no
#                                other.
#   quality:spec-page-spec       the measures of the specification section are the measurements
#                                of the specification report, every one and no other.
#   quality:spec-page-catalogue  the measures of the specification section are the rows of
#                                kpis/catalogue.yaml of measure specification (read with yq).
#   quality:spec-page-readings   each row of both sections shows the reading of its report: the
#                                value, or a gap.
#
# The pages are $work/quality/<pack>/spec-pages/. The golden pages of the fixture packs are
# rendered from the recorded reports fixtures/quality-reports/<pack>/{kpis,spec}.json by the tests
# (crates/metaspec/tests/main.rs, which names the commands that write them again).

# sp_rows <page> <question>: the measures of the rows of one section, sorted, on one line
sp_rows() {
  awk -v q="$2" '
    index($0, "<section id=\"question-" q "\"") == 1 { on = 1 }
    on && index($0, "</section>") == 1 { on = 0 }
    on' "$1" | sed -n 's/^<tr id="measure-\([^"]*\)">.*/\1/p' | sort | tr '\n' ' '
}

# sp_readings <page>: "<measure> <reading>" per row, the reading the value or "gap", sorted
sp_readings() {
  sed -n \
    -e 's/^<tr id="measure-\([^"]*\)"><td><code>[^<]*<\/code><\/td><td><span class="badge note">gap<\/span>.*/\1 gap/p' \
    -e 's/^<tr id="measure-\([^"]*\)"><td><code>[^<]*<\/code><\/td><td>\([^<]*\)<\/td>.*/\1 \2/p' "$1" | sort
}

# quality_spec_page <name> <dir> <name|manifest-file>
quality_spec_page() {
  sp_name=$1 sp_dir=$2
  case "$3" in
    */*) set -- --manifest "$3" ;;
    *) set -- "$3" ;;
  esac
  sp_kpis=$work/quality/$sp_name/kpis.json
  sp_spec=$work/quality/$sp_name/page-spec.json
  sp_out=$work/quality/$sp_name/spec-pages
  mkdir -p "$work/quality/$sp_name"
  if [ -s "$sp_kpis" ] \
    && "$metaspec" quality spec "$@" --pack "$sp_dir" --json > "$sp_spec" 2> "$sp_spec.log" \
    && "$metaspec" render "$@" --pack "$sp_dir" --out "$sp_out" --quality "$sp_kpis" --quality "$sp_spec" > "$sp_out.log" 2>&1 \
    && [ -f "$sp_out/quality.html" ]; then
    sp_ok=1
  else
    sp_ok=0
    echo "acceptance: metaspec render --quality (both reports) $sp_name failed:" >&2
    for sp_log in "$sp_spec.log" "$sp_out.log"; do
      [ -f "$sp_log" ] && cat "$sp_log" >&2
    done
  fi
  row "$sp_name" quality:spec-page "$sp_ok" 1 "metaspec render --quality kpis --quality spec: exit 0, quality.html"
  [ "$sp_ok" = 1 ] || return 0
  sp_page=$sp_out/quality.html

  sp_sections=$(sed -n 's/^<section id="question-\([^"]*\)".*/\1/p' "$sp_page" | tr '\n' ' ')
  if [ "$sp_sections" = "kpi_catalogue specification " ]; then sp_same=1; else
    sp_same=0
    echo "acceptance: sections of the quality page of $sp_name: [$sp_sections]" >&2
  fi
  row "$sp_name" quality:spec-page-sections "$sp_same" 1 "sections of quality.html: kpi_catalogue, specification"

  sp_rows_kpis=$(sp_rows "$sp_page" kpi_catalogue)
  sp_want=$(jq -r '.measurements[].measure' "$sp_kpis" | sort | tr '\n' ' ')
  if [ -n "$sp_want" ] && [ "$sp_rows_kpis" = "$sp_want" ]; then sp_same=1; else
    sp_same=0
    echo "acceptance: KPI section of $sp_name: page [$sp_rows_kpis], report [$sp_want]" >&2
  fi
  row "$sp_name" quality:spec-page-kpis "$sp_same" 1 "rows of the KPI section = measurements of quality kpis --json"

  sp_rows_spec=$(sp_rows "$sp_page" specification)
  sp_want=$(jq -r '.measurements[].measure' "$sp_spec" | sort | tr '\n' ' ')
  if [ -n "$sp_want" ] && [ "$sp_rows_spec" = "$sp_want" ]; then sp_same=1; else
    sp_same=0
    echo "acceptance: specification section of $sp_name: page [$sp_rows_spec], report [$sp_want]" >&2
  fi
  row "$sp_name" quality:spec-page-spec "$sp_same" 1 "rows of the specification section = measurements of quality spec --json"

  sp_want=$(yq -r '.kpis[] | select(.measure == "specification") | .id' "$root/kpis/catalogue.yaml" | sort | tr '\n' ' ')
  if [ -n "$sp_want" ] && [ "$sp_rows_spec" = "$sp_want" ]; then sp_same=1; else
    sp_same=0
    echo "acceptance: specification section of $sp_name: page [$sp_rows_spec], catalogue [$sp_want]" >&2
  fi
  row "$sp_name" quality:spec-page-catalogue "$sp_same" 1 "rows of the specification section = the catalogue's specification rows"

  sp_got=$(sp_readings "$sp_page")
  sp_want=$(jq -r '.measurements[] | "\(.measure) \(if .reading.kind == "value" then .reading.value else "gap" end)"' "$sp_kpis" "$sp_spec" | sort)
  if [ -n "$sp_want" ] && [ "$sp_got" = "$sp_want" ]; then sp_same=1; else
    sp_same=0
    echo "acceptance: readings of the quality page of $sp_name:" >&2
    printf '%s\n' "$sp_got" > "$sp_out.readings.page"
    printf '%s\n' "$sp_want" > "$sp_out.readings.reports"
    diff "$sp_out.readings.page" "$sp_out.readings.reports" >&2 || true
  fi
  row "$sp_name" quality:spec-page-readings "$sp_same" 1 "the reading of each row = the value or gap of its report"
}

for sp_file in "$root"/fixtures/manifests/*.yaml; do
  quality_spec_page "$(basename "$sp_file" .yaml)" "$root/fixtures/packs/$(basename "$sp_file" .yaml)" "$sp_file"
done
quality_spec_page orgspec "$org" orgspec
quality_spec_page agenticspec "$agentic" agenticspec
