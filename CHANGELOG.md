# Changelog

## [0.1.1] — 2026-12-24

### Fixed

- Login and SSH key edits now omit the stale `data` field that could override
  changes. After saving an existing item, vault checks the next sync and keeps
  the editor open if it cannot confirm the changes.
- Notes expand as you type. Long lines wrap in the editor and item details.
- Press **⌘C** to copy selected text in a visible editor field. Hidden
  fields stay protected.
- Menu bar item details now have a separate scroll area so field actions stay
  aligned when switching from search results.

### Changed

- Add and Edit keep Save and Cancel visible while you scroll. Password
  generation and reveal controls sit beside the field.
- Desktop and menu bar details share field ordering, copy controls and
  color changes for expiring verification codes.

## [0.1.0] — 2026-12-24

First experimental release for Apple silicon running macOS 15 or later.
The app is ad hoc signed, unnotarized and unaudited.

### Added

- Direct sign-in and sync for personal Bitwarden accounts in the US and EU.
- Desktop and menu bar access with search, favorites, folders and categories
  for logins, secure notes, cards, identities and SSH keys.
- Local verification codes, a password generator and optional website icons.
- Keychain sessions and optional PIN unlock until quit. Unlocking during the
  same run opens the last synced copy read-only. Select **Sync now** to edit.
- Startup update checks and user-confirmed installation of signed archives.

### Known issue

Edits to existing logins and SSH keys can appear to succeed without saving.
Use the official Bitwarden client for changes on this version.

[0.1.1]: https://github.com/mohammadhprp/vault/releases/tag/v0.1.1
[0.1.0]: https://github.com/mohammadhprp/vault/releases/tag/v0.1.0
