import SwiftUI

struct Editor: View {
  @EnvironmentObject var model: Vault
  @ViewState var item: Item
  @ViewState private var reveal = false
  @ViewState private var length = 24
  @ViewState private var phrase = false

  func field(_ key: String) -> Binding<String> {
    Binding(
      get: { item.value(key) },
      set: { value in
        var fields = item.fields
        fields[key] = value
        item.data[groups[item.kind]] = fields
      })
  }
  var body: some View {
    VStack(alignment: .leading) {
      Text(item.id.isEmpty ? "New item" : "Edit item").font(.title2.bold())
      Form {
        TextField("Name", text: Binding(get: { item.name }, set: { item.data["name"] = $0 }))
        Toggle(
          "Favorite", isOn: Binding(get: { item.favorite }, set: { item.data["favorite"] = $0 }))
        Toggle("Show sensitive fields", isOn: $reveal)
        ForEach(labels[item.kind], id: \.self) { key in
          if secrets.contains(key) && !reveal {
            SecureField(caption(key), text: field(key))
          } else {
            TextField(caption(key), text: field(key))
          }
        }
        if item.kind == 1 {
          TextField(
            "First URI",
            text: Binding(
              get: { item.uris.first?["uri"] as? String ?? "" },
              set: { text in
                var fields = item.fields
                var uris = item.uris
                if uris.isEmpty { uris.append([:]) }
                uris[0]["uri"] = text
                fields["uris"] = uris
                item.data["login"] = fields
              }))
          Toggle("Generate a passphrase", isOn: $phrase)
          if !phrase { Stepper("Length: \(length)", value: $length, in: 14...100) }
          Button("Generate and replace password") {
            let args =
              phrase
              ? ["-p", "--words", "6", "-c", "--includeNumber"]
              : ["-ulns", "--length", String(length)]
            model.perform("Generator unavailable.") { _ in
              try BW.text(BW.run(["generate"] + args))
            } done: {
              field("password").wrappedValue = $0
            }
          }
        }
        Text("Notes")
        TextEditor(
          text: Binding(
            get: { item.data["notes"] as? String ?? "" }, set: { item.data["notes"] = $0 })
        )
        .frame(minHeight: 85)
      }.formStyle(.grouped)
      HStack {
        Text(model.message).font(.caption)
        Spacer()
        Button("Cancel") { model.draft = nil }.keyboardShortcut(.cancelAction)
        Button("Save") { model.mutate(item, item.id.isEmpty ? "create" : "edit") }
          .keyboardShortcut(.defaultAction).disabled(
            item.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
      }
    }.padding(20).frame(width: 500, height: 610).disabled(model.busy).interactiveDismissDisabled()
  }
}
