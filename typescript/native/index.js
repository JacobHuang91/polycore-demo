// The Rust core (core/crates/tac-core-node), compiled into this package as one
// addon per platform: tac-core.<platform>.node, all in this folder. This file
// picks the addon for this platform and loads only that file. It never falls
// back to another package, so nothing outside this package can be loaded in
// its place. The SDK imports this file through the private `#native` path.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

const SUPPORTED_PLATFORMS = [
  'linux-x64 (glibc and musl)',
  'linux-arm64 (glibc and musl)',
  'darwin-arm64',
  'darwin-x64',
  'win32-x64',
];

function isMusl() {
  try {
    return readFileSync('/usr/bin/ldd', 'utf-8').includes('musl');
  } catch {
    // No ldd: ask Node which C library it runs on.
    const header = process.report?.getReport?.()?.header;
    return !header?.glibcVersionRuntime;
  }
}

function addonPlatform() {
  const { platform, arch } = process;
  if (platform === 'linux' && (arch === 'x64' || arch === 'arm64')) {
    return `linux-${arch}-${isMusl() ? 'musl' : 'gnu'}`;
  }
  if (platform === 'darwin' && (arch === 'x64' || arch === 'arm64')) {
    return `darwin-${arch}`;
  }
  if (platform === 'win32' && arch === 'x64') {
    return 'win32-x64-msvc';
  }
  return undefined;
}

function unsupported(cause) {
  return new Error(
    `twilio-agent-connect has no native core for ${process.platform}-${process.arch}. ` +
      `Supported platforms: ${SUPPORTED_PLATFORMS.join(', ')}.`,
    { cause },
  );
}

const platform = addonPlatform();
if (platform === undefined) {
  throw unsupported();
}

let binding;
try {
  binding = require(`./tac-core.${platform}.node`);
} catch (error) {
  throw new Error(
    `twilio-agent-connect could not load its native core (native/tac-core.${platform}.node).`,
    { cause: error },
  );
}

/** The loaded addon itself, for the test that checks every function is re-exported. */
export { binding as _addon };

export const {
  maskPhone,
  maskEmail,
  maskAddress,
  conversationRelayTwiml,
  mediaStreamsTwiml,
  resolveOutboundFrom,
  isUnconfiguredDialedNumber,
  buildMemoryPrompt,
  composeMemoryPrompt,
  profilePrompt,
  memoryPrompts,
  webhookUrl,
  websocketUrlAndParams,
  rawWebsocketUrl,
  websocketHost,
} = binding;
