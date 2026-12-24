# Vault

An independent macOS client for personal Bitwarden vaults. Search logins from the
menu bar, copy a password or verification code, and manage items in the main window.

**Experimental, unaudited, and under development. Use a disposable account.**
The app can modify remote records. Account login, sync, TOTP retrieval, and
writes still need end-to-end testing against Bitwarden.

## Build and run

Requirements: Apple Silicon, macOS 15 or later, recent Xcode Command Line Tools,
[Blood 0.0.19](https://github.com/anomalyco/blood/releases/tag/v0.0.19),
and the official [Bitwarden CLI](https://bitwarden.com/help/cli/) at
`/opt/homebrew/bin/bw`. For a Node-based CLI, install Node in Homebrew's
`bin` or `opt/node@24/bin` directory. The local build uses ad hoc signing.

```sh
git clone https://github.com/mohammadhprp/Vault.git
cd Vault
make test build
open .build/Vault.app
```

`make run` rebuilds and opens Vault. `make clean` removes `.build/` only.
Tests use synthetic records and run the CLI generator in a temporary profile.

## First use

1. Select **Sign in** for a test account. Vault uses a dedicated CLI profile.
   For two-step login, use the Terminal command shown below and then choose
   **Unlock** in Vault. Treat any session key printed by the CLI as a secret.
2. Select **Sync** to refresh the local cache. Sync before editing, especially
   if you use another client. Changes are submitted through `bw`.
3. Use **Vault → Settings** to turn menu bar access on or off and choose the
   inactivity timeout. Press **⇧⌘L** to lock both views and discard drafts.

```sh
BITWARDENCLI_APPDATA_DIR="$HOME/Library/Application Support/Vault/Bitwarden" bw login
```

## Scope

| Area | Implemented in this preview |
| --- | --- |
| Personal items | Create, view, edit, trash, and restore logins, cards, identities, and secure notes |
| Search | Multi-word matching, favorites, type filters, and a verification-code filter |
| Quick access | Search up to 30 matching logins at a time; copy username, password, or current TOTP code |
| Generator | Passwords and passphrases in the login editor |
| TOTP | Enter a key or `otpauth` URI and copy codes via `bw get totp`; Bitwarden plan restrictions apply |
| Locking | Manual, idle, sleep, and session lock; clipboard clearing after 30 seconds |

Quick access pauses while browsing Trash. The editor supports the first URI
and displays existing custom fields in the detail view. Shared items, reprompt
items, and unsupported record types are excluded. Vault lacks passkey workflows,
AutoFill, Touch ID, attachments, Send, folder management, multiple accounts,
automatic sync, and integrated two-step sign-in. Use the official client for those.

## Architecture

Blood implements search ranking, record eligibility, and timeout policy. SwiftUI
and AppKit provide the interface and lifecycle. A serial worker invokes the
official Bitwarden CLI for account access, encryption, sync, generation, and TOTP.
The [source map](AGENTS.md#project-layout) describes each directory.

Please read [Security](SECURITY.md) and [Contributing](CONTRIBUTING.md).
Released under [MIT](LICENSE). Vault is unaffiliated with Bitwarden.
