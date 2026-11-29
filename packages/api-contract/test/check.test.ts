// The out-of-date check (`just api-contract check`): passes for the committed openapi.json and
// fails for a changed spec that wasn't regenerated. Runs the real openapi-typescript CLI.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(import.meta.dirname, '..');
const cli = join(root, 'node_modules', 'openapi-typescript', 'bin', 'cli.js');

function check(spec: string) {
  return spawnSync(process.execPath, [cli, spec, '-o', 'src/schema.ts', '--check'], {
    cwd: root,
    encoding: 'utf8',
  });
}

// Each run starts the CLI, which takes a few seconds.
describe('generated types check', { timeout: 60_000 }, () => {
  it('passes when src/schema.ts matches openapi.json', () => {
    const result = check('openapi.json');
    expect(result.status, result.stderr).toBe(0);
  });

  it('fails when openapi.json changed without regenerating', () => {
    const spec = JSON.parse(readFileSync(join(root, 'openapi.json'), 'utf8'));
    spec.components.schemas.Health.properties.uptime_seconds = { type: 'integer' };
    const dir = mkdtempSync(join(tmpdir(), 'api-contract-'));
    try {
      const changed = join(dir, 'openapi.json');
      writeFileSync(changed, JSON.stringify(spec));
      const result = check(changed);
      expect(result.status).toBe(1);
      expect(result.stdout + result.stderr).toContain('Generated types are not up-to-date');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
