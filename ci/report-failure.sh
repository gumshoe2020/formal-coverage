#!/usr/bin/env bash

build=false
if [[ $1 == --build ]]; then
    build=true
    shift
    reason='cargo build of formal-coverage failed; see build.log artifact'
else
    reason=$(grep '^coverage FAIL:' "$1" | tail -n 1)
    reason=${reason:-'coverage failed without a verdict line; see the last lines below and the coverage.log artifact'}
fi
escaped=${reason//'%'/'%25'}
escaped=${escaped//$'\r'/'%0D'}
escaped=${escaped//$'\n'/'%0A'}
printf '::error title=coverage::%s\n' "$escaped"
$build || printf '%s\n' "$reason"
while IFS= read -r line || [[ -n $line ]]; do
    if (( ${#line} > 400 )); then
        suffix=" … [truncated, ${#line} chars]"
        line="${line:0:400-${#suffix}}$suffix"
    fi
    printf '%s\n' "$line"
done < <(tail -n 40 "$1")
$build || printf '%s\n' "$reason"
if [[ -n ${2:-} ]] && printf '%s\n' "$reason" >> "$2"; then
    if [[ -n ${GITHUB_OUTPUT:-} ]]; then
        echo 'reason_written=true' >> "$GITHUB_OUTPUT"
    fi
fi
exit 0
