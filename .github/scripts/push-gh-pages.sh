#!/usr/bin/env bash
# Commit to the gh-pages branch and push, retrying when another docs job
# pushed first. Every package publishes to the same branch, and GitHub's
# concurrency groups keep at most one waiting job (a third one cancels the
# second), so concurrent publishes take turns here instead.
#
# usage: push-gh-pages.sh copy <src-dir> <dest-dir> <message>
#          Copy src-dir's files into dest-dir on gh-pages, keeping the files
#          already there (older versions).
#        push-gh-pages.sh run <command...>
#          Run a command that commits to the local gh-pages branch (mike
#          deploy without --push), then push it.
# Run from inside the repository; needs a checkout with push access.
set -euo pipefail

mode="$1"; shift
attempts=6

git config user.name "github-actions[bot]"
git config user.email "github-actions[bot]@users.noreply.github.com"

for i in $(seq 1 "$attempts"); do
  # Start from the branch as it is now on the remote.
  if git ls-remote --exit-code --heads origin gh-pages >/dev/null; then
    git fetch --quiet origin +gh-pages:gh-pages +gh-pages:refs/remotes/origin/gh-pages
  fi

  case "$mode" in
    copy)
      src="$(cd "$1" && pwd)"; dest="$2"; message="$3"
      wt="$(mktemp -d)"
      if git show-ref --quiet refs/heads/gh-pages; then
        git worktree add --quiet "$wt" gh-pages
      else
        git worktree add --quiet --orphan -b gh-pages "$wt"
      fi
      mkdir -p "$wt/$dest"
      cp -R "$src/." "$wt/$dest/"
      touch "$wt/.nojekyll"
      git -C "$wt" add -A
      if git -C "$wt" diff --cached --quiet; then
        echo "Nothing to publish."
        git worktree remove --force "$wt"
        exit 0
      fi
      git -C "$wt" commit --quiet -m "$message"
      git worktree remove --force "$wt"
      ;;
    run)
      "$@"
      ;;
    *) echo "::error::unknown mode '$mode'"; exit 1 ;;
  esac

  if git push --quiet origin gh-pages; then
    echo "Pushed gh-pages (attempt $i)."
    exit 0
  fi
  echo "gh-pages moved while publishing; retrying ($i/$attempts)."
  sleep $((i * 5 + RANDOM % 10))
done

echo "::error::Could not push gh-pages after $attempts attempts"
exit 1
