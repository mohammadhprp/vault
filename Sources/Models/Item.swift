import Foundation

typealias JSON = [String: Any]
let kinds = [
  "All items", "Logins", "Secure notes", "Cards", "Identities", "Trash", "Favorites",
  "Verification codes",
]
let icons = [
  "tray.full", "key", "note.text", "creditcard", "person.text.rectangle", "trash", "star", "timer",
]
let groups = ["", "login", "secureNote", "card", "identity"]

struct Item: Identifiable {
  let id: String
  var data: JSON
  var kind: Int { data["type"] as? Int ?? 0 }
  var name: String { data["name"] as? String ?? "" }
  var favorite: Bool { data["favorite"] as? Bool == true }
  var fields: JSON { data[groups[kind]] as? JSON ?? [:] }
  func value(_ key: String) -> String { fields[key] as? String ?? "" }
  var uris: [JSON] { fields["uris"] as? [JSON] ?? [] }
  var otp: Bool { !value("totp").isEmpty }

  func matchesRevision(_ latest: JSON, trash: Bool) -> Bool {
    guard let fresh = Item.parse(latest, trash: trash),
      fresh.id == id, fresh.kind == kind,
      let revision = latest["revisionDate"] as? String, !revision.isEmpty
    else { return false }
    return revision == data["revisionDate"] as? String
  }
  var subtitle: String {
    switch kind {
    case 1: return value("username")
    case 3: return value("brand") + " •••• " + value("number").suffix(4)
    case 4: return value("email")
    default: return "Secure note"
    }
  }

  static func parse(_ raw: JSON, trash: Bool) -> Item? {
    guard let id = raw["id"] as? String, UUID(uuidString: id) != nil,
      let type = raw["type"] as? Int32,
      let prompt = raw["reprompt"] as? Int32
    else { return nil }
    let shared = raw["organizationId"] != nil && !(raw["organizationId"] is NSNull)
    let deleted = raw["deletedDate"] != nil && !(raw["deletedDate"] is NSNull)
    guard vault_access(type, prompt, shared ? 1 : 0, deleted ? 1 : 0) == (trash ? 2 : 1)
    else { return nil }
    return Item(id: id, data: raw)
  }

  func rank(_ query: [UInt8], _ filter: Int) -> Int32 {
    let title = Array(name.lowercased().utf8)
    let info = Array(
      ([subtitle] + uris.compactMap { $0["uri"] as? String }).joined(separator: " ").lowercased()
        .utf8)
    return vault_rank(
      title, title.count, info, info.count, query, query.count,
      Int32(kind), Int32(filter), favorite ? 1 : 0, otp ? 1 : 0)
  }
}
