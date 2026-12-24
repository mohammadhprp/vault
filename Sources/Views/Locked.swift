import SwiftUI

struct Locked: View {
  @EnvironmentObject var model: Vault
  @ViewState private var email = ""
  @ViewState private var password = ""
  @ViewState private var login = false
  var body: some View {
    VStack(spacing: 16) {
      Image("logo").resizable().scaledToFit().frame(width: 108, height: 108).accessibilityHidden(true)
      Text("Vault").font(.largeTitle.bold())
      Text("Your personal Bitwarden vault").foregroundStyle(.secondary)
      Picker("", selection: $login) {
        Text("Unlock").tag(false)
        Text("Sign in").tag(true)
      }.pickerStyle(.segmented).labelsHidden()
      if login { TextField("Email", text: $email) }
      SecureField("Master password", text: $password)
      Button {
        model.unlock(password, email: login ? email : "")
        password = ""
      } label: {
        Text(login ? "Sign in" : "Unlock").frame(maxWidth: .infinity)
      }
      .buttonStyle(.borderedProminent).keyboardShortcut(.defaultAction)
      .disabled(
        password.isEmpty || (login && (!email.contains("@") || email.hasPrefix("-"))) || model.busy)
      if model.busy { ProgressView().controlSize(.small) }
      Text(model.message).font(.callout).foregroundStyle(.secondary)
      DisclosureGroup("Two-step login or SSO") {
        Text(
          "Run this in Terminal, finish login, then select Unlock above. Add --sso for single sign-on."
        )
        Text(
          "BITWARDENCLI_APPDATA_DIR=\"$HOME/Library/Application Support/Vault/Bitwarden\" bw login"
        )
        .font(.system(.caption, design: .monospaced)).textSelection(.enabled)
      }.font(.callout)
    }.frame(width: 340).controlSize(.large).textFieldStyle(.roundedBorder)
      .onDisappear { password = "" }
  }
}
