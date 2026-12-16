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
  node20) node_npm node:20-bookworm-slim ;; # oldest Node in "engines"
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

  # Bundlers: the default config fails on the .node files (expected, checked below); the two
  # supported setups (keep the package external, or copy the .node files) must work.
  bundlers)
    docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION node:22-slim -c '
      set -e; mkdir -p /tmp/app && cd /tmp/app && cp /smoke/smoke.mjs .
      npm init -y >/dev/null && npm pkg set type=module
      npm install -s --no-audit --no-fund "polycore-demo@$NPM_VERSION" esbuild@0.25 webpack@5 webpack-cli@6 node-loader@2
      if npx esbuild smoke.mjs --bundle --platform=node --format=esm --outfile=out/fail.mjs 2>/dev/null; then
        echo "expected esbuild without config to fail"; exit 1; fi
      npx esbuild smoke.mjs --bundle --platform=node --format=esm --external:polycore-demo --outfile=out/ext.mjs
      node out/ext.mjs
      npx esbuild smoke.mjs --bundle --platform=node --format=cjs --loader:.node=copy --out-extension:.js=.cjs --outdir=out/copy
      n=$(ls out/copy/*.node | wc -l); echo "esbuild copied $n .node files"; [ "$n" = 7 ]
      rm -rf node_modules/polycore-demo && node out/copy/smoke.cjs
      ' ;;
  *) echo "unknown scenario $scenario"; exit 2 ;;
esac
