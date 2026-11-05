import assert from 'node:assert/strict';
import { test } from 'node:test';

import { newerVersion } from '../../src/web/shared/version.js';

test('a later release tag is reported without its v', () => {
  // Then.
  assert.equal(newerVersion('v0.5.8', '0.5.7'), '0.5.8');
  assert.equal(newerVersion('v0.6.0', '0.5.12'), '0.6.0');
  assert.equal(newerVersion('v1.0.0', '0.9.9'), '1.0.0');
});

test('parts compare as numbers, not text', () => {
  // Then.
  assert.equal(newerVersion('v0.5.10', '0.5.9'), '0.5.10');
  assert.equal(newerVersion('v0.5.9', '0.5.10'), null);
});

test('the same or an older release is not reported', () => {
  // Then.
  assert.equal(newerVersion('v0.5.7', '0.5.7'), null);
  assert.equal(newerVersion('v0.4.2', '0.5.7'), null);
});

test('a missing or unexpected tag is not reported', () => {
  // Then.
  assert.equal(newerVersion(null, '0.5.7'), null);
  assert.equal(newerVersion('v0.6.0-rc.1', '0.5.7'), null);
  assert.equal(newerVersion('nightly', '0.5.7'), null);
});
