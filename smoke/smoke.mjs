// Installed-package smoke test: run from a project that has polycore-demo in node_modules.
import { createRequire } from "node:module";
import { coreVersion, greet, maskPhone } from "polycore-demo";

let pkgDir = "(bundled)";
try {
  pkgDir = createRequire(import.meta.url).resolve("polycore-demo").replace(/dist[\\/]index\.js$/, "");
} catch {} // bundled with the package inlined: nothing to resolve
const assert = (ok, msg) => { if (!ok) { console.error("FAIL", msg); process.exit(1); } };

assert(maskPhone("+15551112222") === "+1***2222", "maskPhone");
assert(greet("Ada").startsWith("Hello, Ada!"), "greet");
let threw = false;
try { greet(" "); } catch (e) { threw = String(e.message).includes("name must not be empty"); }
assert(threw, "greet(' ') should throw");
console.log(`OK node ${process.version} ${process.platform}-${process.arch}: core ${coreVersion()} from ${pkgDir}`);
