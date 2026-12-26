#!/usr/bin/env node
// Local receiver for the Tauri mobile spike (TASK-005). Node built-ins only.
//
//   node receiver.mjs [--port 18090] [--host 0.0.0.0] [--log positions.jsonl] [--interval 10]
//   node receiver.mjs summary positions.jsonl [--interval 10] [--device <name>]
//
// POST /position  {device, platform, seq, lat, lon, accuracy, fixTime, sentAt, battery}
// POST /token     {device, platform, token}
// GET  /health
// Each accepted request is appended to the log file as one JSON line with
// receivedAt (ISO time) added, and printed to the console.

import { appendFileSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { pathToFileURL } from 'node:url';

export const DEFAULT_PORT = 18090;
export const DEFAULT_INTERVAL_SECONDS = 10;
export const TOLERANCE = 0.5; // ±50% (TASK-005 acceptance criteria)
export const TEST_MINUTES = 30;
const MAX_BODY_BYTES = 16 * 1024;

const isNumber = (v) => typeof v === 'number' && Number.isFinite(v);
const isText = (v) => typeof v === 'string' && v.length > 0 && v.length <= 200;

// Returns { ok: true, value } or { ok: false, error }.
export function parsePosition(body) {
  if (!body || typeof body !== 'object') return { ok: false, error: 'body must be a JSON object' };
  const { device, platform, seq, lat, lon, accuracy, fixTime, sentAt, battery } = body;
  if (!isText(device)) return { ok: false, error: 'device is required' };
  if (!isText(platform)) return { ok: false, error: 'platform is required' };
  if (!isNumber(lat) || lat < -90 || lat > 90) return { ok: false, error: 'lat must be between -90 and 90' };
  if (!isNumber(lon) || lon < -180 || lon > 180) return { ok: false, error: 'lon must be between -180 and 180' };
  for (const [name, v] of Object.entries({ seq, accuracy, fixTime, sentAt })) {
    if (v !== undefined && v !== null && !isNumber(v)) return { ok: false, error: `${name} must be a number` };
  }
  if (battery !== undefined && battery !== null && (!isNumber(battery) || battery < 0 || battery > 100)) {
    return { ok: false, error: 'battery must be a percentage' };
  }
  return {
    ok: true,
    value: { kind: 'position', device, platform, seq, lat, lon, accuracy, fixTime, sentAt, battery },
  };
}

export function parseToken(body) {
  if (!body || typeof body !== 'object') return { ok: false, error: 'body must be a JSON object' };
  const { device, platform, token } = body;
  if (!isText(device)) return { ok: false, error: 'device is required' };
  if (!isText(platform)) return { ok: false, error: 'platform is required' };
  if (typeof token !== 'string' || token.length === 0 || token.length > 4096) {
    return { ok: false, error: 'token is required' };
  }
  return { ok: true, value: { kind: 'token', device, platform, token } };
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on('data', (c) => {
      size += c.length;
      if (size > MAX_BODY_BYTES) {
        // Stop collecting but drain the rest, so the 413 still reaches the client.
        req.removeAllListeners('data');
        req.resume();
        reject(Object.assign(new Error('body too large'), { status: 413 }));
      } else chunks.push(c);
    });
    req.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
    req.on('error', reject);
  });
}

export function formatLine(record, gapSeconds) {
  if (record.kind === 'token') {
    return `${record.receivedAt} ${record.device} (${record.platform}) push token: ${record.token}`;
  }
  const acc = isNumber(record.accuracy) ? ` ±${Math.round(record.accuracy)}m` : '';
  const bat = isNumber(record.battery) ? ` battery ${record.battery}%` : '';
  const gap = gapSeconds === undefined ? 'first' : `gap ${gapSeconds.toFixed(1)}s`;
  return `${record.receivedAt} ${record.device} (${record.platform}) #${record.seq ?? '?'} ` +
    `${record.lat.toFixed(5)},${record.lon.toFixed(5)}${acc}${bat} ${gap}`;
}

