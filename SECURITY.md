# Security

[Report vulnerabilities privately](https://github.com/mohammadhprp/vault/security/advisories/new).
Include the commit, macOS version and reproduction steps using synthetic data.
Never attach credentials, verification codes, tokens, raw responses or vault data.

Only `main` receives fixes. This preview is unaudited, unsandboxed and locally
ad hoc signed by default. Use a disposable account.

## What stays on the Mac

- The app stores a device identifier in
  `~/Library/Application Support/io.github.mohammadhprp.vault/device`.
  Keychain stores the account email, region, key derivation settings, wrapped
  user key and encrypted refresh token. The app does not intentionally persist
  master passwords, access tokens or decrypted records. Signing out deletes
  the local Keychain entry. Use Bitwarden to revoke sessions remotely.
- An optional PIN protects an in-memory copy of the user key with Argon2id.
  A restart removes it. A short PIN is weaker than a strong master password;
  app-level attempt limits cannot protect against a memory dump.
- Lock retains the most recent encrypted ciphers and folders in memory for
  read-only access. Changes made elsewhere, including revoked access, may
  remain unseen until sync. Sign out or quit to discard the snapshot.
- Website icons are opt-in. Enabling them sends login hostnames to the
  regional Bitwarden icon service. Icons are cached in memory until lock.
- `openwarden` handles V1 key derivation and encryption. The local native preview uses a pinned official Bitwarden SDK to verify
  the authenticated V1 or signed V2 account state and strictly decrypt personal
  items. It never rekeys an account. The SDK creates, edits, soft-deletes,
  and restores supported personal items and creates/renames folders; unknown
  or unsupported edits fail closed. Existing records are checked against the
  current authenticated account state and revision before writes. Folder and
  trash changes do not provide atomic server revision protection. Tokens and
  keys are never persisted. Lock discards decrypted records and the active SDK
  client; the refresh credential is sealed using the user key, in memory only.
  Unlock requires verifying the master password and then syncing online.
  Sign-out discards the resume envelope. PIN and offline native unlock are
  disabled. Synthetic V1/V2 tests cover writes; real writes remain unverified. Authentication uses HTTPS and a password-derived hash. V1
  verification retains the derived hash and wrapping key; native SDK verification retains
  the master password in an in-memory secret until initialization or cancellation.
  Secure erasure of all copies, including SDK internals, is unverified.
- The SDK dependency offers GPL-3.0-only or Bitwarden's SDK license. Vault
  selects GPL-3.0-only; see [third-party notices](THIRD_PARTY_NOTICES.md).
  Binary distributions require corresponding source and complete notices.
  This is not a production security audit.
- Both windows share a session. Closing the main window keeps it active.
  Online unlock fetches a fresh snapshot. Read-only automatic sync runs every
  three minutes while unlocked, pauses during editing, and backs off on errors.
  Lock drops pending responses; an HTTP request already sent may still finish.
  Lock manually with ⌘L before leaving the Mac. Idle timeout, sleep and screen
  lock also trigger locking. In-flight writes may complete after locking.
- Clipboard clearing after 30 seconds is best effort. Other apps, clipboard
  managers or devices can retain copies. A crash may leave clipboard data intact.

Sync before editing. Revision checks cannot prevent every concurrent change.
Keep an independent backup before testing writes.

## Updates

The packaged app contacts GitHub at startup using a separate HTTPS client.
It checks stable release versions, verifies the ZIP with a pinned Ed25519
public key before extraction, and checks the bundle ID, version and code
signature. Installation requires confirmation. The update signature is
independent of Apple Developer ID signing and notarization.
