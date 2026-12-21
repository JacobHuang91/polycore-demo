#!/usr/bin/env bash
# Installs polycore-demo from the public registries inside one container image and runs the
# smoke test there. Usage: smoke/compat.sh <scenario>   (env: PY_VERSION, NPM_VERSION)
# Runs on the host; needs docker. The image's architecture is the host's.
set -euo pipefail
scenario=$1
here=$(cd "$(dirname "$0")" && pwd)

py() { # <image> <python command>
  docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e PY_VERSION "$1" -c "
    set -e; $2 -m venv /tmp/v
    /tmp/v/bin/pip install -q --only-binary :all: polycore-demo==\$PY_VERSION
    cd / && /tmp/v/bin/python /smoke/smoke.py"
}

node_npm() { # <image>
  docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION "$1" -c '
    set -e; mkdir -p /tmp/app && cd /tmp/app && cp /smoke/smoke.mjs .
    npm init -y >/dev/null && npm pkg set type=module
    npm install -s --no-audit --no-fund "polycore-demo@$NPM_VERSION" && node smoke.mjs'
}

case $scenario in
  # Python versions and distros. abi3-py310 wheels must work on every CPython from 3.10 up.
  py310-bullseye) py python:3.10-slim-bullseye python ;; # glibc 2.31, oldest supported Python
  py314) py python:3.14-slim python ;;
  py-lambda) py public.ecr.aws/lambda/python:3.12 python3 ;; # AWS Lambda (Amazon Linux 2023)

  # Node versions and runtimes.
  node22) node_npm node:22.13-bookworm-slim ;; # oldest Node in "engines" (>=22.13)
  node24) node_npm node:24-slim ;;
  node-lambda) node_npm public.ecr.aws/lambda/nodejs:22 ;; # AWS Lambda (Amazon Linux 2023)
  bun)
    docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION oven/bun:1 -c '
      set -e; mkdir -p /tmp/app && cd /tmp/app && cp /smoke/smoke.mjs .
      echo "{\"type\":\"module\"}" > package.json
      bun add "polycore-demo@$NPM_VERSION" && bun smoke.mjs' ;;
  deno)
    docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION denoland/deno:latest -c '
      set -e; mkdir -p /tmp/app && cd /tmp/app && cp /smoke/smoke.mjs .
      echo "{\"type\":\"module\",\"dependencies\":{\"polycore-demo\":\"$NPM_VERSION\"}}" > package.json
      deno install --minimum-dependency-age=0 && deno run -A smoke.mjs' ;;

  # Bundlers: keeping the package external must work. The other setups are probes: each
  # prints PASS or FAIL with the error, and none fails the job.
  bundlers)
    docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION node:22-slim -c '
      set -e; mkdir -p /tmp/app && cd /tmp/app && cp /smoke/smoke.mjs .
      npm init -y >/dev/null && npm pkg set type=module
      npm install -s --no-audit --no-fund "polycore-demo@$NPM_VERSION" esbuild@0.25 webpack@5 webpack-cli@6 node-loader@2
      npx esbuild smoke.mjs --bundle --platform=node --format=esm --external:polycore-demo --outfile=out/ext.mjs
      node out/ext.mjs
      probe() { # <name> <command>
        if out=$(sh -c "$2" 2>&1); then echo "PROBE $1: PASS"; else echo "PROBE $1: FAIL"; fi
        echo "$out" | tail -n 12 | sed "s/^/  [$1] /"
      }
      probe esbuild-inline "npx esbuild smoke.mjs --bundle --platform=node --format=esm --outfile=out/inline/smoke.mjs --log-level=warning && node out/inline/smoke.mjs"
      probe esbuild-copy "npx esbuild smoke.mjs --bundle --platform=node --format=esm --loader:.node=copy --outdir=out/copy --log-level=warning && ls out/copy && node out/copy/smoke.mjs"
      cp /smoke/webpack.config.cjs .
      probe webpack-node-loader "npx webpack --config webpack.config.cjs --no-stats && ls out/webpack && node out/webpack/smoke.mjs"
      # Same bundles with polycore-demo removed from node_modules: does any still work on its own?
      rm -rf node_modules/polycore-demo
      probe esbuild-copy-standalone "node out/copy/smoke.mjs"
      probe webpack-standalone "node out/webpack/smoke.mjs"
      ' ;;
  *) echo "unknown scenario $scenario"; exit 2 ;;
esac
