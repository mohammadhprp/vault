import SwiftUI

struct Locked: View {
  @EnvironmentObject var model: Vault
  @ViewState private var email = ""
  @ViewState private var password = ""
  private var login: Bool { model.signedIn != true }
  var body: some View {
    VStack(spacing: 16) {
      VaultLogo(size: 108)
      Text("Vault").font(.largeTitle.bold())
      Text("Your personal Bitwarden vault").foregroundStyle(.secondary)
      if model.signedIn != nil {
        if login { TextField("Email", text: $email) }
        SecureField("Master password", text: $password)
        Button {
          model.unlock(
            password, email: login ? email.trimmingCharacters(in: .whitespacesAndNewlines) : "")
          password = ""
        } label: {
          Text(login ? "Sign in" : "Unlock").frame(maxWidth: .infinity)
        }
        .buttonStyle(.borderedProminent).keyboardShortcut(.defaultAction)
        .disabled(
          password.isEmpty || (login && (!email.contains("@") || email.hasPrefix("-")))
            || model.busy)
      }
      if model.busy { ProgressView().controlSize(.small) }
      Text(model.message).font(.callout).foregroundStyle(.secondary)
      DisclosureGroup("Two-step login or SSO") {
        Text(
          "Run this in Terminal, finish login, then refresh account status. Add --sso for single sign-on. Keep the printed session key private."
        )
        Text(
          "BITWARDENCLI_APPDATA_DIR=\"$HOME/Library/Application Support/Vault/Bitwarden\" bw login"
        )
        .font(.system(.caption, design: .monospaced)).textSelection(.enabled)
      }.font(.callout)
      Button("Refresh account status") {
        password = ""
        model.checkProfile()
      }
      .buttonStyle(.link).disabled(model.busy)
    }.frame(width: 340).controlSize(.large).textFieldStyle(.roundedBorder)
      .onAppear { if model.signedIn == nil { model.checkProfile() } }
      .onDisappear { password = "" }
  }
}
