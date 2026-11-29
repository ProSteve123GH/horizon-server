#!/usr/bin/env bash
# Report whether graphics packages are reachable from a given root feature mode.
# Usage: scripts/audit_headless_graph.sh <engine|engine-headless>
# Writes a Markdown report to $GITHUB_STEP_SUMMARY when running in CI.
set -uo pipefail

log() { printf '[headless-audit] %s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 2; }

[ $# -eq 1 ] || die "usage: $0 <engine|engine-headless>"
mode="$1"
case "$mode" in
  engine|engine-headless) ;;
  *) die "unknown mode: $mode" ;;
esac

summary="${GITHUB_STEP_SUMMARY:-/dev/null}"
status=0
{
  echo "## Graphics dependency report: \`$mode\`"
  echo
  echo "Goal (HEADLESS.md): no \`wgpu\`/\`winit\`/\`naga\` in the shipped \`--features engine\` graph."
  echo
  for crate in wgpu winit naga; do
    if cargo tree --locked --features "$mode" -i "$crate" > "tree-$crate.txt" 2>&1; then
      echo "### FOUND: $crate"
      echo '```'
      cat "tree-$crate.txt"
      echo '```'
      echo
      status=1
      log "FOUND $crate in $mode graph"
    else
      echo "### absent: $crate"
      echo
      log "absent: $crate in $mode graph"
    fi
  done
} > "headless-report-$mode.txt"
cat "headless-report-$mode.txt"
cat "headless-report-$mode.txt" >> "$summary"

if [ "$status" -eq 0 ]; then
  log "no graphics packages found in $mode graph"
else
  log "graphics packages remain in $mode graph"
fi
exit "$status"
