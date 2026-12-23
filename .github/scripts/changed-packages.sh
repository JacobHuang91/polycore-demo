#!/usr/bin/env bash
# Print which packages a change touches, as key=value lines for $GITHUB_OUTPUT.
#
# usage: changed-packages.sh [BASE_SHA]
#
# Compares BASE_SHA with HEAD. With no BASE_SHA (workflow_dispatch),
# an all-zero one (a new branch) or one this clone doesn't have, every package
# counts as changed. So does any change to .github/workflows, scripts or actions.
# A change to core/ also checks both SDKs, which build the core from this commit.
set -euo pipefail

base="${1:-}"
core=false python=false typescript=false aws=false microsoft=false google=false
conformance=false
all=false

if [ -z "$base" ] || [[ "$base" =~ ^0+$ ]] || ! git cat-file -e "${base}^{commit}" 2>/dev/null; then
  all=true
  echo "No usable base commit; checking every package." >&2
else
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    echo "changed: $f" >&2
    case "$f" in
      .github/workflows/* | .github/scripts/* | .github/actions/*) all=true ;;
      core/*) core=true python=true typescript=true ;;
      conformance/*) conformance=true ;;
      python/*) python=true ;;
      typescript/*) typescript=true ;;
      partners/aws/*) aws=true ;;
      partners/microsoft/*) microsoft=true ;;
      partners/google/*) google=true ;;
    esac
  done < <(git diff --name-only "$base" HEAD)
fi

if [ "$all" = true ]; then
  core=true python=true typescript=true aws=true microsoft=true google=true
  conformance=true
fi
# Conformance runs both SDKs, so any change that rebuilds one runs it too.
if [ "$core" = true ] || [ "$python" = true ] || [ "$typescript" = true ]; then
  conformance=true
fi

echo "core=$core"
echo "python=$python"
echo "typescript=$typescript"
echo "aws=$aws"
echo "microsoft=$microsoft"
echo "google=$google"
echo "conformance=$conformance"
