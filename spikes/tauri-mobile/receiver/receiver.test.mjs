import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, describe, it } from 'node:test';

import { createReceiver, parseArgs, parsePosition, parseToken, readLog, summarize } from './receiver.mjs';

const position = (over = {}) => ({
  device: 'pixel', platform: 'android', seq: 1, lat: 6.5244, lon: 3.3792, accuracy: 5,
  fixTime: 1, sentAt: 2, battery: 80, ...over,
});

describe('parsePosition', () => {
  it('accepts a valid position', () => {
    const r = parsePosition(position());
    assert.equal(r.ok, true);
    assert.equal(r.value.kind, 'position');
    assert.equal(r.value.lat, 6.5244);
  });

  it('rejects missing or out-of-range fields', () => {
    assert.equal(parsePosition(null).ok, false);
    assert.equal(parsePosition(position({ device: '' })).ok, false);
    assert.equal(parsePosition(position({ platform: undefined })).ok, false);
    assert.equal(parsePosition(position({ lat: 91 })).ok, false);
    assert.equal(parsePosition(position({ lon: '3.3' })).ok, false);
    assert.equal(parsePosition(position({ seq: 'x' })).ok, false);
    assert.equal(parsePosition(position({ battery: 101 })).ok, false);
  });

  it('allows optional fields to be absent', () => {
    const r = parsePosition({ device: 'd', platform: 'ios', lat: 0, lon: 0 });
    assert.equal(r.ok, true);
  });
});

describe('parseToken', () => {
  it('accepts a token and rejects an empty one', () => {
    assert.equal(parseToken({ device: 'd', platform: 'ios', token: 'abc' }).ok, true);
    assert.equal(parseToken({ device: 'd', platform: 'ios', token: '' }).ok, false);
  });
});

describe('summarize', () => {
  const series = (gapsSeconds, start = Date.UTC(2026, 10, 29, 10)) => {
    let t = start;
    const out = [{ kind: 'position', device: 'pixel', receivedAt: new Date(t).toISOString(), battery: 90 }];
    for (const g of gapsSeconds) {
      t += g * 1000;
      out.push({ kind: 'position', device: 'pixel', receivedAt: new Date(t).toISOString(), battery: 85 });
    }
    return out;
  };

  it('passes 30 minutes of on-time positions', () => {
    const s = summarize(series(Array(180).fill(10)), { intervalSeconds: 10 });
    assert.equal(s.pass, true);
    assert.equal(s.positions, 181);
    assert.equal(s.durationMinutes, 30);
    assert.equal(s.medianGapSeconds, 10);
    assert.equal(s.gapsOutOfRange, 0);
    assert.equal(s.batteryStart, 90);
    assert.equal(s.batteryEnd, 85);
  });

  it('accepts gaps at the ±50% edges and fails beyond them', () => {
    assert.equal(summarize(series([...Array(179).fill(10), 15]), { intervalSeconds: 10 }).pass, true);
    const late = summarize(series([...Array(179).fill(10), 16]), { intervalSeconds: 10 });
    assert.equal(late.pass, false);
    assert.equal(late.gapsOutOfRange, 1);
    assert.equal(late.maxGapSeconds, 16);
  });

  it('fails a run shorter than 30 minutes', () => {
    assert.equal(summarize(series(Array(60).fill(10)), { intervalSeconds: 10 }).pass, false);
  });

  it('fails an empty log', () => {
    assert.equal(summarize([], { intervalSeconds: 10 }).pass, false);
  });

  it('ignores tokens and asks for a device when several are logged', () => {
    const records = [...series([10]), { kind: 'token', device: 'x', token: 't' },
      { kind: 'position', device: 'iphone', receivedAt: new Date().toISOString() }];
    assert.throws(() => summarize(records), /--device/);
    assert.equal(summarize(records, { device: 'pixel' }).positions, 2);
  });
});

describe('parseArgs', () => {
  it('reads positional and flag arguments', () => {
    assert.deepEqual(parseArgs(['summary', 'a.jsonl', '--interval', '15']), { _: ['summary', 'a.jsonl'], interval: '15' });
  });
  it('rejects a flag without a value', () => {
    assert.throws(() => parseArgs(['--port']), /needs a value/);
  });
});

describe('receiver server', () => {
  const dir = mkdtempSync(join(tmpdir(), 'spike-receiver-'));
  const logFile = join(dir, 'positions.jsonl');
  const lines = [];
  let clock = Date.UTC(2026, 10, 29, 10);
  const server = createReceiver({ logFile, now: () => new Date(clock), print: (l) => lines.push(l) });
  const ready = new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const url = async (path) => {
    await ready;
    return `http://127.0.0.1:${server.address().port}${path}`;
  };
  const post = async (path, body) =>
    fetch(await url(path), { method: 'POST', headers: { 'content-type': 'application/json' }, body });

  after(() => {
    server.close();
    rmSync(dir, { recursive: true, force: true });
  });

  it('answers health', async () => {
    const res = await fetch(await url('/health'));
    assert.equal(res.status, 200);
    assert.deepEqual(await res.json(), { status: 'ok' });
  });

  it('logs positions with a timestamp and the gap since the previous one', async () => {
    assert.equal((await post('/position', JSON.stringify(position({ seq: 1 })))).status, 200);
    clock += 10_000;
    assert.equal((await post('/position', JSON.stringify(position({ seq: 2 })))).status, 200);
    const records = readLog(readFileSync(logFile, 'utf8'));
    assert.equal(records.length, 2);
    assert.equal(records[1].receivedAt, '2026-11-29T10:00:10.000Z');
    assert.match(lines[0], /#1 .* first$/);
    assert.match(lines[1], /#2 .* gap 10\.0s$/);
  });

  it('logs push tokens', async () => {
    assert.equal((await post('/token', JSON.stringify({ device: 'pixel', platform: 'android', token: 'tok' }))).status, 200);
    assert.match(lines.at(-1), /push token: tok$/);
  });

  it('rejects invalid JSON, invalid positions, unknown paths and oversized bodies', async () => {
    assert.equal((await post('/position', '{')).status, 400);
    assert.equal((await post('/position', JSON.stringify(position({ lat: 200 })))).status, 400);
    assert.equal((await post('/other', '{}')).status, 404);
    assert.equal((await post('/position', JSON.stringify({ pad: 'x'.repeat(20_000) }))).status, 413);
    assert.equal(readLog(readFileSync(logFile, 'utf8')).length, 3);
  });
});
