#!/usr/bin/env bash
# Runs a command under /usr/bin/time -v and adds its duration and peak memory to the step summary.
# Usage: timed.sh "label" command [arguments]
label=$1
shift
report=$(mktemp)
status=0
/usr/bin/time -v -o "$report" "$@" || status=$?
cat "$report"
peak=$(awk '/Maximum resident set size/ { print $NF }' "$report")
wall=$(awk -F': ' '/Elapsed \(wall clock\)/ { print $NF }' "$report")
echo "- $label: $wall, peak memory $((${peak:-0} / 1024)) MB" >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
exit "$status"
