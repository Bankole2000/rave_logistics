// TASK-005 spike: sends the position to the receiver every `intervalSeconds` while the app is in
// the foreground, in the background or behind a locked screen. Needs the `location` background
// mode and the location usage strings in Info.plist (../../README.md, iOS). Not compiled on
// Windows: the owner builds it on a Mac.

import CoreLocation
import Tauri
import UIKit
import WebKit

struct StartArgs: Decodable {
  let url: String
  let device: String?
  let intervalSeconds: Double?
}

class TrackerPlugin: Plugin, CLLocationManagerDelegate {
  private var manager: CLLocationManager?
  private var timer: DispatchSourceTimer?
  private var pendingPermission: Invoke?
  private var url = ""
  private var device = "iphone"
  private var last: CLLocation?
  private var seq = 0
  private var sent = 0
  private var failed = 0
  private var lastError: String?
  private var lastSentAt: Double?

  private func locationManager() -> CLLocationManager {
    if let m = manager { return m }
    let m = CLLocationManager()
    m.delegate = self
    m.desiredAccuracy = kCLLocationAccuracyBest
    m.distanceFilter = kCLDistanceFilterNone
    m.pausesLocationUpdatesAutomatically = false
    m.activityType = .automotiveNavigation
    manager = m
    return m
  }

  private func authorization() -> String {
    switch locationManager().authorizationStatus {
    case .authorizedAlways: return "always"
    case .authorizedWhenInUse: return "whenInUse"
    case .denied: return "denied"
    case .restricted: return "restricted"
    default: return "prompt"
    }
  }

  private func status() -> [String: Any] {
    [
      "running": timer != nil,
      "sent": sent,
      "failed": failed,
      "lastError": lastError ?? NSNull(),
      "lastSentAt": lastSentAt ?? NSNull(),
      "authorization": authorization(),
    ]
  }

  // Asks for "When In Use", then "Always" (iOS shows the second prompt later, when the app is
  // in the background). Background updates also work with "When In Use" plus the background
  // mode, with the blue indicator showing.
  @objc public override func requestPermissions(_ invoke: Invoke) {
    DispatchQueue.main.async {
      let m = self.locationManager()
      switch m.authorizationStatus {
      case .notDetermined:
        self.pendingPermission = invoke
        m.requestWhenInUseAuthorization()
      case .authorizedWhenInUse:
        m.requestAlwaysAuthorization()
        invoke.resolve(["location": self.authorization()])
      default:
        invoke.resolve(["location": self.authorization()])
      }
    }
  }

  @objc public override func checkPermissions(_ invoke: Invoke) {
    DispatchQueue.main.async { invoke.resolve(["location": self.authorization()]) }
  }

  func locationManagerDidChangeAuthorization(_ m: CLLocationManager) {
    if let invoke = pendingPermission, m.authorizationStatus != .notDetermined {
      pendingPermission = nil
      if m.authorizationStatus == .authorizedWhenInUse { m.requestAlwaysAuthorization() }
      invoke.resolve(["location": authorization()])
    }
  }

  @objc public func start(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(StartArgs.self)
    guard !args.url.isEmpty else {
      invoke.reject("url is required (the receiver, e.g. http://192.168.1.10:18090)")
      return
    }
    DispatchQueue.main.async {
      let m = self.locationManager()
      let status = m.authorizationStatus
      guard status == .authorizedAlways || status == .authorizedWhenInUse else {
        invoke.reject("location permission is not granted; call requestPermissions first")
        return
      }
      self.url = args.url.hasSuffix("/") ? String(args.url.dropLast()) : args.url
      self.device = args.device ?? self.device
      self.sent = 0
      self.failed = 0
      self.lastError = nil
      UIDevice.current.isBatteryMonitoringEnabled = true
      m.allowsBackgroundLocationUpdates = true
      m.showsBackgroundLocationIndicator = true
      m.startUpdatingLocation()

      // Location fixes arrive irregularly (often every second while moving, rarely when still),
      // so a timer sends the latest fix every interval. The background location mode keeps the
      // app, and this timer, running while it is in the background.
      self.timer?.cancel()
      let interval = max(args.intervalSeconds ?? 10, 1)
      let t = DispatchSource.makeTimerSource(queue: .main)
      t.schedule(deadline: .now() + interval, repeating: interval)
      t.setEventHandler { [weak self] in self?.post() }
      t.resume()
      self.timer = t
      invoke.resolve(self.status())
    }
  }

  @objc public func stop(_ invoke: Invoke) {
    DispatchQueue.main.async {
      self.timer?.cancel()
      self.timer = nil
      self.manager?.stopUpdatingLocation()
      self.manager?.allowsBackgroundLocationUpdates = false
      invoke.resolve(self.status())
    }
  }

  @objc public func status(_ invoke: Invoke) {
    DispatchQueue.main.async { invoke.resolve(self.status()) }
  }

  func locationManager(_ m: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
    if let l = locations.last { last = l }
  }

  func locationManager(_ m: CLLocationManager, didFailWithError error: Error) {
    lastError = "location: \(error.localizedDescription)"
  }

  private func post() {
    guard let l = last, let endpoint = URL(string: "\(url)/position") else { return }
    seq += 1
    let level = UIDevice.current.batteryLevel
    var body: [String: Any] = [
      "device": device,
      "platform": "ios",
      "seq": seq,
      "lat": l.coordinate.latitude,
      "lon": l.coordinate.longitude,
      "accuracy": l.horizontalAccuracy,
      "fixTime": (l.timestamp.timeIntervalSince1970 * 1000).rounded(),
      "sentAt": (Date().timeIntervalSince1970 * 1000).rounded(),
    ]
    if level >= 0 { body["battery"] = Int((level * 100).rounded()) }
    var request = URLRequest(url: endpoint, timeoutInterval: 5)
    request.httpMethod = "POST"
    request.setValue("application/json", forHTTPHeaderField: "content-type")
    request.httpBody = try? JSONSerialization.data(withJSONObject: body)
    URLSession.shared.dataTask(with: request) { [weak self] _, response, error in
      DispatchQueue.main.async {
        guard let self = self else { return }
        if let error = error {
          self.failed += 1
          self.lastError = error.localizedDescription
        } else if let http = response as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
          self.failed += 1
          self.lastError = "receiver answered HTTP \(http.statusCode)"
        } else {
          self.sent += 1
          self.lastSentAt = (Date().timeIntervalSince1970 * 1000).rounded()
        }
      }
    }.resume()
  }
}

@_cdecl("init_plugin_tracker")
func initPlugin() -> Plugin {
  return TrackerPlugin()
}
