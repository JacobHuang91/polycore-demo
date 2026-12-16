# Uses the rustup toolchain even when cargo/rustc are not on PATH.
export PATH := $(dir $(shell rustup which cargo)):$(PATH)
SCRATCH ?= /tmp/polycore-smoke

.PHONY: test test-core test-python test-ts build build-python build-ts smoke

test: test-core test-python test-ts

test-core:
	cd core && cargo test -p polycore

test-python:
	cd python && uv sync && uv run pytest -q

test-ts:
	cd typescript && npm ci && npm run build:native && npm run build && npm test

build: build-python build-ts

build-python:
	cd python && rm -rf dist && uv build

build-ts:
	cd typescript && npm run build:native && npm run build && mkdir -p ../dist-npm && npm pack --pack-destination ../dist-npm

# Installs the built packages (not the repo) into clean environments and runs smoke/.
smoke: build
	rm -rf $(SCRATCH) && mkdir -p $(SCRATCH)/node-app
	uv venv -q $(SCRATCH)/venv && uv pip install -q -p $(SCRATCH)/venv python/dist/*.whl
	$(SCRATCH)/venv/bin/python smoke/smoke.py
	cd $(SCRATCH)/node-app && npm init -y >/dev/null && npm pkg set type=module \
	  && npm install -s $(CURDIR)/dist-npm/polycore-demo-*.tgz && cp $(CURDIR)/smoke/smoke.mjs . && node smoke.mjs
