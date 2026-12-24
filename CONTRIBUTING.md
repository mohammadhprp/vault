# Contributing to vault

Start with the [build instructions](README.md#build-and-run). Discuss substantial
changes in an issue before opening a pull request. Send security findings through
the [private reporting process](SECURITY.md).

## Commit messages

Use `feat(topic): message` for every commit. For example, `feat(search): wrap to the first match`.
See [AGENTS.md](AGENTS.md#commit-messages) for the full convention.

## Development

1. Fork the repository, clone your fork, and create a branch from `main`.
2. Keep the change focused. Add a regression test for behavior changes.
3. Run `make format`, `make test build`, and `git diff --check`.
4. For UI work, try the main window and menu bar with a disposable test account.
   Lock while a request is running and confirm that results stay hidden.
5. Review the diff for local files and sensitive data. Push your branch and open
   a pull request against `main`.

Use the commit convention for your pull request title. Describe the problem,
your approach, tests run, and any unverified behavior. Call out changes to API
requests, permissions, credential handling, or data written to Bitwarden.
Use synthetic examples in screenshots, issues, and fixtures.

Contributions are distributed under the project's [MIT license](LICENSE).

## Release builds

Maintainers run `make test package` on Apple silicon. Set `VAULT_UPDATE_KEY`
to the private key matching `assets/update-signers`. Keep the private key
outside the repository and back it up securely. The default local path is
`~/.local/share/vault-release/signing`. Publish `vault.dmg`, `vault.zip`,
both `.sha256` files and `vault.zip.sig` together under `v<Cargo version>`.
The updater accepts stable three-part versions only.
