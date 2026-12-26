# Tauri mobile spike (TASK-005)

Throwaway code that answers one question for ADR-005 (docs/TECHNICAL.md): can a Tauri 2 app on real Android and iOS devices

1. send its location every `LOCATION_INTERVAL_SECONDS` (default 10, FT-053 and FR-021) for 30 minutes while backgrounded with the screen locked, and
2. receive a push notification while the app is closed?

If it can, drivers-app keeps Tauri. If it can't, drivers-app uses Capacitor with the same Vue code. Nothing here is production code: drivers-app (TASK-019) reuses only what the spike proves. Everything lives outside the pnpm and Cargo workspaces (its own `pnpm-workspace.yaml` and `[workspace]` tables), so it never affects the apps' builds or CI.

## What's here

| Folder | What it is |
|---|---|
| `receiver/` | A small HTTP server (Node built-ins only) that logs every position and push token with its arrival time, and a `summary` command that checks a 30-minute log against the acceptance criteria. Tests: `node --test receiver/receiver.test.mjs`. |
| `plugin/` | `tauri-plugin-tracker`, a custom Tauri plugin. Android: a foreground service (type `location`) with fused location updates. iOS: `CLLocationManager` with background updates and a timer. Both post each position to the receiver from native code, so they keep working while the webview is paused. |
| `app/` | The spike app: one screen with the receiver URL, device name and interval, plus buttons for permissions, start, stop and push token. Push uses [`tauri-plugin-notifications`](https://github.com/Choochmeque/tauri-plugin-notifications) (`0.5.0-rc.18`, feature `push-notifications`): FCM on Android, APNs on iOS. `app/src-tauri/gen/android` is the generated Android project. |

## Plugins considered

| Need | Plugin | Used? | Why |
|---|---|---|---|
| Background location | `tauri-plugin-geolocation` (official) | No | Foreground only (`watchPosition` stops when the webview is paused; iOS setup asks only for "When In Use"). |
| Background location | `tauri-plugin-background-service` | No | Android runs a foreground service, but iOS uses `BGTaskScheduler`: about 30 seconds every 15 minutes or more, best effort. Far from every 10 seconds. |
| Background location | `tauri-plugin-tracker` (this spike, custom) | Yes | No community plugin does continuous background location on both platforms. Tauri plugins can contain Kotlin and Swift, so this is the realistic path for drivers-app too. |
| Push | `tauri-plugin-notifications` (Choochmeque) | Yes | FCM and APNs behind one `registerForPushNotifications()`. It handles the iOS app-delegate token callbacks, the hardest part to write by hand. A release candidate (0.5.0-rc.18) at the time of the spike. |
| Push | `tauri-plugin-remote-push`, `tauri-plugin-mobile-push` | No | Similar scope; not tried, since the first one covered both platforms. |

## Prerequisites

- Node and pnpm (the repository's versions), Rust (`rust-toolchain.toml`) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
- Android: Android Studio with the SDK and NDK, the Rust Android targets (`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`), and `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` (Android Studio's JBR) set. A real Android 9+ phone with USB debugging on.
- iOS: a Mac with Xcode, a real iPhone on iOS 16+, and an Apple developer account (needed for push).
- Push credentials stay outside the repository: `google-services.json` is gitignored, and APNs keys never touch this folder.
- The phone and the computer running the receiver on the same Wi-Fi network.

## 1. Start the receiver

```
cd spikes/tauri-mobile/receiver
node receiver.mjs --port 18090 --log android.jsonl --interval 10
```

It listens on all interfaces (`--host 0.0.0.0`), so the phone can reach it at `http://<this computer's LAN IP>:18090`. Allow Node through the firewall when Windows asks (private networks only). Check from the phone's browser that `http://<LAN IP>:18090/health` answers `{"status":"ok"}`.

## 2. Android

```
cd spikes/tauri-mobile/app
pnpm install
pnpm tauri android dev            # on a USB-connected phone, with hot reload
# or a standalone debug APK:
pnpm tauri android build --debug --apk --target aarch64
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

Push (FCM): create a Firebase project, add an Android app with the package name `com.raveconnect.spike`, download `google-services.json` and put it at `app/src-tauri/gen/android/app/google-services.json`. It is gitignored. The Gradle build applies the Google Services plugin only when that file exists, so without it the app still builds but push is unavailable.

Permission flow on the phone:

1. Tap **1. Permissions**. Allow location ("While using the app" is enough: the foreground service keeps it in the background), then allow notifications (Android 13+).
2. Enter the receiver URL and a device name, then tap **2. Start**. A "Location spike running" notification appears and stays while tracking.
3. Recommended: in the phone's settings, set the app's battery usage to "Unrestricted". Some makers (Xiaomi, Huawei, Samsung and others) stop background apps aggressively; note it if you had to.

## 3. iOS (on a Mac)

```
cd spikes/tauri-mobile/app
pnpm install
pnpm tauri ios init
pnpm tauri ios dev --open         # opens Xcode; pick your iPhone
```

In Xcode, select the app target, then **Signing & Capabilities**:
- Set your team.
- Add **Push Notifications**.
- Add **Background Modes** with "Location updates" and "Remote notifications".

`src-tauri/Info.ios.plist` adds the background modes, the location and local-network usage strings, and `NSAllowsLocalNetworking` (plain HTTP to the receiver). Check that they appear in the generated Info.plist; if not, add them by hand in Xcode and note that in the results.

Permission flow: tap **1. Permissions** and choose "Allow While Using App". iOS asks again later whether to change it to "Always"; choose it when it asks. Then tap **2. Start**. The blue location indicator shows while the app tracks in the background.

## 4. The 30-minute location test (each phone)

1. Start the receiver with a fresh log (`--log android.jsonl` or `--log iphone.jsonl`).
2. In the app: **Permissions**, enter the URL and the device name, then **Start**. Check that the receiver prints a line about every 10 seconds.
3. Note the battery level, press the home button (app in the background), then lock the screen. Leave the phone for at least 30 minutes. Moving around with it is a better test than leaving it on a desk.
4. Unlock, open the app, tap **Status** and then **Stop**. Note the battery level.
5. Check the log:

   ```
   node receiver.mjs summary android.jsonl --interval 10
   ```

   It prints the number of positions, the duration, the median, minimum and maximum gap, the gaps outside 5–15 seconds (±50%) and the battery at the start and end, and exits 0 when the run passes: at least 30 minutes, with every gap within ±50%.

## 5. The push test (app closed)

1. In the app, tap **3. Push token**. The receiver logs the token (`... push token: ...`); the app shows it too.
2. Close the app: swipe it away from the recent apps. On Android, don't use "Force stop", which blocks FCM by design.
3. Send a test notification:
   - Android: Firebase console → Messaging → new campaign → **Send test message**, then paste the FCM token.
   - iOS: Apple's [Push Notifications Console](https://icloud.developer.apple.com/dashboard/notifications) → choose the app's bundle ID (`com.raveconnect.spike`), the development environment and the device token, then send an alert notification.
4. Pass when the notification appears with the app closed.

## Results (the owner fills this in)

| | Android | iPhone |
|---|---|---|
| Device and OS version | | |
| Location permission granted | | |
| Duration and positions (`summary`) | | |
| Median, min and max gap (s) | | |
| Gaps outside ±50% | | |
| Battery start → end (%) | | |
| Battery setting changed? | | |
| Push with the app closed | | |
| Pass or fail | | |
| Notes | | |

When both columns are in, ADR-005 in docs/TECHNICAL.md records the result, the plugins used and the decision for drivers-app (pass: keep Tauri; fail: Capacitor).

## Known limits

- iOS stops location updates if the user swipes the app away. The criterion is "backgrounded and locked", which this covers. Surviving a force-quit would need significant-change monitoring, which is out of scope for the spike.
- The Android service holds a short wake lock for each request (at most 15 seconds) so posts finish with the screen locked. drivers-app should measure the battery cost again with its real interval.
- The iOS Swift code has not been compiled yet: there's no Mac in the agent environment. If it doesn't build, the Xcode error goes back to the agent.
