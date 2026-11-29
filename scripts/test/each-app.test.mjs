import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseSummary, plan, run } from '../each-app.mjs';

test('parseSummary groups module recipes and ignores root recipes', () => {
  const modules = parseSummary('build install lint api::build api::dev api::lint worker::test api::test\n');
  assert.deepEqual([...modules.keys()], ['api', 'worker']);
  assert.deepEqual([...modules.get('api')], ['build', 'dev', 'lint', 'test']);
  assert.deepEqual([...modules.get('worker')], ['test']);
});

test('parseSummary keeps nested module paths whole', () => {
  const modules = parseSummary('tools::bruno::check');
  assert.deepEqual([...modules.keys()], ['tools::bruno']);
});

test('plan runs a contract recipe in every module and reports modules without it', () => {
  const modules = parseSummary('api::test api::lint web::lint');
  assert.deepEqual(plan(modules, 'lint'), { run: ['api', 'web'], missing: [] });
  assert.deepEqual(plan(modules, 'test'), { run: ['api'], missing: ['web'] });
});

test('plan skips modules without an optional recipe', () => {
  const modules = parseSummary('api::test web::install');
  assert.deepEqual(plan(modules, 'install', { optional: true }), { run: ['web'], missing: [] });
});

test('run invokes just once per module and fails if any module fails', () => {
  const calls = [];
  const spawn = (cmd, args) => {
    calls.push([cmd, ...args]);
    if (args[0] === '--summary') return { status: 0, stdout: 'api::lint web::lint' };
    return { status: args[2] === 'web' ? 1 : 0 };
  };
  const log = [];
  const code = run({ just: 'just', justfile: 'justfile', recipe: 'lint', spawn, log: (m) => log.push(m) });
  assert.equal(code, 1);
  assert.deepEqual(calls.slice(1), [
    ['just', '--justfile', 'justfile', 'api', 'lint'],
    ['just', '--justfile', 'justfile', 'web', 'lint'],
  ]);
  assert.ok(log.some((m) => m.includes('web')), 'names the failed module');
});

test('run fails when a module lacks a contract recipe', () => {
  const spawn = (cmd, args) => (args[0] === '--summary' ? { status: 0, stdout: 'api::lint' } : { status: 0 });
  const log = [];
  assert.equal(run({ just: 'just', justfile: 'justfile', recipe: 'test', spawn, log: (m) => log.push(m) }), 1);
  assert.ok(log.some((m) => m.includes('api') && m.includes('test')));
});

test('run succeeds when an optional recipe exists nowhere', () => {
  const spawn = (cmd, args) => (args[0] === '--summary' ? { status: 0, stdout: 'api::lint' } : { status: 1 });
  assert.equal(run({ just: 'just', justfile: 'justfile', recipe: 'install', optional: true, spawn, log: () => {} }), 0);
});

test('run fails when just cannot list the recipes', () => {
  const spawn = () => ({ status: 1, stdout: '' });
  assert.equal(run({ just: 'just', justfile: 'justfile', recipe: 'lint', spawn, log: () => {} }), 1);
});
