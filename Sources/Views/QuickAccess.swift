import SwiftUI

struct QuickAccess: View {
  @EnvironmentObject var model: Vault
  @Environment(\.openWindow) private var openWindow
  @ViewState private var query = ""
  var body: some View {
    VStack(spacing: 12) {
      HStack {
        Label("Vault", systemImage: "lock.shield").font(.headline)
        Spacer()
        if model.open { Button("Lock") { model.lock() } }
        Button(model.open ? "Open Vault" : "Unlock Vault") {
          openWindow(id: "vault")
          NSApp.activate(ignoringOtherApps: true)
        }
      }
      if model.open && model.filter != 5 {
        TextField("Search logins", text: $query).textFieldStyle(.roundedBorder)
        ScrollView {
          LazyVStack {
            ForEach(model.matches(query, filter: 1).prefix(30)) { item in
              HStack {
                ItemLabel(item: item)
                if !item.value("username").isEmpty {
                  Button("Copy username", systemImage: "person") {
                    model.copy(item.value("username"))
                  }.help("Copy username")
                }
                if !item.value("password").isEmpty {
                  Button("Copy password", systemImage: "key") { model.copy(item.value("password")) }
                    .help("Copy password")
                }
                if item.otp {
                  Button("Copy code", systemImage: "timer") { model.otp(item) }.help(
                    "Copy verification code")
                }
              }.labelStyle(.iconOnly)
            }
          }
        }.frame(height: 260).disabled(model.busy)
        if model.busy { ProgressView().controlSize(.small) }
        if !model.message.isEmpty { Text(model.message).font(.caption) }
      } else if model.open {
        Text("Leave Trash to search logins.")
      }
    }.padding().frame(width: 370).onDisappear { query = "" }
  }
}
