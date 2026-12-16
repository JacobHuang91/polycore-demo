# polycore-demo (TypeScript)

Demo SDK whose logic lives in a shared Rust core. Install with `npm install polycore-demo`.

- npm: https://www.npmjs.com/package/polycore-demo
- Source: https://github.com/JacobHuang91/polycore-demo

```ts
import { greet, maskPhone } from "polycore-demo";

maskPhone("+15551112222"); // "+1***2222"
greet("Ada");
```

One package carries the native addon for Linux (glibc and musl, x64 and arm64), macOS (x64 and
arm64) and Windows x64; the matching one loads at import.

## Bundlers

The package loads a native `.node` file, so a bundler needs one of these:

- Keep it external: `esbuild --external:polycore-demo`, webpack `externals`, Next.js `serverExternalPackages: ["polycore-demo"]`.
- Copy the `.node` files: `esbuild --loader:.node=copy`, or webpack with `node-loader`.

Edge runtimes that cannot load native addons (Cloudflare Workers, Vercel Edge) are not supported.
