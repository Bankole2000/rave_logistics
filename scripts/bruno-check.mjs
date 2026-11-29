#!/usr/bin/env node
// Checks that a Bruno collection matches an OpenAPI document (ROADMAP.md, M0 checklist): every
// operation has a request, and every request points at an operation that exists.
//
//   node scripts/bruno-check.mjs --spec packages/api-contract/openapi.json --collection tools/bruno/api
//
// Requests are matched by method and path. A path parameter (`{user_id}` in the spec) matches
// any variable or value in that segment of the request URL (`{{staffUserId}}`); the query
// string and the `{{baseUrl}}` prefix are ignored.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { pathToFileURL } from 'node:url';

const METHODS = ['get', 'post', 'put', 'patch', 'delete', 'head', 'options'];

/** The method and URL of a .bru request file, or null for other .bru files (environments, collection). */
export function parseBru(text) {
  const block = text.replace(/\r/g, '').match(new RegExp(`^(${METHODS.join('|')})\\s*\\{([\\s\\S]*?)^\\}`, 'm'));
  if (!block) return null;
  const url = block[2].match(/^\s*url:\s*(.+?)\s*$/m)?.[1];
  return url ? { method: block[1].toUpperCase(), url } : null;
}

/** `/v1/staff/{{id}}/x?y=1` from `{{baseUrl}}/v1/staff/{{id}}/x?y=1`, as path segments. */
export function requestSegments(url) {
  const path = url.replace(/^\{\{\s*baseUrl\s*\}\}/, '').replace(/^https?:\/\/[^/]+/, '').split(/[?#]/)[0];
  return path.split('/').filter(Boolean);
}

/** Every operation in an OpenAPI document: [{ method, path }]. */
export function specOperations(spec) {
  const ops = [];
  for (const [path, item] of Object.entries(spec.paths ?? {})) {
    for (const method of METHODS) if (item[method]) ops.push({ method: method.toUpperCase(), path });
  }
  return ops;
}

const isParam = (seg) => /^\{[^{}]+\}$/.test(seg);
const isVar = (seg) => /\{\{[^}]+\}\}/.test(seg);

/** Whether a request (method, URL segments) is the given operation. */
export function matches(op, req) {
  if (op.method !== req.method) return false;
  const want = op.path.split('/').filter(Boolean);
  const got = requestSegments(req.url);
  return want.length === got.length && want.every((seg, i) => isParam(seg) || seg === got[i] || (isVar(got[i]) && isParam(seg)));
}

/**
 * Compares the operations with the requests ([{ method, url, file }]).
 * @returns {{ missing: {method,path}[], unknown: {method,url,file}[] }}
 */
export function compare(ops, requests) {
  return {
    missing: ops.filter((op) => !requests.some((req) => matches(op, req))),
    unknown: requests.filter((req) => !ops.some((op) => matches(op, req))),
  };
}

/** Every request in a collection folder, read from its .bru files. */
export function readCollection(dir) {
  const out = [];
  const walk = (d) => {
    for (const name of readdirSync(d).sort()) {
      const p = join(d, name);
      if (statSync(p).isDirectory()) { if (name !== 'environments' && name !== 'node_modules') walk(p); continue; }
      if (!name.endsWith('.bru')) continue;
      const req = parseBru(readFileSync(p, 'utf8'));
      if (req) out.push({ ...req, file: relative(dir, p) });
    }
  };
  walk(dir);
  return out;
}

function main(argv) {
  const args = { spec: 'packages/api-contract/openapi.json', collection: 'tools/bruno/api' };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--spec') args.spec = argv[++i];
    else if (argv[i] === '--collection') args.collection = argv[++i];
    else { console.error(`bruno-check: unknown argument ${JSON.stringify(argv[i])}`); return 2; }
  }
  const ops = specOperations(JSON.parse(readFileSync(args.spec, 'utf8')));
  const requests = readCollection(args.collection);
  const { missing, unknown } = compare(ops, requests);
  for (const op of missing) console.error(`bruno-check: no request for ${op.method} ${op.path} in ${args.collection}`);
  for (const req of unknown) console.error(`bruno-check: ${req.file} (${req.method} ${req.url}) matches no operation in ${args.spec}`);
  if (missing.length || unknown.length) return 1;
  console.log(`bruno-check: ${requests.length} requests cover the ${ops.length} operations in ${args.spec}`);
  return 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) process.exit(main(process.argv.slice(2)));
