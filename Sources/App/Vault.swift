import SwiftUI

// A worker can still be syncing when the user locks the main window.
private final class Session {
  private let mutex = NSLock()
  private var active = true
  func invalidate() { mutex.withLock { active = false } }
  func check() throws {
    guard mutex.withLock({ active }) else { throw CancellationError() }
  }
}

final class Vault: ObservableObject {
  private var sessionState = Session()
  @Published var open = false
  @Published var signedIn: Bool?
  @Published var busy = false
  @Published var message = ""
  @Published var items: [Item] = []
  @Published var filter = 0
  @Published var selected: String?
  @Published var query = ""
  @Published var draft: Item?
  @Published var generation = UUID()
  @Published var hidden = 0
  private var key = ""
  private var clipboard: Int?
  private var last = ProcessInfo.processInfo.systemUptime
  var current: Item? { items.first { $0.id == selected } }

  func matches(_ text: String, filter: Int) -> [Item] {
    let bytes = Array(text.lowercased().utf8)
    return items.compactMap { item -> (Item, Int32)? in
      let score = item.rank(bytes, filter == 5 ? 0 : filter)
      return score > 0 ? (item, score) : nil
    }.sorted { a, b in
      a.1 == b.1
        ? a.0.name.localizedCaseInsensitiveCompare(b.0.name) == .orderedAscending : a.1 > b.1
    }.map(\.0)
  }

  func tick(activity: Bool = false) {
    let now = ProcessInfo.processInfo.systemUptime
    let minutes = UserDefaults.standard.integer(forKey: "minutes")
    if (open || busy) && vault_expired(UInt64(max(0, now - last)), UInt64(max(0, minutes))) != 0 {
      lock()
    }
    if activity { last = now }
  }
  func lock() {
    sessionState.invalidate()
    sessionState = Session()
    if open || busy {
      BW.queue.async { _ = try? BW.run(["lock"]) }
    }
    generation = UUID()
    key = ""
    open = false
    busy = false
    items = []
    draft = nil
    selected = nil
    query = ""
    filter = 0
    message = ""
    clearClipboard()
  }
  func clearClipboard() {
    if let clipboard, clipboard == NSPasteboard.general.changeCount {
      NSPasteboard.general.clearContents()
    }
    clipboard = nil
  }
  func copy(_ text: String) {
    tick()
    guard open, filter != 5, !text.isEmpty else { return }
    let pb = NSPasteboard.general
    pb.clearContents()
    pb.setData(Data(), forType: .init("org.nspasteboard.ConcealedType"))
    pb.setString(text, forType: .string)
    let count = pb.changeCount
    clipboard = count
    message = "Copied • clears in 30 seconds"
    DispatchQueue.main.asyncAfter(deadline: .now() + 30) { [weak self] in
      guard let self, self.clipboard == count else { return }
      self.clearClipboard()
      if self.message.hasPrefix("Copied") { self.message = "" }
    }
  }
  func perform<T>(
    _ failure: String, work: @escaping (String) throws -> T, done: @escaping (T) -> Void
  ) {
    guard !busy else { return }
    let token = generation
    let session = key
    busy = true
    message = ""
    BW.queue.async {
      let result = Result { try work(session) }
      DispatchQueue.main.async {
        self.tick()
        guard token == self.generation else { return }
        self.busy = false
        switch result {
        case .success(let value): done(value)
        case .failure(Failure.verification):
          self.message =
            "Bitwarden requires extra verification. Complete sign-in through Terminal below."
        case .failure(Failure.credentials):
          self.message =
            "Bitwarden rejected the credentials. Check the email, password and server region."
        case .failure(Failure.connection):
          self.message = "Couldn’t reach the Bitwarden server. Check your connection."
        case .failure: self.message = failure
        }
      }
    }
  }
  func checkProfile() {
    guard !open, !busy else { return }
    last = ProcessInfo.processInfo.systemUptime
    perform("Can’t start Bitwarden. Check /opt/homebrew/bin/bw and its Node installation.") { _ in
      try BW.signedIn()
    } done: {
      self.signedIn = $0
    }
  }

  func unlock(_ password: String, email: String) {
    last = ProcessInfo.processInfo.systemUptime
    let failure =
      email.isEmpty
      ? "Unlock failed. Check your master password or refresh the account status."
      : "Sign-in failed. Check your account and server. For two-step or new-device verification, sign in through Terminal below."
    perform(failure) { _ in
      try BW.authenticate(email: email, password: password)
    } done: { session in
      self.signedIn = true
      self.key = session
      self.open = true
      self.reload()
    }
  }
  func reload(sync: Bool = false, trash: Bool? = nil) {
    let deleted = trash ?? (filter == 5)
    items = []
    selected = nil
    perform("Couldn’t load the vault. Try syncing or unlock again.") { session in
      if sync { _ = try BW.run(["sync"], session: session) }
      let data = try BW.run(["list", "items"] + (deleted ? ["--trash"] : []), session: session)
      guard let rows = try JSONSerialization.jsonObject(with: data) as? [JSON] else {
        throw Failure.format
      }
      return rows
    } done: { rows in
      self.items = rows.compactMap { Item.parse($0, trash: deleted) }
      self.hidden = rows.count - self.items.count
    }
  }
  func otp(_ item: Item) {
    perform("Couldn’t get a code. Check the TOTP key and your Bitwarden plan.") { session in
      try BW.text(BW.run(["get", "totp", item.id], session: session))
    } done: {
      self.copy($0)
    }
  }
  func mutate(_ item: Item, _ action: String) {
    guard open, !busy else { return }
    let state = sessionState
    perform("Change couldn’t be confirmed. Sync before retrying.") { session in
      let id = item.id
      if !id.isEmpty {
        _ = try BW.run(["sync"], session: session)
        if action == "restore" {
          let raw = try BW.run(["list", "items", "--trash"], session: session)
          guard let rows = try JSONSerialization.jsonObject(with: raw) as? [JSON],
            let latest = rows.first(where: { $0["id"] as? String == id }),
            item.matchesRevision(latest, trash: true)
          else { throw Failure.format }
        } else {
          let raw = try BW.run(["get", "item", id], session: session)
          guard let latest = try JSONSerialization.jsonObject(with: raw) as? JSON,
            item.matchesRevision(latest, trash: false)
          else { throw Failure.format }
        }
      }
      let body =
        action == "edit" || action == "create"
        ? try JSONSerialization.data(withJSONObject: item.data) : nil
      try state.check()
      _ = try BW.run(
        [action, "item"] + (id.isEmpty ? [] : [id]), session: session,
        stdin: body?.base64EncodedData())
    } done: { _ in
      self.draft = nil
      self.reload()
    }
  }
  func logout() {
    lock()
    perform("Couldn’t sign out. The vault is locked.") { _ in
      _ = try BW.run(["logout"])
    } done: { _ in
      self.signedIn = false
      self.message = "Signed out"
    }
  }
}
