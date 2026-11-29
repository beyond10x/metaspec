#!/bin/sh
# A slow check stub, for the time limit of `metaspec search`. When a marked value of the document
# (its last argument) is at its top, the last value of its vary list, it sleeps 10 seconds first,
# so a time limit of 1 second kills it. Then it answers as the stub of the pack whose verb it is
# given: `inspect` that of the harbor pack (stub-check-harbor.sh), any other that of the orchard
# pack (stub-check-orchard.sh).
#
#   stub-check-slow-harbor.sh <the arguments of the pack's stub>

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

for document in "$@"; do :; done

# One word per line, the keys with their colon; list dashes, brackets, braces, commas and quotes
# dropped. A marked place is `value:`, its value, `vary:`, then its values up to the next key.
at_top() {
  set -f
  # shellcheck disable=SC2046
  printf '%s\n' $(tr '\n[]{},' '      ' <"$document" | tr -d "'\"") | awk '
    $0 == "-" { next }
    in_vary && /:$/ { if (last == value) top = 1; in_vary = 0 }
    in_vary { last = $0; next }
    $0 == "value:" { getline value; next }
    $0 == "vary:" { in_vary = 1; last = ""; next }
    END { if (in_vary && last == value) top = 1; exit(top ? 0 : 1) }
  '
}

if [ -f "${document:-}" ] && at_top; then
  sleep 10
fi

case "${1:-}" in
inspect) exec sh "$here/stub-check-harbor.sh" "$@" ;;
*) exec sh "$here/stub-check-orchard.sh" "$@" ;;
esac
