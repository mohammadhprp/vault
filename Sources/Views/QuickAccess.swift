import SwiftUI

struct QuickAccess: View {
  @EnvironmentObject var model: Vault
  @Environment(\.openWindow) private var openWindow
  @ViewState private var tab = 0
  @ViewState private var query = ""
  @ViewState private var filter = 0
  @ViewState private var selection: String?
  @FocusState private var searching: Bool

  var body: some View {
    VStack(spacing: 0) {
      HStack {
        Image("logo").resizable().scaledToFit().frame(width: 36, height: 36).accessibilityHidden(true)
        Text("Vault").font(.title3.bold())
        Spacer()
        if model.busy { ProgressView().controlSize(.small) }
        if model.open {
          Button("Lock", systemImage: "lock") { model.lock() }.help("Lock vault")
        }
        Button("Open Vault", systemImage: "arrow.up.right.square") {
          openWindow(id: "vault")
          NSApp.activate(ignoringOtherApps: true)
        }.help("Open main window")
      }.labelStyle(.iconOnly).buttonStyle(.borderless).padding(16)
      Divider()
      if model.open {
        Group {
          if tab == 2 {
            VStack(alignment: .leading, spacing: 18) {
              Text("Settings").font(.title2.bold())
              SettingsLink { Label("Lock timeout and menu bar", systemImage: "gearshape") }
              Button("Sync vault", systemImage: "arrow.triangle.2.circlepath") {
                model.reload(sync: true)
              }.disabled(model.busy || model.draft != nil)
              Button("Lock vault", systemImage: "lock") { model.lock() }
              Spacer()
            }.padding()
          } else if model.filter == 5 {
            ContentUnavailableView(
              "Trash is open", systemImage: "trash",
              description: Text("Return to All items in the main window to use quick access."))
          } else if tab == 1 {
            ScrollView {
              VStack(alignment: .leading, spacing: 20) {
                Text("Generator").font(.title2.bold())
                Generator()
              }.padding()
            }
          } else if let item = model.items.first(where: { $0.id == selection }) {
            VStack(alignment: .leading) {
              Button("Back", systemImage: "chevron.left") { selection = nil }
                .buttonStyle(.borderless).padding(.leading)
              Detail(item: item, compact: true).id(item.id)
            }.padding(.top)
          } else {
            results
          }
        }.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        if !model.message.isEmpty {
          Text(model.message).font(.callout).padding(8)
        }
        Divider()
        HStack(spacing: 0) {
          section(0, "Vault", "lock.shield")
          section(1, "Generator", "arrow.clockwise")
          section(2, "Settings", "gearshape")
        }.background(.bar)
      } else {
        Spacer()
        Locked()
        Spacer()
      }
    }.frame(width: 390, height: 540)
      .onDisappear {
        query = ""
        selection = nil
        tab = 0
        filter = 0
      }
  }

  private func section(_ index: Int, _ title: String, _ symbol: String) -> some View {
    Button {
      tab = index
      selection = nil
    } label: {
      VStack(spacing: 5) {
        Image(systemName: symbol).font(.title3)
        Text(title).font(.caption.weight(.medium))
      }.frame(maxWidth: .infinity).padding(.vertical, 10).contentShape(Rectangle())
    }.buttonStyle(.plain).foregroundStyle(tab == index ? Color.accentColor : Color.secondary)
  }

  private var results: some View {
    let matches = model.matches(query, filter: filter)
    return VStack(spacing: 0) {
      HStack {
        TextField("Search vault", text: $query).textFieldStyle(.roundedBorder)
          .focused($searching).onSubmit { selection = matches.first?.id }
        Picker("Filter", selection: $filter) {
          ForEach([0, 6, 7, 1, 2, 3, 4], id: \.self) { i in Text(kinds[i]).tag(i) }
        }.labelsHidden().frame(width: 125)
      }.padding(12)
      Divider()
      ScrollView {
        LazyVStack(spacing: 0) {
          ForEach(matches) { item in
            HStack(spacing: 10) {
              Button {
                selection = item.id
              } label: {
                ItemLabel(item: item).contentShape(Rectangle())
              }.buttonStyle(.plain)
              if !item.value("username").isEmpty {
                Button("Copy username", systemImage: "person") {
                  model.copy(item.value("username"))
                }
                .help("Copy username")
              }
              if !item.value("password").isEmpty {
                Button("Copy password", systemImage: "key") { model.copy(item.value("password")) }
                  .help("Copy password")
              }
              if item.otp {
                Button("Copy code", systemImage: "timer") { model.otp(item) }.help("Copy code")
              }
            }.labelStyle(.iconOnly).buttonStyle(.borderless).padding(.vertical, 6)
            Divider()
          }
        }.padding(.horizontal, 14)
      }.disabled(model.busy)
        .overlay {
          if matches.isEmpty && !model.busy {
            ContentUnavailableView("No items", systemImage: "magnifyingglass")
          }
        }
    }.onAppear { searching = true }
  }
}
