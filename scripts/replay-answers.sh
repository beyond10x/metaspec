#!/bin/sh
# replay-answers.sh: answer as a known pack's tool answered, from its recorded answers.
#
#   sh scripts/replay-answers.sh <answers-dir> [<arg> ...] <document>
#
# <answers-dir> is a directory of recorded answers, fixtures/answers/<pack>/<class>/ (written by
# scripts/record-answers.sh). The case is the file name of <document> without .yaml or .yml; the
# script prints <answers-dir>/<case>.stdout.json byte for byte and exits with the code in
# <case>.exit. That file is the tool's stdout as it printed it; when record-answers.sh was given
# a filter (`--filter <jq program>`), the filter is the only change to it. The arguments between the directory and the document (the adapter's args) are
# ignored. A test sets `[sh, <this script>, <answers-dir>]` as `tool.run` of a copy of
# packs/<pack>.yaml, so metaspec runs it as it runs the pack's tool, and no tool of a pack runs.
#
# Exit: the recorded code. Exit 2 with a line on stderr and nothing on stdout: bad usage, no
# recorded answer of the case, or an exit file that holds no number.

set -eu

usage() {
  echo "usage: sh scripts/replay-answers.sh <answers-dir> [<arg> ...] <document>" >&2
  exit 2
}

[ $# -ge 2 ] || usage
dir=$1
[ -d "$dir" ] || { echo "replay-answers: no directory $dir" >&2; exit 2; }
shift $(($# - 1))
name=$(basename -- "$1")
case "$name" in
  *.yaml) case=${name%.yaml} ;;
  *.yml) case=${name%.yml} ;;
  *) case=$name ;;
esac
answer=$dir/$case.stdout.json
exit_file=$dir/$case.exit
if [ ! -f "$answer" ] || [ ! -f "$exit_file" ]; then
  echo "replay-answers: no recorded answer of $case in $dir" >&2
  exit 2
fi
code=$(tr -d ' \t\r\n' < "$exit_file")
case "$code" in
  '' | *[!0-9]*)
    echo "replay-answers: $exit_file holds no exit code" >&2
    exit 2
    ;;
esac
cat "$answer"
exit "$code"
