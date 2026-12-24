# Security

[Report vulnerabilities privately](https://github.com/mohammadhprp/vault/security/advisories/new).
Include the commit, macOS version and reproduction steps using synthetic data.
Never attach credentials, verification codes, tokens, raw responses or vault data.

Only `main` receives fixes. This preview is unaudited, unsandboxed and locally
ad hoc signed by default. Use a disposable account.

## What stays on the Mac

- The app stores a device identifier in
  `~/Library/Application Support/io.github.mohammadhprp.vault/device`.
  It does not intentionally persist access tokens or decrypted vault records.
- `openwarden` handles key derivation and encryption. Authentication uses
  HTTPS and a password-derived hash. The master password remains in memory
  during verification. Secure erasure of all memory copies is unverified.
- Both windows share a session. Closing the main window keeps it active.
  Lock manually with ⌘L before leaving the Mac. Idle timeout, sleep and screen
  lock also trigger locking. In-flight writes may complete after locking.
- Clipboard clearing after 30 seconds is best effort. Other apps, clipboard
  managers or devices can retain copies. A crash may leave clipboard data intact.

Sync before editing. Revision checks cannot prevent every concurrent change.
Keep an independent backup before testing writes.
