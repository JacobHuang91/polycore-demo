# polycore-demo

A small monorepo that copies the layout planned for TAC: one Rust core, compiled into a Python SDK
and a TypeScript SDK, each released on its own. It exists to try the whole build and publish
workflow (PyPI, npm, several platforms) before TAC moves to it.

```
core/                      Rust workspace
  crates/polycore/           the logic (no I/O)
  crates/polycore-py/        Python binding (PyO3), built by python/
  crates/polycore-node/      Node binding (napi-rs), built by typescript/
  tests/fixtures/            shared cases every language runs
python/                    polycore-demo on PyPI, import polycore (maturin build backend)
typescript/                polycore-demo on npm, one package with every platform's addon in native/
smoke/                     tests that run against an installed package, not the repo
```

- No core package is published: each SDK compiles the core into its own package.
- `python/` builds an abi3 wheel (one wheel per platform covers Python 3.10+). The sdist carries
  `core/`, so `pip install` from source works with a Rust toolchain.
- `typescript/` ships all platform addons in one npm package; the napi-rs loader in
  `native/index.cjs` picks `./polycore.<platform>.node`.

## Commands

```bash
make test     # Rust, Python and TypeScript tests
make build    # wheel + sdist in python/dist, npm tarball in dist-npm/
make smoke    # install the built packages in clean environments and run smoke/
```

Needs rustup, uv and Node 20+.
