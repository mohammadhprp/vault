# Working on Vault

Vault is an experimental macOS client for personal Bitwarden accounts. Read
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

- `Core/` contains Blood policy and search functions. Keep the exported C ABI small.
- `Sources/App/` owns session state and the macOS lifecycle.
- `Sources/Bitwarden/` is the only layer that may launch `bw`.
- `Sources/Models/` maps CLI responses to app types.
- `Sources/Views/` contains SwiftUI views. Route actions through the shared model.
- `Tests/` covers the Swift/Blood boundary. Keep Blood unit tests next to their functions.
- `Resources/` contains bundle metadata. `.build/` and `.blood/` are local outputs.

## Workflow

1. Inspect the working tree. Preserve unrelated edits.
2. Run `blood test` while iterating on the core. Run `make format` after Swift edits.
3. Run `make test build` and `git diff --check` before submitting changes.
4. For UI changes, smoke-test the relevant flow with synthetic data. Report anything untested.
5. Inspect the staged diff and file list for secrets and generated files before committing.

## Security rules

Use disposable profiles and synthetic records. Never inspect a contributor's real
vault, print CLI output containing secrets, or put credentials in command arguments.
Preserve unknown item fields and reject unsupported access policies. Check both
the main window and menu bar on lock, including outstanding asynchronous work.
Keep cryptography in the official CLI. Report vulnerabilities privately.
