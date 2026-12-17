#!/usr/bin/env bash
# Check that the release tag is <tag-prefix>@X.Y.Z (a prerelease suffix such as
# -rc.1 for npm or rc1 for PEP 440 is allowed) and that X.Y.Z is the
# package's version. Run from the package's folder.
#
# usage: check-release-tag.sh <tag-prefix> <python|node>
# e.g. twilio-agent-connect-python python (the PyPI package is twilio-agent-connect)
set -euo pipefail

package="$1" # the tag prefix
kind="$2"
tag="${GITHUB_REF#refs/tags/}"

if [ "$tag" = "$GITHUB_REF" ]; then
  echo "::error::Not a tag or release run (GITHUB_REF=$GITHUB_REF)"
  exit 1
fi
if [[ ! "$tag" =~ ^${package}@[0-9]+\.[0-9]+\.[0-9]+([-.]?[0-9A-Za-z.]+)?$ ]]; then
  echo "::error::Release tag must be ${package}@1.2.3 (got '$tag')"
  exit 1
fi
version="${tag#"${package}@"}"

case "$kind" in
  python) declared=$(python3 -c "import tomllib; print(tomllib.load(open('pyproject.toml', 'rb'))['project']['version'])") ;;
  node) declared=$(node -p "require('./package.json').version") ;;
  *) echo "::error::unknown kind '$kind'"; exit 1 ;;
esac

if [ "$version" != "$declared" ]; then
  echo "::error::Tag $tag does not match the package version $declared"
  exit 1
fi
echo "Releasing $package $version"
