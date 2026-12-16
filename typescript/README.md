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
