// TASK-005 spike UI. The tracking itself runs in native code (tauri-plugin-tracker), so it
// keeps going while this webview is paused in the background.
import { invoke } from '@tauri-apps/api/core';
import { registerForPushNotifications, requestPermission } from '@choochmeque/tauri-plugin-notifications-api';

const DEFAULT_INTERVAL = Number(import.meta.env.VITE_LOCATION_INTERVAL_SECONDS ?? 10) || 10;
const field = (id: string) => document.getElementById(id) as HTMLInputElement;
const out = document.getElementById('out') as HTMLPreElement;
const saved = (key: string, fallback: string) => localStorage.getItem(key) ?? fallback;

field('url').value = saved('url', import.meta.env.VITE_RECEIVER_URL ?? '');
field('device').value = saved('device', '');
field('interval').value = saved('interval', String(DEFAULT_INTERVAL));

function show(label: string, value: unknown) {
  out.textContent = `${new Date().toLocaleTimeString()} ${label}\n${JSON.stringify(value, null, 2)}`;
}

async function run(label: string, action: () => Promise<unknown>) {
  try {
    show(label, await action());
  } catch (e) {
    show(`${label} failed`, String(e));
  }
}

function settings() {
  const url = field('url').value.trim().replace(/\/+$/, '');
  const device = field('device').value.trim() || 'device';
  const intervalSeconds = Math.max(1, Math.round(Number(field('interval').value) || DEFAULT_INTERVAL));
  localStorage.setItem('url', url);
  localStorage.setItem('device', device);
  localStorage.setItem('interval', String(intervalSeconds));
  return { url, device, intervalSeconds };
}

document.getElementById('permissions')!.onclick = () =>
  run('permissions', async () => ({
    tracker: await invoke('plugin:tracker|request_permissions'),
    notifications: await requestPermission(),
  }));
document.getElementById('start')!.onclick = () =>
  run('started', () => invoke('plugin:tracker|start', { args: settings() }));
document.getElementById('stop')!.onclick = () => run('stopped', () => invoke('plugin:tracker|stop'));
document.getElementById('refresh')!.onclick = () => run('status', () => invoke('plugin:tracker|status'));
document.getElementById('push')!.onclick = () =>
  run('push token', async () => {
    const token = await registerForPushNotifications();
    const { url, device } = settings();
    const platform = /android/i.test(navigator.userAgent) ? 'android' : 'ios';
    // The receiver logs the token, so it can be copied into the send command (README).
    await fetch(`${url}/token`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ device, platform, token }),
    });
    return { token, sentTo: `${url}/token` };
  });
