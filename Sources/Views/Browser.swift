import SwiftUI

struct Browser: View {
  @EnvironmentObject var model: Vault
  @FocusState private var searching: Bool

  func category(_ index: Int) -> some View {
    Label(kinds[index], systemImage: icons[index]).tag(index)
      .badge(
        model.filter == 5 || index == 5
          ? 0
          : model.items.filter {
            switch index {
            case 0: return true
            case 6: return $0.favorite
            case 7: return $0.otp
            default: return $0.kind == index
            }
          }.count)
  }

  var body: some View {
    let results = model.matches(model.query, filter: model.filter)
    NavigationSplitView {
      List(selection: $model.filter) {
        Section("My vault") {
          category(0)
          category(6)
          category(7)
        }
        Section("Types") {
          ForEach(1...4, id: \.self) { category($0) }
        }
        Section { category(5) }
      }.listStyle(.sidebar).disabled(model.busy).navigationSplitViewColumnWidth(215)
        .safeAreaInset(edge: .bottom) {
          SettingsLink { Label("Settings", systemImage: "gearshape") }
            .buttonStyle(.plain).frame(maxWidth: .infinity, alignment: .leading).padding()
        }
        .onChange(of: model.filter) { old, new in
          model.selected = nil
          model.query = ""
          if old == 5 || new == 5 { model.reload(trash: new == 5) }
        }
    } content: {
      VStack(spacing: 0) {
        VStack(spacing: 12) {
          HStack {
            Text(kinds[model.filter]).font(.title2.bold())
            Spacer()
            Text("\(results.count)").foregroundStyle(.secondary)
          }
          HStack {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("Search vault", text: $model.query).textFieldStyle(.plain)
              .focused($searching).onSubmit { model.selected = results.first?.id }
            if !model.query.isEmpty {
              Button("Clear", systemImage: "xmark.circle.fill") { model.query = "" }
                .buttonStyle(.plain).labelStyle(.iconOnly)
            }
          }.padding(9).background(.quaternary, in: RoundedRectangle(cornerRadius: 9))
        }.padding(14)
        Divider()
        List(results, selection: $model.selected) { item in
          ItemLabel(item: item).tag(item.id)
            .contextMenu {
              if model.filter != 5 {
                if !item.value("username").isEmpty {
                  Button("Copy username") { model.copy(item.value("username")) }
                }
                if !item.value("password").isEmpty {
                  Button("Copy password") { model.copy(item.value("password")) }
                }
                if item.otp { Button("Copy verification code") { model.otp(item) } }
                Divider()
                Button("Edit") { model.draft = item }
              }
            }
        }.listStyle(.inset)
          .overlay {
            if results.isEmpty && !model.busy {
              ContentUnavailableView(
                model.query.isEmpty ? "No items" : "No results", systemImage: "magnifyingglass")
            }
          }
      }.navigationSplitViewColumnWidth(290)
        .onChange(of: model.query) { model.selected = nil }
        .background {
          Button("Find") { searching = true }.keyboardShortcut("f").opacity(0)
        }
    } detail: {
      if let item = model.current {
        Detail(item: item).id(item.id)
      } else {
        ContentUnavailableView(
          "Select an item", systemImage: "lock.shield",
          description: Text("Press ⌘F to search your vault."))
      }
    }
    .safeAreaInset(edge: .bottom) {
      HStack {
        if model.busy { ProgressView().controlSize(.small) }
        Text(model.message)
        Spacer()
        if model.hidden > 0 { Text("\(model.hidden) unsupported items hidden") }
      }.font(.callout).padding(10).background(.bar)
    }
    .toolbar {
      Menu("New item", systemImage: "plus") {
        ForEach(1...4, id: \.self) { kind in
          Button(kinds[kind]) {
            let fields: JSON = kind == 2 ? ["type": 0] : [:]
            model.draft = Item(
              id: "", data: ["type": kind, "reprompt": 0, "favorite": false, groups[kind]: fields])
          }
        }
      }.menuStyle(.button).buttonStyle(.borderedProminent).labelStyle(.titleAndIcon)
        .disabled(model.busy || model.filter == 5)
      Button("Sync", systemImage: "arrow.triangle.2.circlepath") { model.reload(sync: true) }
        .disabled(model.busy)
      Button("Lock", systemImage: "lock") { model.lock() }
    }
    .sheet(item: $model.draft) { item in Editor(item: item) }
  }
}