// options: { logFile?, now?: () => Date, print?: (line) => void }
export function createReceiver(options = {}) {
  const now = options.now ?? (() => new Date());
  const print = options.print ?? ((line) => console.log(line));
  const lastSeen = new Map();

  const send = (res, status, body) => {
    res.writeHead(status, { 'content-type': 'application/json' });
    res.end(JSON.stringify(body));
  };

  return createServer(async (req, res) => {
    try {
      if (req.method === 'GET' && req.url === '/health') return send(res, 200, { status: 'ok' });
      if (req.method !== 'POST' || (req.url !== '/position' && req.url !== '/token')) {
        return send(res, 404, { error: 'not found' });
      }
      let body;
      try {
        body = JSON.parse(await readBody(req));
      } catch (e) {
        return send(res, e.status ?? 400, { error: e.status ? e.message : 'invalid JSON' });
      }
      const parsed = req.url === '/position' ? parsePosition(body) : parseToken(body);
      if (!parsed.ok) return send(res, 400, { error: parsed.error });

      const at = now();
      const record = { receivedAt: at.toISOString(), ...parsed.value };
      let gap;
      if (record.kind === 'position') {
        const prev = lastSeen.get(record.device);
        if (prev !== undefined) gap = (at.getTime() - prev) / 1000;
        lastSeen.set(record.device, at.getTime());
      }
      if (options.logFile) appendFileSync(options.logFile, JSON.stringify(record) + '\n');
      print(formatLine(record, gap));
      return send(res, 200, { ok: true });
    } catch (e) {
      return send(res, 500, { error: String(e?.message ?? e) });
    }
  });
}

export function readLog(text) {
  return text
    .split(/\r?\n/)
    .filter((l) => l.trim())
    .map((l) => JSON.parse(l));
}

const median = (xs) => {
  if (xs.length === 0) return undefined;
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};

// Summarises one device's positions against the acceptance criteria: every gap
// between arrivals within ±50% of the interval, for at least 30 minutes.
export function summarize(records, { intervalSeconds = DEFAULT_INTERVAL_SECONDS, device } = {}) {
  const positions = records.filter((r) => r.kind === 'position' && (!device || r.device === device));
  const devices = [...new Set(positions.map((r) => r.device))];
  if (!device && devices.length > 1) {
    throw new Error(`the log has several devices (${devices.join(', ')}); pass --device`);
  }
  const times = positions.map((r) => Date.parse(r.receivedAt)).sort((a, b) => a - b);
  const gaps = times.slice(1).map((t, i) => (t - times[i]) / 1000);
  const low = intervalSeconds * (1 - TOLERANCE);
  const high = intervalSeconds * (1 + TOLERANCE);
  const outOfRange = gaps.filter((g) => g < low || g > high);
  const durationMinutes = times.length > 1 ? (times.at(-1) - times[0]) / 60000 : 0;
  const batteries = positions.map((r) => r.battery).filter(isNumber);
  return {
    device: device ?? devices[0],
    intervalSeconds,
    allowedGapSeconds: [low, high],
    positions: positions.length,
    firstAt: times.length ? new Date(times[0]).toISOString() : undefined,
    lastAt: times.length ? new Date(times.at(-1)).toISOString() : undefined,
    durationMinutes: Math.round(durationMinutes * 10) / 10,
    medianGapSeconds: median(gaps),
    minGapSeconds: gaps.length ? Math.min(...gaps) : undefined,
    maxGapSeconds: gaps.length ? Math.max(...gaps) : undefined,
    gapsOutOfRange: outOfRange.length,
    batteryStart: batteries[0],
    batteryEnd: batteries.at(-1),
    pass: durationMinutes >= TEST_MINUTES && gaps.length > 0 && outOfRange.length === 0,
  };
}

export function parseArgs(argv) {
  const args = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) {
      const key = a.slice(2);
      const value = argv[i + 1];
      if (value === undefined || value.startsWith('--')) throw new Error(`${a} needs a value`);
      args[key] = value;
      i++;
    } else args._.push(a);
  }
  return args;
}

function positiveNumber(value, name, fallback) {
  if (value === undefined) return fallback;
  const n = Number(value);
  if (!Number.isFinite(n) || n <= 0) throw new Error(`${name} must be a positive number`);
  return n;
}

function main(argv) {
  const args = parseArgs(argv);
  const interval = positiveNumber(
    args.interval ?? process.env.LOCATION_INTERVAL_SECONDS,
    '--interval',
    DEFAULT_INTERVAL_SECONDS,
  );
  if (args._[0] === 'summary') {
    const file = args._[1];
    if (!file) throw new Error('usage: node receiver.mjs summary <log.jsonl> [--interval N] [--device NAME]');
    const result = summarize(readLog(readFileSync(file, 'utf8')), { intervalSeconds: interval, device: args.device });
    console.log(JSON.stringify(result, null, 2));
    process.exitCode = result.pass ? 0 : 1;
    return;
  }
  const port = positiveNumber(args.port, '--port', DEFAULT_PORT);
  const host = args.host ?? '0.0.0.0';
  const logFile = args.log ?? 'positions.jsonl';
  createReceiver({ logFile }).listen(port, host, () => {
    console.log(`receiver listening on http://${host}:${port}, logging to ${logFile} (interval ${interval}s)`);
  });
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  try {
    main(process.argv.slice(2));
  } catch (e) {
    console.error(e.message);
    process.exitCode = 2;
  }
}
