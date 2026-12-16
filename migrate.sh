#!/usr/bin/env bash
# Build the twilio-agent-connect monorepo from the five existing repos, keeping
# every commit, author and tag.
#
# usage: migrate.sh <workdir> [ci-commit-source-repo]
#
#   <workdir>  empty or missing folder; the monorepo ends up in <workdir>/twilio-agent-connect
#   [ci-commit-source-repo]  optional: a repo (path or URL) whose tac-monorepo branch carries the root
#              .github/ commits (the CI rehearsal); they are cherry-picked on top.
#
# Layout:  python/  typescript/  partners/{aws,microsoft,google}/
# Tags:    v1.2.3 in twilio-agent-connect-<r>  ->  twilio-agent-connect-<r>@1.2.3
#
# Needs only git (no git-filter-repo). Reads the public repos over https and
# pushes nothing.
set -euo pipefail

work="${1:?usage: migrate.sh <workdir> [ci-source]}"
ci_source="${2:-}"
mkdir -p "$work/src" "$work/tags"
work="$(cd "$work" && pwd)"

repos="python typescript aws microsoft google"
folder() { case "$1" in python | typescript) echo "$1" ;; *) echo "partners/$1" ;; esac; }

for r in $repos; do
  dir="$work/src/$r"
  f="$(folder "$r")"
  echo "== $r -> $f/"
  rm -rf "$dir"
  git clone -q "https://github.com/twilio/twilio-agent-connect-$r.git" "$dir"
  git -C "$dir" checkout -q main

  # 1. Record each tag's commit by a key that survives the rewrite
  #    (author date, committer date, author email, subject). Rewriting keeps
  #    all four; only the tree, and so the hash, changes.
  : > "$work/tags/$r"
  for t in $(git -C "$dir" tag -l); do
    key=$(git -C "$dir" log -1 --format='%at|%ct|%ae|%s' "$t^{commit}")
    printf '%s\t%s\n' "$t" "$key" >> "$work/tags/$r"
  done
  git -C "$dir" tag -l | xargs -r git -C "$dir" tag -d >/dev/null

  # 2. Move every commit's files under the package folder.
  FOLDER="$f" FILTER_BRANCH_SQUELCH_WARNING=1 git -C "$dir" filter-branch -f --index-filter \
    'git ls-files -s | sed "s#\t\"*#&$FOLDER/#" | GIT_INDEX_FILE=$GIT_INDEX_FILE.new git update-index --index-info && if [ -f "$GIT_INDEX_FILE.new" ]; then mv "$GIT_INDEX_FILE.new" "$GIT_INDEX_FILE"; fi' \
    -- main >/dev/null
  rm -rf "$dir/.git/refs/original"
done

# 3. Merge the five histories under one empty root commit.
mono="$work/twilio-agent-connect"
rm -rf "$mono"
git init -q -b main "$mono"
git -C "$mono" commit -q --allow-empty -m "Start the twilio-agent-connect monorepo"
for r in $repos; do
  git -C "$mono" fetch -q "$work/src/$r" main
  git -C "$mono" merge -q --allow-unrelated-histories --no-edit \
    -m "Merge twilio-agent-connect-$r history" FETCH_HEAD
done

# 4. Recreate the tags on the rewritten commits, under their new names.
for r in $repos; do
  parent=$(git -C "$mono" log --format=%H -1 --merges --grep="^Merge twilio-agent-connect-$r history\$")
  side=$(git -C "$mono" rev-parse "$parent^2")
  git -C "$mono" log --format='%H	%at|%ct|%ae|%s' "$side" > "$work/tags/$r.rewritten"
  while IFS=$'\t' read -r t key; do
    matches=$(awk -F'\t' -v k="$key" '$2 == k {print $1}' "$work/tags/$r.rewritten")
    if [ "$(printf '%s\n' "$matches" | grep -c .)" != 1 ]; then
      echo "!! $r tag $t: expected one matching commit, found: ${matches:-none}" >&2
      exit 1
    fi
    git -C "$mono" tag "twilio-agent-connect-$r@${t#v}" "$matches"
  done < "$work/tags/$r"
done

merged=$(git -C "$mono" rev-parse HEAD)

# 5. Optional: the root CI commits from the rehearsal.
if [ -n "$ci_source" ]; then
  git -C "$mono" fetch -q "$ci_source" tac-monorepo
  base=$(git -C "$mono" log --format=%H -1 --grep='^Merge twilio-agent-connect-google history$' FETCH_HEAD)
  git -C "$mono" cherry-pick "$base..FETCH_HEAD" >/dev/null
fi

# 6. Verify against the originals: each package folder at the last merge
#    equals the repo's main, and each renamed tag's folder equals the old tag.
fail=0
for r in $repos; do
  f="$(folder "$r")"
  url="https://github.com/twilio/twilio-agent-connect-$r.git"
  git -C "$mono" fetch -q --no-tags "$url" "+refs/heads/main:refs/orig/$r/main" "+refs/tags/*:refs/orig/$r/tags/*"
  [ "$(git -C "$mono" rev-parse "refs/orig/$r/main^{tree}")" = "$(git -C "$mono" rev-parse "$merged:$f")" ] \
    || { echo "!! $r: main differs" >&2; fail=1; }
  for ref in $(git -C "$mono" for-each-ref --format='%(refname)' "refs/orig/$r/tags/"); do
    t="${ref##*/}"
    [ "$(git -C "$mono" rev-parse "$ref^{tree}")" = "$(git -C "$mono" rev-parse "twilio-agent-connect-$r@${t#v}:$f")" ] \
      || { echo "!! $r: tag $t differs" >&2; fail=1; }
  done
done
git -C "$mono" for-each-ref --format='%(refname)' refs/orig | xargs -n1 git -C "$mono" update-ref -d
echo "commits: $(git -C "$mono" rev-list --count main)  tags: $(git -C "$mono" tag | wc -l | tr -d ' ')"
[ "$fail" = 0 ] && echo "OK: every package folder and tag matches its original repo"
exit "$fail"
