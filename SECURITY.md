# Security

Report vulnerabilities through [GitHub private vulnerability reporting](https://github.com/mohammadhprp/Vault/security/advisories/new).
Provide reproduction steps with synthetic data, the affected commit, and your
macOS, Blood, and CLI versions. Never include a real vault, credentials, session
keys, TOTP seeds, raw CLI output, or screenshots of private data.

## Preview limitations

Vault has no audited or production-supported release. Use disposable accounts.
Only the latest `main` branch receives fixes.

- The app trusts the local Homebrew `bw` executable and its runtime. It is
  ad hoc signed, unsandboxed, and has no protection against a compromised Mac.
- The CLI owns its persistent cache in `~/Library/Application Support/Vault/Bitwarden`.
  Signing out and locking are separate operations. Locking leaves this profile on disk.
- The master password and session key are passed to child processes through
  environment variables. Processes capable of inspecting those environments
  could read them. New and edited item payloads go through standard input.
- `bw list items` returns decrypted records before Vault filters them. Supported
  records remain in memory while unlocked. Hiding restricted records in the UI
  does not prevent the CLI from decrypting them. Swift and the CLI may retain
  memory after lock. Secure erasure is unverified.
- Lock clears app state and ignores late responses. A running CLI process can
  finish a write after lock. CLI locking is queued and best effort. Sync manually;
  concurrent edits across clients can result in lost changes.
- The clipboard is shared with other apps. The concealed marker and delayed
  clearing cannot prevent clipboard managers, other devices, or apps from
  retaining copies. A crash can leave copied text on the clipboard.
