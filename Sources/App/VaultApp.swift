import SwiftUI

@main
struct VaultApp: App {
  @StateObject private var model = Vault()
  @AppStorage("showMenu") private var showMenu = true
  @AppStorage("minutes") private var minutes = 5
  @NSApplicationDelegateAdaptor(Lifecycle.self) private var lifecycle

  init() {
    UserDefaults.standard.register(defaults: ["minutes": 5, "showMenu": true])
    signal(SIGPIPE, SIG_IGN)
  }

  var body: some Scene {
    Window("Vault", id: "vault") {
      Group {
        if model.open { Browser() } else { Locked() }
      }
      .id(model.generation)
      .frame(minWidth: 850, minHeight: 580)
      .environmentObject(model)
      .onAppear { lifecycle.observe(model) }
    }
    .defaultSize(width: 1050, height: 700)
    .commands {
      CommandGroup(after: .appSettings) {
        Button("Lock Vault") { model.lock() }.keyboardShortcut("l", modifiers: [.command, .shift])
        Button("Sign Out") { model.logout() }.disabled(model.busy)
      }
    }
    MenuBarExtra("Vault", systemImage: "lock.shield", isInserted: $showMenu) {
      QuickAccess().environmentObject(model).id(model.generation)
    }.menuBarExtraStyle(.window)
    Settings {
      Form {
        Toggle("Show Vault in the menu bar", isOn: $showMenu)
        Picker("Lock after inactivity", selection: $minutes) {
          ForEach([1, 5, 15, 30, 60], id: \.self) { Text("\($0) min").tag($0) }
        }
        Text("Copied values clear after 30 seconds. Locking discards unsaved edits.")
          .foregroundStyle(.secondary)
      }.padding(24).frame(width: 390)
    }
  }
}

final class Lifecycle: NSObject, NSApplicationDelegate {
  func applicationDidFinishLaunching(_ notification: Notification) {
    NSApp.applicationIconImage = VaultLogo.artwork
  }
  private weak var vault: Vault?
  func observe(_ model: Vault) {
    guard vault == nil else { return }
    vault = model
    _ = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .leftMouseDown, .scrollWheel]) {
      event in
      model.tick(activity: true)
      return event
    }
    let timer = Timer(timeInterval: 1, repeats: true) { _ in model.tick() }
    RunLoop.main.add(timer, forMode: .common)
    for event in [
      NSWorkspace.willSleepNotification, NSWorkspace.screensDidSleepNotification,
      NSWorkspace.sessionDidResignActiveNotification,
    ] {
      NSWorkspace.shared.notificationCenter.addObserver(forName: event, object: nil, queue: .main) {
        _ in model.lock()
      }
    }
    DistributedNotificationCenter.default().addObserver(
      forName: .init("com.apple.screenIsLocked"),
      object: nil, queue: .main
    ) { _ in model.lock() }
  }
  func applicationWillTerminate(_ notification: Notification) { vault?.lock() }
}
