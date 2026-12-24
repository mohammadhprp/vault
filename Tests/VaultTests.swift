import Foundation

@main
struct VaultTests {
  static func main() throws {
    assert(Failure.classify(Data("Two-step login required".utf8)) == .verification)
    assert(Failure.classify(Data("Invalid master password".utf8)) == .credentials)
    let fixture = """
        {"type":1,"id":"00000000-0000-4000-8000-000000000001","reprompt":0,"revisionDate":"2026-01-01",
       "name":"Example Mail","favorite":true,"organizationId":null,"deletedDate":null,
       "login":{"username":"alice","password":"synthetic-only","totp":"dummy",
                "uris":[{"uri":"https://example.invalid"}]}}
      """
    var object = try JSONSerialization.jsonObject(with: Data(fixture.utf8)) as! JSON
    let model = Vault()
    guard let item = Item.parse(object, trash: false) else { fatalError("Personal login rejected") }
    model.items = [item]
    assert(item.matchesRevision(object, trash: false))
    var changed = object
    changed["revisionDate"] = "2026-01-02"
    assert(!item.matchesRevision(changed, trash: false))
    changed.removeValue(forKey: "revisionDate")
    assert(!item.matchesRevision(changed, trash: false))
    assert(model.matches("ALICE mail", filter: 7).count == 1)
    assert(model.matches("example.invalid", filter: 6).count == 1)
    assert(model.matches("synthetic-only", filter: 0).isEmpty)
    assert(model.matches("", filter: 2).isEmpty)
    assert(model.matches("", filter: 0).count == 1)
    assert(Item.parse(object, trash: true) == nil)
    object["deletedDate"] = "2026-01-01"
    assert(Item.parse(object, trash: true) != nil)
    assert(Item.parse(object, trash: false) == nil)
    object["deletedDate"] = NSNull()
    object["organizationId"] = "shared"
    assert(Item.parse(object, trash: false) == nil)
    object["organizationId"] = NSNull()
    object["reprompt"] = 1
    assert(Item.parse(object, trash: false) == nil)
    model.draft = item
    model.selected = item.id
    model.query = "mail"
    let token = model.generation
    model.lock()
    assert(model.items.isEmpty && model.draft == nil && model.selected == nil)
    assert(model.generation != token && model.query.isEmpty)

    let profile = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: profile) }
    let firstLaunch = try BW.signedIn(directory: profile)
    assert(!firstLaunch)
    let generated = try BW.text(
      BW.run(["generate", "-ulns", "--length", "24"], directory: profile))
    assert(generated.count == 24)
    let sample = Data("synthetic-only".utf8)
    let encoded = try BW.text(BW.run(["encode"], stdin: sample, directory: profile))
    assert(encoded == sample.base64EncodedString())
    do {
      _ = try BW.authenticate(email: "", password: "first\r\nsecond", directory: profile)
      fatalError("A multi-line password would be truncated by --passwordfile")
    } catch Failure.format {}
    print("Passed: item policy, search, lock, isolated CLI generation")
  }
}
