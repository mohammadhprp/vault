import SwiftUI

struct Detail: View {
  @EnvironmentObject var model: Vault
  let item: Item
  var compact = false
  @ViewState private var reveal = false
  @ViewState private var confirm = false

  func row(_ key: String, _ value: String, hidden: Bool = false) -> some View {
    HStack {
      VStack(alignment: .leading, spacing: 5) {
        Text(key).foregroundStyle(.secondary).font(.caption)
        Text(hidden && !reveal ? "••••••••••••" : value).font(.body.monospaced())
      }
      Spacer()
      Button {
        model.copy(value)
      } label: {
        Image(systemName: "doc.on.doc")
      }.help("Copy \(key)")
    }.padding(12).background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
  }
  var body: some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 12) {
        Label(item.name, systemImage: icons[item.kind]).font(.title.bold())
        if model.filter == 5 {
          Button("Restore item") { model.mutate(item, "restore") }
        } else {
          HStack {
            if !compact { Button("Edit") { model.draft = item } }
            Button(reveal ? "Hide secrets" : "Show secrets") { reveal.toggle() }
            Spacer()
            if !compact { Button("Move to Trash", role: .destructive) { confirm = true } }
          }
          if item.otp {
            Button("Copy verification code", systemImage: "timer") { model.otp(item) }
              .buttonStyle(.borderedProminent)
          }
          ForEach(labels[item.kind], id: \.self) { field in
            if field != "totp" && !item.value(field).isEmpty {
              row(caption(field), item.value(field), hidden: secrets.contains(field))
            }
          }
          ForEach(item.uris.indices, id: \.self) { i in
            if let url = item.uris[i]["uri"] as? String { row("URI", url) }
          }
          if let notes = item.data["notes"] as? String, !notes.isEmpty {
            row("Notes", notes, hidden: true)
          }
          if let fields = item.data["fields"] as? [JSON] {
            ForEach(fields.indices, id: \.self) { i in
              if let text = fields[i]["value"] as? String {
                row(fields[i]["name"] as? String ?? "Custom field", text, hidden: true)
              }
            }
          }
        }
      }.padding(24)
    }.disabled(model.busy)
      .alert("Move \(item.name) to Trash?", isPresented: $confirm) {
        Button("Move to Trash", role: .destructive) { model.mutate(item, "delete") }
        Button("Cancel", role: .cancel) {}
      }
  }
}
