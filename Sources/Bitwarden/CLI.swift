import Foundation

enum Failure: Error { case command, format }

// Only this serial worker accesses the dedicated CLI profile.
enum BW {
  static let queue = DispatchQueue(label: "vault.bitwarden")
  static let directory = FileManager.default.homeDirectoryForCurrentUser
    .appendingPathComponent("Library/Application Support/Vault/Bitwarden")

  static func signedIn(directory: URL = BW.directory) throws -> Bool {
    let data = try run(["status"], directory: directory)
    guard let status = try JSONSerialization.jsonObject(with: data) as? JSON else {
      throw Failure.format
    }
    switch status["status"] as? String {
    case "unauthenticated": return false
    case "locked", "unlocked": return true
    default: throw Failure.format
    }
  }

  static func authenticate(email: String, password: String, directory: URL = BW.directory) throws
    -> String
  {
    guard !password.isEmpty, password.rangeOfCharacter(from: .newlines) == nil,
      !email.hasPrefix("-")
    else { throw Failure.format }
    let command = email.isEmpty ? ["unlock"] : ["login", email]
    return try text(
      run(
        command + ["--passwordfile", "/dev/stdin"], stdin: Data((password + "\n").utf8),
        directory: directory))
  }

  static func run(
    _ args: [String], session: String = "", stdin: Data? = nil,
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
    p.environment = env
    p.standardOutput = out
    p.standardError = FileHandle.nullDevice
    p.standardInput = stdin == nil ? FileHandle.nullDevice : pipe.fileHandleForReading
    try p.run()
    let timeout = DispatchWorkItem { [weak p] in
      if let p, p.isRunning { p.terminate() }
    }
    DispatchQueue.global().asyncAfter(deadline: .now() + 90, execute: timeout)
    defer { timeout.cancel() }
    if let stdin {
      try pipe.fileHandleForReading.close()
      defer { try? pipe.fileHandleForWriting.close() }
      try pipe.fileHandleForWriting.write(contentsOf: stdin)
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
