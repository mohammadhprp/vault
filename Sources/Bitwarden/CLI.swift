import Foundation

enum Failure: Error { case command, format }

// Only this serial worker accesses the dedicated CLI profile.
enum BW {
  static let queue = DispatchQueue(label: "vault.bitwarden")
  static let directory = FileManager.default.homeDirectoryForCurrentUser
    .appendingPathComponent("Library/Application Support/Vault/Bitwarden")

  static func run(
    _ args: [String], session: String = "", password: String = "", input: Data? = nil,
    directory: URL = BW.directory
  ) throws -> Data {
    try FileManager.default.createDirectory(
      at: directory, withIntermediateDirectories: true,
      attributes: [.posixPermissions: 0o700])
    let p = Process()
    let out = Pipe()
    let pipe = Pipe()
    p.executableURL = URL(fileURLWithPath: "/opt/homebrew/bin/bw")
    p.arguments = args + ["--nointeraction", "--raw"]
    var env = [
      "PATH": "/opt/homebrew/opt/node@24/bin:/opt/homebrew/bin:/usr/bin:/bin",
      "HOME": NSHomeDirectory(),
      "BITWARDENCLI_APPDATA_DIR": directory.path,
    ]
    if !session.isEmpty { env["BW_SESSION"] = session }
    if !password.isEmpty { env["VAULT_MASTER"] = password }
    p.environment = env
    p.standardOutput = out
    p.standardError = FileHandle.nullDevice
    p.standardInput = input == nil ? FileHandle.nullDevice : pipe.fileHandleForReading
    try p.run()
    if let input {
      try pipe.fileHandleForReading.close()
      defer { try? pipe.fileHandleForWriting.close() }
      try pipe.fileHandleForWriting.write(contentsOf: input.base64EncodedData())
    }
    let result = out.fileHandleForReading.readDataToEndOfFile()
    p.waitUntilExit()
    guard p.terminationStatus == 0 else { throw Failure.command }
    return result
  }

  static func text(_ data: Data) throws -> String {
    guard let s = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .newlines), !s.isEmpty
    else { throw Failure.format }
    return s
  }
}
