// Runs conformance.test.ts against the TypeScript SDK at TAC_TS_SDK (a
// checkout, after `npm ci` and `npm run build:native`), imported from source.
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const sdk = path.resolve(
  process.env.TAC_TS_SDK ?? path.join(here, "../../typescript"),
);

// A plain object: this folder has no node_modules of its own to import vitest from.
export default {
  root: here,
  test: {
    globals: true,
    environment: "node",
    include: ["conformance.test.ts"],
  },
  resolve: {
    alias: {
      "twilio-agent-connect": path.join(sdk, "src/index.ts"),
      "@twilio/tac-core": path.join(sdk, "packages/core/src/index.ts"),
      "@twilio/tac-tools": path.join(sdk, "packages/tools/src/index.ts"),
      "@twilio/tac-server": path.join(sdk, "packages/server/src/index.ts"),
      // The harness's own imports, from the SDK's node_modules.
      twilio: path.join(sdk, "node_modules/twilio"),
    },
  },
};
