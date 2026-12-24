# vault

A native macOS menu bar client for personal Bitwarden accounts, built with
[Blood](https://github.com/anomalyco/blood) and [Rune](https://github.com/anomalyco/rune).
It connects directly to Bitwarden US or EU without the Bitwarden CLI.

<p align="center">
  <a href="assets/menu.png"><img src="assets/menu.png" width="29.5%" alt="Menu bar quick access showing favorites and copy actions"></a>
  <a href="assets/desktop.png"><img src="assets/desktop.png" width="68.5%" alt="Desktop vault showing item filters and a sample GitHub login with a verification code"></a>
</p>

**Experimental and unaudited.** Use a disposable account. The app can change
remote records. Live testing has reached new-device verification; full sign-in,
sync and writes still need end-to-end testing.

## Build and run

On Apple Silicon with macOS 15 or later, install Xcode Command Line Tools,
Blood 0.0.22 and rustup. The repository pins Rust 1.99.1.

```sh
git clone https://github.com/mohammadhprp/vault.git
cd vault
make test build
open dist/vault.app
```

`make run` rebuilds and opens the app. Local builds are ad hoc signed by default.

## Quick access

Choose your account’s region and sign in. If Bitwarden emails a device code,
enter the latest code in the verification screen. Closing the main window
leaves vault in the menu bar, without a Dock icon.

- Click the menu bar icon to search, filter favorites, copy fields or add an item.
- Manage logins, notes, cards, identities and SSH key items in the main window.
- Generate passwords and calculate TOTP codes locally from a stored secret.
- In the main window, use ⌘F to search, ⌘R to sync and ⌘L to lock.
  Locking requires a fresh sign-in.

Organization items, reprompt-protected records, browser autofill, passkeys,
SSH agent integration and offline unlock are outside this preview.

[Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [MIT](LICENSE)

Independent project, unaffiliated with Bitwarden.
