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

  # Bundlers: keeping the package external must work. The rest are probes that print PASS or
  # FAIL with the error and never fail the job: the whole SDK, then only its native loader
  # (smoke/native-entry.mjs), for this version and for 0.3.0-rc.1 (napi-rs's generated loader).
  bundlers)
    docker run --rm --entrypoint sh -v "$here:/smoke:ro" -e NPM_VERSION node:22-slim -c '
      set -e
      setup() { # <dir> <version>
        mkdir -p "$1" && cd "$1" && cp /smoke/smoke.mjs /smoke/native-entry.mjs /smoke/webpack.config.cjs . && mkdir -p e/sdk e/loader && cp smoke.mjs e/sdk/app.mjs && sed "s#\\./node_modules#../../node_modules#" native-entry.mjs > e/loader/app.mjs
        npm init -y >/dev/null && npm pkg set type=module
        npm install -s --no-audit --no-fund "polycore-demo@$2" esbuild@0.25 webpack@5 webpack-cli@6 node-loader@2
      }
      probe() { # <name> <command>
        if out=$(sh -c "$2" 2>&1); then echo "PROBE $1: PASS"; else echo "PROBE $1: FAIL"; fi
        echo "$out" | grep -iE "error|cannot find|not supported|maskPhone|ok|[.]node" | grep -v "^\s*at " | awk "length < 300" | head -n 6 | sed "s/^/  [$1] /"
      }
      bundles() { # <label> <entry>
        probe "$1 esbuild-inline" "npx esbuild $2 --bundle --platform=node --format=esm --outfile=out/$1-inline/app.mjs --log-level=error && node out/$1-inline/app.mjs"
        probe "$1 esbuild-copy" "npx esbuild $2 --bundle --platform=node --format=esm --loader:.node=copy --outdir=out/$1-copy --out-extension:.js=.mjs --log-level=error && ls out/$1-copy | tr \"\\n\" \" \" && node out/$1-copy/app.mjs"
        probe "$1 webpack-node-loader" "ENTRY=./$2 OUT=out/$1-webpack npx webpack --config webpack.config.cjs --no-stats && ls out/$1-webpack | tr \"\\n\" \" \" && node out/$1-webpack/app.mjs"
      }
      setup /tmp/app "$NPM_VERSION"
      npx esbuild smoke.mjs --bundle --platform=node --format=esm --external:polycore-demo --outfile=out/ext.mjs
      node out/ext.mjs
      bundles "sdk-$NPM_VERSION" e/sdk/app.mjs
      bundles "loader-$NPM_VERSION" e/loader/app.mjs
      setup /tmp/old 0.3.0-rc.1
      bundles "loader-0.3.0-rc.1" e/loader/app.mjs
      ' ;;
  *) echo "unknown scenario $scenario"; exit 2 ;;
esac
