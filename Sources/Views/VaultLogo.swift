import SwiftUI

struct VaultLogo: View {
  let size: CGFloat
  static let artwork: NSImage = {
    guard let url = Bundle.main.url(forResource: "logo", withExtension: "png"),
      let image = NSImage(contentsOf: url)
    else { return NSImage(named: NSImage.applicationIconName) ?? NSImage() }
    return image
  }()

  var body: some View {
    Image(nsImage: Self.artwork).renderingMode(.original).resizable().scaledToFit()
      .frame(width: size, height: size).accessibilityHidden(true)
  }
}
