#!/usr/bin/env bash
# Usage: scripts/fetch-input.sh <day>   (e.g. 1 or 01)
# Needs AOC_SESSION (the "session" cookie from adventofcode.com) in the
# environment or in ~/.env.private. Saves to inputs/<day>.txt.
set -euo pipefail

day=$((10#${1:?usage: fetch-input.sh <day>}))
year=2026
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/inputs/$(printf '%02d' "$day").txt"

if [[ -z "${AOC_SESSION:-}" && -f "$HOME/.env.private" ]]; then
  AOC_SESSION="$(grep -E '^(export )?AOC_SESSION=' "$HOME/.env.private" | tail -1 | sed -E 's/^(export )?AOC_SESSION=//; s/^"//; s/"$//')"
fi
: "${AOC_SESSION:?set AOC_SESSION (env or ~/.env.private) to your adventofcode.com session cookie}"

if [[ -s "$out" ]]; then
  echo "already have $out"
  exit 0
fi

mkdir -p "$(dirname "$out")"
curl -fsS --cookie "session=$AOC_SESSION" \
  -A "aoc-2026 input fetcher (curl)" \
  "https://adventofcode.com/$year/day/$day/input" -o "$out"
echo "saved $out ($(wc -l < "$out" | tr -d ' ') lines)"
