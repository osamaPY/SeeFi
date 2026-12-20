#!/bin/sh
# Fail when an ELF binary needs a glibc symbol newer than the ceiling.
# Usage: check-glibc-ceiling.sh 2.35 path/to/seefi [more-binaries]
set -eu

if [ "$#" -lt 2 ]; then
    printf 'usage: %s MAJOR.MINOR binary [binary...]\n' "$0" >&2
    exit 2
fi

ceiling="$1"
shift

if ! command -v objdump >/dev/null 2>&1; then
    printf 'error: objdump is required to read glibc symbol versions\n' >&2
    exit 1
fi

status=0
for bin in "$@"; do
    symbols="$(objdump -T "$bin")" || {
        printf 'error: objdump failed for %s\n' "$bin" >&2
        exit 1
    }
    if ! printf '%s\n' "$symbols" | awk -v ceiling="$ceiling" -v bin="$bin" '
        function newer(ver,    i, n, av, bv, parts, cap) {
            n = split(ver, parts, ".")
            split(ceiling, cap, ".")
            for (i = 1; i <= n || i <= 3; i++) {
                av = parts[i] + 0
                bv = cap[i] + 0
                if (av > bv) return 1
                if (av < bv) return 0
                if (i >= n && i >= 2) return 0
            }
            return 0
        }
        {
            line = $0
            while (match(line, /GLIBC_[0-9]+(\.[0-9]+)+/)) {
                ver = substr(line, RSTART + 6, RLENGTH - 6)
                seen[ver] = 1
                if (newer(ver)) {
                    printf "error: %s requires GLIBC_%s, newer than %s\n", bin, ver, ceiling > "/dev/stderr"
                    bad = 1
                }
                line = substr(line, RSTART + RLENGTH)
            }
        }
        END {
            count = 0
            for (ver in seen) count++
            if (count == 0) {
                printf "%s: no versioned glibc symbols\n", bin
            } else {
                printf "%s: glibc symbols are within %s\n", bin, ceiling
            }
            if (bad) exit 1
        }
    '; then
        status=1
    fi
done

exit "$status"
