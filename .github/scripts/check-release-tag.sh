#!/usr/bin/env bash
# Check that the release tag is <package>@X.Y.Z and that X.Y.Z is the
# package's version. Run from the package's folder.
#
# usage: check-release-tag.sh <package> <python|node>
set -euo pipefail

package="$1"
kind="$2"
tag="${GITHUB_REF#refs/tags/}"

if [ "$tag" = "$GITHUB_REF" ]; then
  echo "::error::Not a tag or release run (GITHUB_REF=$GITHUB_REF)"
  exit 1
fi
if [[ ! "$tag" =~ ^${package}@[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "::error::Release tag must be ${package}@1.2.3 (got '$tag')"
  exit 1
fi
version="${tag#"${package}@"}"

case "$kind" in
  python) declared=$(python -c "import tomllib; print(tomllib.load(open('pyproject.toml', 'rb'))['project']['version'])") ;;
  node) declared=$(node -p "require('./package.json').version") ;;
  *) echo "::error::unknown kind '$kind'"; exit 1 ;;
esac

if [ "$version" != "$declared" ]; then
  echo "::error::Tag $tag does not match the package version $declared"
  exit 1
fi
echo "Releasing $package $version"
