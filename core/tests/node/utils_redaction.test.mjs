// Runs core/tests/fixtures/utils/redaction.json through the Node binding, as
// the TypeScript SDK loads it (typescript/native, the `#native` path).
// Run from typescript/: node --test ../core/tests/node/*.test.mjs
// TAC_NATIVE=<dir> runs it against another native/ folder, such as the one in
// an installed package (the release workflow does this on each platform).
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

const nativeDir = process.env.TAC_NATIVE
  ? pathToFileURL(`${resolve(process.env.TAC_NATIVE)}/`)
  : new URL('../../../typescript/native/', import.meta.url);
const core = await import(new URL('index.js', nativeDir).href);

const fixtures = JSON.parse(
  readFileSync(new URL('../fixtures/utils/redaction.json', import.meta.url), 'utf8'),
);

const toCamel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

for (const { fn, input, expected } of fixtures) {
  test(`${fn}(${JSON.stringify(input)})`, () => {
    assert.equal(core[toCamel(fn)](input), expected);
  });
}

test('a missing argument masks fully', () => {
  assert.equal(core.maskPhone(), '***');
  assert.equal(core.maskEmail(undefined), '***');
  assert.equal(core.maskAddress(null), '***');
});

test('a non-string argument throws', () => {
  // napi-rs throws a plain Error with code StringExpected (Python: TypeError).
  assert.throws(() => core.maskPhone(14155551234), { code: 'StringExpected' });
});

test('native/index.js exports every addon function', () => {
  const { _addon: addon, ...exports } = core;
  const functions = Object.keys(addon).filter(k => typeof addon[k] === 'function');
  assert.deepEqual(Object.keys(exports).sort(), functions.sort());
});

test('native/ ships no generated loader', () => {
  // napi-rs's loader falls back to per-platform package names we don't own.
  assert.equal(existsSync(new URL('binding.cjs', nativeDir)), false);
});
