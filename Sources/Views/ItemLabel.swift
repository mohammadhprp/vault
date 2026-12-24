import SwiftUI

struct ItemLabel: View {
  let item: Item
  var body: some View {
    HStack {
      Image(systemName: icons[item.kind]).frame(width: 30, height: 30)
        .background(.tint.opacity(0.12), in: RoundedRectangle(cornerRadius: 8))
      VStack(alignment: .leading) {
        Text(item.name).fontWeight(.medium)
        Text(item.subtitle).foregroundStyle(.secondary).font(.caption)
      }.lineLimit(1)
      Spacer()
      if item.favorite { Image(systemName: "star.fill").foregroundStyle(.orange) }
    }.padding(.vertical, 4)
  }
}
