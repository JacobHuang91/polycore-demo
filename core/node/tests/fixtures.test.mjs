// Run the shared fixtures through the Node binding.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const core = require('../index.js');
const fixtures = JSON.parse(
  readFileSync(new URL('../../fixtures/redaction.json', import.meta.url), 'utf8'),
);

for (const c of fixtures.redact_twiml_parameters) {
  test(`redactTwimlParameters: ${c.name}`, () => {
    assert.equal(core.redactTwimlParameters(c.input), c.expected);
  });
}

test('MASK', () => {
  assert.equal(core.MASK, '***');
});

test('rejects a non-string', () => {
  assert.throws(() => core.redactTwimlParameters(undefined));
});
