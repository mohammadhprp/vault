# Working on vault

`vault` is an experimental macOS client for personal Bitwarden accounts. Read
[SECURITY.md](SECURITY.md) before changing authentication, storage, or clipboard behavior.

## Commit messages

Use `feat(topic): message` for **every** commit, including fixes, tests, refactors,
documentation, and build changes.

- Use a short lowercase topic, with hyphens between words if needed.
- Start the message with an imperative verb. Describe the observable change.
- Keep the subject under 72 characters and omit the final period.
- Use an optional body after a blank line to explain motivation, tradeoffs, or tests.
- Keep each commit focused. Use the same convention for pull request titles.

Examples:

```text
feat(search): wrap to the first match
feat(menu-bar): clear the query when quick access closes
feat(docs): explain two-step login
feat(tests): cover locked sessions
```

## Project layout

- `src/core/` contains Blood policies, sibling tests and Rust bindings. Keep the C ABI small.
- `src/app/` owns the Rune windows, menu bar, session and interaction tests.
- `src/bitwarden/` handles HTTPS, authentication, encryption and personal items.
- `src/otp.rs` generates verification codes locally.
- `assets/` contains the icon and bundle metadata. `scripts/bundle.sh` packages `dist/vault.app`.

## Workflow

1. Inspect the working tree. Preserve unrelated edits.
2. Run `blood test` while iterating on the core. Run `make format` after Rust edits.
3. Run `make test build` and `git diff --check` before submitting changes.
4. For UI changes, smoke-test the relevant flow with synthetic data. Report anything untested.
5. Inspect the staged diff and file list for secrets and generated files before committing.

## Security rules

Use disposable accounts and synthetic records. Never inspect a contributor's real
vault, print authentication responses, or put credentials in command arguments.
Preserve unknown item fields and reject unsupported access policies. Check both
the main window and menu bar on lock, including outstanding asynchronous work.
Use established cryptographic libraries. Report vulnerabilities privately.
