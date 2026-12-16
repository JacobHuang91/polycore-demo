# polycore-demo

A small monorepo that copies the layout planned for TAC: one Rust core, compiled into a Python SDK
and a TypeScript SDK, each released on its own. It exists to try the whole build and publish
workflow (PyPI, npm, several platforms) before TAC moves to it.

| SDK | Package | Install |
|---|---|---|
| Python | [polycore-demo on PyPI](https://pypi.org/project/polycore-demo/) | `pip install polycore-demo` |
| TypeScript | [polycore-demo on npm](https://www.npmjs.com/package/polycore-demo) | `npm install polycore-demo` |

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

## Releasing

Each SDK is released on its own by publishing a GitHub release with its tag:

| Tag | Workflow | Publishes |
|---|---|---|
| `polycore-demo-python@X.Y.Z` | `release-python.yml` | wheels for 7 platforms + sdist to PyPI |
| `polycore-demo-typescript@X.Y.Z` | `release-typescript.yml` | one npm package with all 7 addons |

Both build every platform, install the built package on each platform and run `smoke/`, then publish
with trusted publishing (OIDC). Run either workflow by hand (Actions → Run workflow) to build and test
without publishing. The tag's version must match `python/pyproject.toml` or `typescript/package.json`.

npm trusted publishing needs the package to exist, so the first npm release uses a short-lived
`NPM_TOKEN` secret; after it, set the trusted publisher on npmjs.com and delete the secret.

## Verified from the public registries

`verify-published.yml` (run by hand after a release) installs a released version from the public PyPI
and npm registries, not from build artifacts, into a clean project on each platform, then runs
`smoke/`: it checks the installed package is the one loaded, calls the core, checks a core error
reaches the language as `ValueError` / `Error`, and prints which native file loaded.

| Platform | PyPI `polycore-demo==0.1.0` | npm `polycore-demo@0.1.0` |
|---|---|---|
| Linux x64 (glibc) | ✅ | ✅ |
| Linux arm64 (glibc) | ✅ | ✅ |
| Linux x64 (musl, Alpine) | ✅ | ✅ |
| Linux arm64 (musl, Alpine) | ✅ | ✅ |
| macOS arm64 | ✅ | ✅ |
| macOS x64 | ✅ | ✅ |
| Windows x64 | ✅ | ✅ |

Run: [verify-published, 2026-12-16](https://github.com/JacobHuang91/polycore-demo/actions/runs/49858130991)
(Python 3.12, Node 22). The smoke test is a few calls, not the full test suites; those run on the
source in CI.
