# vault

A native macOS menu bar client for personal Bitwarden accounts, built with
[Blood](https://github.com/anomalyco/blood) and [Rune](https://github.com/anomalyco/rune).
It connects directly to Bitwarden US or EU without the Bitwarden CLI.

[Download for Apple silicon](https://github.com/mohammadhprp/vault/releases/latest/download/vault.dmg) · [Release notes](https://github.com/mohammadhprp/vault/releases) · [Changelog](CHANGELOG.md)

<p align="center">
  <a href="assets/menu.png"><img src="assets/menu.png" width="31%" alt="Menu bar quick access showing favorites and copy actions"></a>
  <a href="assets/desktop.png"><img src="assets/desktop.png" width="67%" alt="Desktop vault showing item filters and a sample GitHub login with a verification code"></a>
</p>

**Experimental and unaudited.** Use a disposable account. The app can change
remote records. Live sign-in and sync have been observed. Remote writes,
session refresh and SSH key compatibility still need end-to-end testing.

The local development build uses the pinned official Bitwarden SDK for native
V1 and V2 accounts, with authenticated account-state verification and supported
personal item creation, editing, favorites, folder creation/rename, soft-delete
and restore. It preserves known fields and refuses unsupported records rather
than risking loss. Live authentication and sync have been observed; writes
are tested only against synthetic local fixtures, not a live vault. Attachments,
passkeys, SSH private-key creation or editing, organizations and permanent
deletion are not supported. Lock/unlock retains only the encrypted native
refresh credential in memory; PIN, offline and restart-resume are not enabled. Unlock fetches a fresh snapshot,
and Vault syncs automatically every three minutes while unlocked. Background
refresh pauses during editing and backs off on failed requests.
This SDK-linked source is licensed under GPL-3.0-only. See [LICENSE](LICENSE) and
[third-party notices](THIRD_PARTY_NOTICES.md). The current downloadable release
predates this migration; no new public binary has been published.

Open the disk image and drag **vault.app** to **Applications**. Requires
macOS 15 or later. This build is ad hoc signed and unnotarized, so macOS may
block it. The packaged app checks GitHub Releases on startup and asks before
installing a verified update. Right-click the menu bar icon to check manually.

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
keeps vault running. Click the Dock icon to reopen the window.

- Click the menu bar icon to search, filter favorites, copy fields or add an item.
- Browse My folders, filter by category, and assign items to existing Bitwarden
  folders. Use Bitwarden to create, rename or delete folders.
- Manage logins, notes, cards, identities and SSH key items in the main window.
- Generate passwords and calculate TOTP codes locally from a stored secret.
- In the main window, use ⌘F to search, ⌘R to sync and ⌘L to lock.
- Unlock with the master password while the saved session is valid. In
  Settings you can enable a 6–12 digit PIN until you quit. After five PIN
  failures, use your master password. During the same run, unlocking opens the
  last synced copy immediately. Select **Sync now** before making changes.
  After a restart, unlocking requires a network connection.
- Enable **Website icons** in Settings to fetch favicons from Bitwarden.
  Otherwise logins use initials.
- Choose **Sign out** to remove the saved session from this Mac.

Organization items, reprompt-protected records, browser autofill, passkeys,
SSH agent integration, Touch ID and offline unlock after restart are outside this preview.

[Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [MIT](LICENSE)

Independent project, unaffiliated with Bitwarden.
