import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseBru, specOperations, compare, readCollection } from '../bruno-check.mjs';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

const bru = (method, url) => `meta {\n  name: x\n  type: http\n  seq: 1\n}\n\n${method} {\n  url: ${url}\n  body: none\n  auth: none\n}\n`;
const spec = {
  paths: {
    '/health': { get: {} },
    '/v1/staff/{user_id}/suspension': { post: {}, delete: {} },
  },
};
const req = (method, url, file = 'x.bru') => ({ ...parseBru(bru(method, url)), file });

test('parseBru reads the method and URL, and ignores other .bru files', () => {
  assert.deepEqual(parseBru(bru('post', '{{baseUrl}}/v1/auth/codes')), { method: 'POST', url: '{{baseUrl}}/v1/auth/codes' });
  assert.equal(parseBru('vars {\n  baseUrl: http://x\n}\n'), null);
});

test('a collection that covers every operation passes, with variables in path parameters', () => {
  const requests = [
    req('get', '{{baseUrl}}/health'),
    req('post', '{{baseUrl}}/v1/staff/{{staffUserId}}/suspension'),
    req('delete', '{{baseUrl}}/v1/staff/{{staffUserId}}/suspension?reason=x'),
  ];
  assert.deepEqual(compare(specOperations(spec), requests), { missing: [], unknown: [] });
});

test('an operation without a request is reported', () => {
  const { missing } = compare(specOperations(spec), [req('get', '{{baseUrl}}/health'), req('post', '{{baseUrl}}/v1/staff/{{id}}/suspension')]);
  assert.deepEqual(missing, [{ method: 'DELETE', path: '/v1/staff/{user_id}/suspension' }]);
});

test('a request for a path that does not exist, or with the wrong method, is reported', () => {
  const { unknown } = compare(specOperations(spec), [
    req('get', '{{baseUrl}}/health'),
    req('post', '{{baseUrl}}/v1/staff/{{id}}/suspension'),
    req('delete', '{{baseUrl}}/v1/staff/{{id}}/suspension'),
    req('get', '{{baseUrl}}/v1/nope', 'nope.bru'),
    req('put', '{{baseUrl}}/health', 'put-health.bru'),
  ]);
  assert.deepEqual(unknown.map((r) => r.file), ['nope.bru', 'put-health.bru']);
});

test('the committed collection matches the committed api contract', () => {
  const ops = specOperations(JSON.parse(readFileSync(join(root, 'packages/api-contract/openapi.json'), 'utf8')));
  const requests = readCollection(join(root, 'tools/bruno/api'));
  assert.deepEqual(compare(ops, requests), { missing: [], unknown: [] });
});
