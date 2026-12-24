import SwiftUI

struct Generator: View {
  @EnvironmentObject var model: Vault
  @ViewState private var length = 24
  @ViewState private var words = 6
  @ViewState private var phrase = false
  @ViewState private var generated = ""
  @ViewState private var visible = false
  var replace: ((String) -> Void)?

  var body: some View {
    VStack(alignment: .leading, spacing: 16) {
      Picker("Type", selection: $phrase) {
        Text("Password").tag(false)
        Text("Passphrase").tag(true)
      }.labelsHidden().pickerStyle(.segmented)
      if phrase {
        Stepper("Words: \(words)", value: $words, in: 5...10)
      } else {
        Stepper("Length: \(length)", value: $length, in: 14...100)
      }
      if !generated.isEmpty {
        HStack {
          Text(visible ? generated : "••••••••••••").font(.body.monospaced())
          Spacer()
          Button(visible ? "Hide" : "Show", systemImage: visible ? "eye.slash" : "eye") {
            visible.toggle()
          }.labelStyle(.iconOnly)
        }.padding(12).background(.quaternary, in: RoundedRectangle(cornerRadius: 10))
      }
      HStack {
        Button(generated.isEmpty ? "Generate" : "Regenerate", systemImage: "arrow.clockwise") {
          let args =
            phrase
            ? ["-p", "--words", String(words), "-c", "--includeNumber"]
            : ["-ulns", "--length", String(length)]
          model.perform("Generator unavailable.") { _ in
            try BW.text(BW.run(["generate"] + args))
          } done: {
            generated = $0
          }
        }
        Spacer()
        if let replace {
          Button("Use password") { replace(generated) }.disabled(generated.isEmpty)
        } else {
          Button("Copy", systemImage: "doc.on.doc") { model.copy(generated) }
            .disabled(generated.isEmpty || model.filter == 5)
        }
      }.buttonStyle(.bordered)
    }.disabled(model.busy)
      .onChange(of: phrase) { generated = "" }
      .onChange(of: words) { generated = "" }
      .onChange(of: length) { generated = "" }
      .onDisappear {
        generated = ""
        visible = false
      }
  }
}
