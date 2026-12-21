// Installed-package smoke test for the Phase 2 Rust core: run from a project
// that has polycore-demo in node_modules.
import { existsSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { TAC, maskAddress, maskEmail, maskPhone } from "polycore-demo";

const assert = (ok, msg) => { if (!ok) { console.error("FAIL", msg); process.exit(1); } };

let nativeDir = "(bundled)";
try {
  const entry = createRequire(import.meta.url).resolve("polycore-demo");
  nativeDir = join(dirname(entry), "..", "native");
} catch {} // bundled with the package inlined: nothing to resolve
if (nativeDir !== "(bundled)" && existsSync(nativeDir)) {
  const addons = readdirSync(nativeDir).filter(f => f.endsWith(".node"));
  assert(addons.length === 7, `expected 7 addons, found ${addons.length}: ${addons}`);
  assert(!existsSync(join(nativeDir, "binding.cjs")), "package still ships napi-rs's generated loader");
}
assert(typeof TAC === "function", "TAC export");
assert(maskPhone("+14155551234") === "+1***1234", "maskPhone");
assert(maskEmail("alice@example.com") === "a***@example.com", "maskEmail");
assert(maskAddress("123 Main St, Springfield") === "12***ield", "maskAddress");
console.log(`OK ${process.versions.bun ? "bun" : process.versions.deno ? "deno" : "node"} ${process.version} ${process.platform}-${process.arch}: core from ${nativeDir}`);
