import SwiftUI

struct Browser: View {
  @EnvironmentObject var model: Vault
  var body: some View {
    NavigationSplitView {
      List(selection: $model.filter) {
        ForEach([0, 6, 7, 1, 2, 3, 4, 5], id: \.self) { i in
          Label(kinds[i], systemImage: icons[i]).tag(i)
        }
      }.disabled(model.busy).navigationSplitViewColumnWidth(190)
        .onChange(of: model.filter) { old, new in
          model.selected = nil
          model.query = ""
          if old == 5 || new == 5 { model.reload(trash: new == 5) }
        }
    } content: {
      List(model.matches(model.query, filter: model.filter), selection: $model.selected) { item in
        ItemLabel(item: item).tag(item.id)
      }.navigationSplitViewColumnWidth(260)
        .searchable(text: $model.query, prompt: "Search vault")
        .onChange(of: model.query) { model.selected = nil }
    } detail: {
      if let item = model.current {
        Detail(item: item).id(item.id)
      } else {
        ContentUnavailableView("Select an item", systemImage: "lock.shield")
      }
    }
    .safeAreaInset(edge: .bottom) {
      HStack {
        if model.busy { ProgressView().controlSize(.small) }
        Text(model.message)
        Spacer()
        Text("\(model.items.count) items • \(model.hidden) unsupported")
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
      }.disabled(model.busy || model.filter == 5)
      Button("Sync", systemImage: "arrow.triangle.2.circlepath") { model.reload(sync: true) }
        .disabled(model.busy)
      Button("Lock", systemImage: "lock") { model.lock() }
    }
    .sheet(item: $model.draft) { item in Editor(item: item) }
  }
}
