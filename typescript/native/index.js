// The Rust core (core/crates/tac-core-node), compiled into this package as one
// addon per platform: tac-core.<platform>.node. binding.cjs is the loader
// napi-rs generates (`npm run build:native`); it picks the addon for this
// platform. The SDK imports this file through the private `#native` path.
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

const SUPPORTED_PLATFORMS = [
  'linux-x64 (glibc and musl)',
  'linux-arm64 (glibc and musl)',
  'darwin-arm64',
  'darwin-x64',
  'win32-x64',
];

let binding;
try {
  binding = require('./binding.cjs');
} catch (error) {
  // napi-rs's own message points at an npm optional-dependency bug that
  // doesn't apply here: every addon ships inside this package.
  throw new Error(
    `twilio-agent-connect has no native core for ${process.platform}-${process.arch}. ` +
      `Supported platforms: ${SUPPORTED_PLATFORMS.join(', ')}.`,
    { cause: error },
  );
}

export const { maskPhone, maskEmail, maskAddress } = binding;
