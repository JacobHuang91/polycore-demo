// Bundler probe entry: only the package's native loader, none of the SDK's other dependencies.
import * as core from "./node_modules/polycore-demo/native/index.js";
const got = core.maskPhone("+14155551234");
if (got !== "+1***1234") { console.error("FAIL maskPhone ->", got); process.exit(1); }
console.log("maskPhone ok");
