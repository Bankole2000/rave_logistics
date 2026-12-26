#!/usr/bin/env node
// Runs one recipe in every app and package module of the root justfile (ADR-001), so
// `just test` covers every app without listing them: a new app only adds its `mod` line.
//
//   node scripts/each-app.mjs --just <just executable> --justfile <root justfile> <recipe> [--optional]
//
// Every module must have the contract recipes (dev, test, lint, typecheck, build); a module
// without the recipe fails the run. With --optional (used by `install`), such modules are
// skipped. Every module runs even after one fails, so one run reports them all.
import { spawnSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

/** Maps each module path to its recipes, from `just --summary` ("build api::test api::lint"). */
export function parseSummary(summary) {
  const modules = new Map();
  for (const name of summary.split(/\s+/).filter(Boolean)) {
    const at = name.lastIndexOf('::');
    if (at < 0) continue;
    const module = name.slice(0, at);
    if (!modules.has(module)) modules.set(module, new Set());
    modules.get(module).add(name.slice(at + 2));
  }
  return modules;
}

/** Which modules run the recipe, and which lack it although it is required. */
export function plan(modules, recipe, { optional = false } = {}) {
  const result = { run: [], missing: [] };
  for (const [module, recipes] of modules) {
    if (recipes.has(recipe)) result.run.push(module);
    else if (!optional) result.missing.push(module);
  }
  return result;
}

export function run({ just, justfile, recipe, optional = false, spawn = spawnSync, log = console.error }) {
  const listed = spawn(just, ['--summary', '--justfile', justfile], { encoding: 'utf8' });
  if (listed.status !== 0) {
    log(`each-app: \`${just} --summary\` failed; is just 1.31 or later installed?`);
    return 1;
  }
  const { run: modules, missing } = plan(parseSummary(listed.stdout ?? ''), recipe, { optional });
  for (const module of missing) log(`each-app: ${module} has no \`${recipe}\` recipe (ADR-001 recipe contract)`);

  const failed = [];
  for (const module of modules) {
    log(`\n== just ${module} ${recipe}`);
    const result = spawn(just, ['--justfile', justfile, module, recipe], { stdio: 'inherit' });
    if (result.status !== 0) failed.push(module);
  }
  if (failed.length) log(`\neach-app: \`${recipe}\` failed in ${failed.join(', ')}`);
  return failed.length || missing.length ? 1 : 0;
}

function parseArgs(argv) {
  const args = { just: 'just', justfile: 'justfile', optional: false };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--just') args.just = argv[++i];
    else if (arg === '--justfile') args.justfile = argv[++i];
    else if (arg === '--optional') args.optional = true;
    else if (!arg.startsWith('-') && !args.recipe) args.recipe = arg;
    else throw new Error(`unknown argument ${JSON.stringify(arg)}`);
  }
  if (!args.recipe) throw new Error('usage: each-app.mjs [--just <path>] [--justfile <path>] <recipe> [--optional]');
  return args;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  let args;
  try {
    args = parseArgs(process.argv.slice(2));
  } catch (err) {
    console.error(`each-app: ${err.message}`);
    process.exit(2);
  }
  process.exit(run(args));
}
