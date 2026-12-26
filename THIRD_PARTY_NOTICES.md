# Third-party source and license notices

Vault is licensed under GPL-3.0-only. The original MIT notice is retained in
[LICENSES/Vault-MIT-previous.txt](LICENSES/Vault-MIT-previous.txt); earlier releases
retain the license under which they were published.

- Bitwarden SDK: exact revision [1de9a6a8](https://github.com/bitwarden/sdk-internal/tree/1de9a6a8fa3a2839601cf5b0789cde2611406f2b),
  copyright Bitwarden Inc. and contributors. Vault selects the GPL-3.0-only
  option from the SDK's dual license. [Upstream terms](https://github.com/bitwarden/sdk-internal/blob/1de9a6a8fa3a2839601cf5b0789cde2611406f2b/LICENSE).
  The resolved SDK crates declare GPL-3.0-only OR LicenseRef-Bitwarden-SDK;
  SDK-license-only directories are not linked or redistributed by Vault.
- Rune: [22b484a2](https://github.com/anomalyco/rune/tree/22b484a2f18bfcabee83166f44f3e084381db019), MIT;
  its SVG components retain BSD-3-Clause attribution. Embedded Inter and IBM Plex
  Mono font assets remain separately licensed under SIL OFL 1.1.
- Blood compiler 0.0.22: [Blood](https://github.com/anomalyco/blood), MIT;
  its notices and Unicode license are preserved.
- openwarden 0.1.1: [crate source](https://crates.io/crates/openwarden/0.1.1), Apache-2.0.

The upstream license and notice copies for these direct components are in
[LICENSES](LICENSES/). The exact resolved macOS Apple Silicon dependency
inventory is below; Cargo.lock pins sources and versions. These are dependency
references, not vendored third-party code. Future binary distributions must
also include the full applicable notices/licenses for the actual packaged
dependencies and corresponding source under GPL-3.0 requirements.

| Package | Version | Declared license | Source |
|---|---|---|---|
| aead | 0.6.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| aead-stream | 0.6.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/AEADs) |
| aes | 0.9.4 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/block-ciphers) |
| aes-gcm | 0.11.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/AEADs) |
| aho-corasick | 1.1.5 | Unlicense OR MIT | [source](https://github.com/BurntSushi/aho-corasick) |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | [source](https://github.com/rust-cli/anstyle.git) |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/anyhow) |
| arboard | 3.7.0 | MIT OR Apache-2.0 | [source](https://github.com/1Password/arboard) |
| argon2 | 0.5.3 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/password-hashes/tree/master/argon2) |
| argon2 | 0.6.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/password-hashes) |
| async-trait | 0.1.94 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/async-trait) |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | [source](https://github.com/smol-rs/atomic-waker) |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | [source](https://github.com/cuviper/autocfg) |
| base16ct | 1.0.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| base32 | 0.5.1 | MIT OR Apache-2.0 | [source](https://github.com/andreasots/base32) |
| base64 | 0.22.1 | MIT OR Apache-2.0 | [source](https://github.com/marshallpierce/rust-base64) |
| base64 | 0.23.1 | MIT OR Apache-2.0 | [source](https://github.com/marshallpierce/rust-base64) |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| bcrypt-pbkdf | 0.11.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/password-hashes) |
| bit-set | 0.8.0 | Apache-2.0 OR MIT | [source](https://github.com/contain-rs/bit-set) |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | [source](https://github.com/contain-rs/bit-vec) |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | [source](https://github.com/bitflags/bitflags) |
| bitwarden-api-api | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-api-base | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-api-identity | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-api-key-connector | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-collections | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-core | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-core-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-crypto | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-crypto-primitives | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-encoding | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-error | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-error-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-ffi | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-ffi-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-logging | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-logging-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-managed-settings-types | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-random | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-sensitive-value | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-ssh | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-state | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-state-bridge-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-sync | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-threading | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-uuid | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-uuid-macro | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| bitwarden-vault | 4.0.0 | GPL-3.0-only OR LicenseRef-Bitwarden-SDK | [source](https://github.com/bitwarden/sdk-internal) |
| blake2 | 0.10.6 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| blake2 | 0.11.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| block-padding | 0.4.2 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| blowfish | 0.10.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/block-ciphers) |
| bs58 | 0.5.1 | MIT/Apache-2.0 | [source](https://github.com/Nullus157/bs58-rs) |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/Lokathor/bytemuck) |
| byteorder | 1.5.1 | Unlicense OR MIT | [source](https://github.com/BurntSushi/byteorder) |
| bytes | 1.12.2 | MIT | [source](https://github.com/tokio-rs/bytes) |
| cbc | 0.2.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/block-modes) |
| cc | 1.15.0 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/cc-rs) |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/cfg-if) |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/stream-ciphers) |
| chacha20poly1305 | 0.11.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/AEADs) |
| chrono | 0.4.46 | MIT OR Apache-2.0 | [source](https://github.com/chronotope/chrono) |
| ciborium | 0.2.2 | Apache-2.0 | [source](https://github.com/enarx/ciborium) |
| ciborium-io | 0.2.2 | Apache-2.0 | [source](https://github.com/enarx/ciborium) |
| ciborium-ll | 0.2.2 | Apache-2.0 | [source](https://github.com/enarx/ciborium) |
| cipher | 0.5.3 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| cmov | 0.5.4 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/utils) |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| constant_time_eq | 0.3.1 | CC0-1.0 OR MIT-0 OR Apache-2.0 | [source](https://github.com/cesarb/constant_time_eq) |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | [source](https://github.com/servo/core-foundation-rs) |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | [source](https://github.com/servo/core-foundation-rs) |
| coset | 0.4.2 | Apache-2.0 | [source](https://github.com/google/coset) |
| cpubits | 0.1.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | [source](https://github.com/crossbeam-rs/crossbeam) |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | [source](https://github.com/crossbeam-rs/crossbeam) |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | [source](https://github.com/crossbeam-rs/crossbeam) |
| crypto-bigint | 0.7.12 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/crypto-bigint) |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| crypto-primes | 0.7.2 | Apache-2.0 OR MIT | [source](https://github.com/entropyxyz/crypto-primes) |
| cshake | 0.2.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/XOFs) |
| ctr | 0.10.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/block-modes) |
| ctutils | 0.4.9 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/utils) |
| curve25519-dalek | 5.1.0 | BSD-3-Clause | [source](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/curve25519-dalek) |
| darling | 0.20.11 | MIT | [source](https://github.com/TedDriggs/darling) |
| darling | 0.24.1 | MIT | [source](https://github.com/TedDriggs/darling) |
| darling_core | 0.20.11 | MIT | [source](https://github.com/TedDriggs/darling) |
| darling_core | 0.24.1 | MIT | [source](https://github.com/TedDriggs/darling) |
| darling_macro | 0.20.11 | MIT | [source](https://github.com/TedDriggs/darling) |
| darling_macro | 0.24.1 | MIT | [source](https://github.com/TedDriggs/darling) |
| data-encoding | 2.11.1 | MIT | [source](https://github.com/ia0/data-encoding) |
| data-encoding-macro | 0.1.21 | MIT | [source](https://github.com/ia0/data-encoding) |
| data-encoding-macro-internal | 0.1.19 | MIT | [source](https://github.com/ia0/data-encoding) |
| der | 0.8.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| deranged | 0.5.9 | MIT OR Apache-2.0 | [source](https://github.com/jhpratt/deranged) |
| derive_builder | 0.20.2 | MIT OR Apache-2.0 | [source](https://github.com/colin-kiegel/rust-derive-builder) |
| derive_builder_core | 0.20.2 | MIT OR Apache-2.0 | [source](https://github.com/colin-kiegel/rust-derive-builder) |
| derive_builder_macro | 0.20.2 | MIT OR Apache-2.0 | [source](https://github.com/colin-kiegel/rust-derive-builder) |
| des | 0.9.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/block-ciphers) |
| digest | 0.10.7 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| digest | 0.11.3 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/madsmtm/objc2) |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | [source](https://github.com/yaahc/displaydoc) |
| downcast | 0.11.0 | MIT | [source](https://github.com/fkoep/downcast-rs) |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/dyn-clone) |
| ecdsa | 0.17.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/signatures) |
| ed25519 | 3.0.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/signatures) |
| ed25519-dalek | 3.0.0 | BSD-3-Clause | [source](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek) |
| either | 1.19.0 | MIT OR Apache-2.0 | [source](https://github.com/rayon-rs/either) |
| elliptic-curve | 0.14.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/traits) |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | [source](https://github.com/indexmap-rs/equivalent) |
| errno | 0.3.15 | MIT OR Apache-2.0 | [source](https://github.com/lambda-fairy/rust-errno) |
| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | [source](https://github.com/sfackler/rust-fallible-iterator) |
| fallible-streaming-iterator | 0.1.9 | MIT/Apache-2.0 | [source](https://github.com/sfackler/fallible-streaming-iterator) |
| fancy-regex | 0.20.2 | MIT | [source](https://github.com/fancy-regex/fancy-regex) |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | [source](https://github.com/smol-rs/fastrand) |
| ff | 0.14.0 | MIT/Apache-2.0 | [source](https://github.com/zkcrypto/ff) |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/cc-rs) |
| fnv | 1.0.7 | Apache-2.0 / MIT | [source](https://github.com/servo/rust-fnv) |
| foldhash | 0.2.0 | Zlib | [source](https://github.com/orlp/foldhash) |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | [source](https://github.com/servo/rust-url) |
| fragile | 2.1.0 | Apache-2.0 | [source](https://github.com/mitsuhiko/fragile) |
| futures | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/futures-rs) |
| generic-array | 0.14.7 | MIT | [source](https://github.com/fizyk20/generic-array.git) |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/getrandom) |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/getrandom) |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/getrandom) |
| ghash | 0.6.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/universal-hashes) |
| group | 0.14.0 | MIT/Apache-2.0 | [source](https://github.com/zkcrypto/group) |
| h2 | 0.4.21 | MIT | [source](https://github.com/hyperium/h2) |
| half | 2.7.1 | MIT OR Apache-2.0 | [source](https://github.com/VoidStarKat/half-rs) |
| hashbrown | 0.12.3 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/hashbrown) |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/hashbrown) |
| hashlink | 0.12.3 | MIT OR Apache-2.0 | [source](https://github.com/djc/hashlink) |
| hex | 0.4.3 | MIT OR Apache-2.0 | [source](https://github.com/KokaKiwi/rust-hex) |
| hkdf | 0.13.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/KDFs/) |
| hmac | 0.12.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/MACs) |
| hmac | 0.13.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/MACs) |
| http | 1.6.0 | MIT OR Apache-2.0 | [source](https://github.com/hyperium/http) |
| http-body | 1.1.0 | MIT | [source](https://github.com/hyperium/http-body) |
| http-body-util | 0.1.5 | MIT | [source](https://github.com/hyperium/http-body) |
| httparse | 1.10.1 | MIT OR Apache-2.0 | [source](https://github.com/seanmonstar/httparse) |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hybrid-array) |
| hyper | 1.13.1 | MIT | [source](https://github.com/hyperium/hyper) |
| hyper-rustls | 0.27.11 | Apache-2.0 OR ISC OR MIT | [source](https://github.com/rustls/hyper-rustls) |
| hyper-tls | 0.6.0 | MIT/Apache-2.0 | [source](https://github.com/hyperium/hyper-tls) |
| hyper-util | 0.1.22 | MIT | [source](https://github.com/hyperium/hyper-util) |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | [source](https://github.com/strawlab/iana-time-zone) |
| icu_collections | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_locale_core | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_normalizer | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_properties | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_properties_data | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| icu_provider | 2.4.0 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| ident_case | 1.0.1 | MIT/Apache-2.0 | [source](https://github.com/TedDriggs/ident_case) |
| idna | 1.1.0 | MIT OR Apache-2.0 | [source](https://github.com/servo/rust-url/) |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | [source](https://github.com/hsivonen/idna_adapter) |
| indexmap | 1.9.3 | Apache-2.0 OR MIT | [source](https://github.com/bluss/indexmap) |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | [source](https://github.com/indexmap-rs/indexmap) |
| inout | 0.2.6 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| ipnet | 2.12.3 | MIT OR Apache-2.0 | [source](https://github.com/krisprice/ipnet) |
| itertools | 0.15.0 | MIT OR Apache-2.0 | [source](https://github.com/rust-itertools/itertools) |
| itoa | 1.0.19 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/itoa) |
| jiff | 0.2.46 | Unlicense OR MIT | [source](https://github.com/BurntSushi/jiff) |
| jiff | 1.1.1 | Unlicense OR MIT | [source](https://github.com/BurntSushi/jiff) |
| jiff-core | 0.1.8 | Unlicense OR MIT | [source](https://github.com/BurntSushi/jiff) |
| jiff-core | 1.1.1 | Unlicense OR MIT | [source](https://github.com/BurntSushi/jiff) |
| kdf | 0.1.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/traits) |
| keccak | 0.2.4 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/sponges) |
| kem | 0.3.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/traits) |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang-nursery/lazy-static.rs) |
| libc | 0.2.192 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/libc) |
| libsqlite3-sys | 0.40.0 | MIT | [source](https://github.com/rusqlite/rusqlite) |
| litemap | 0.8.3 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| log | 0.4.35 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/log) |
| matchers | 0.2.0 | MIT | [source](https://github.com/hawkw/matchers) |
| memchr | 2.8.4 | Unlicense OR MIT | [source](https://github.com/BurntSushi/memchr) |
| mime | 0.3.18 | MIT OR Apache-2.0 | [source](https://github.com/hyperium/mime) |
| mime_guess | 2.0.5 | MIT | [source](https://github.com/abonander/mime_guess) |
| mio | 1.2.6 | MIT | [source](https://github.com/tokio-rs/mio) |
| ml-dsa | 0.1.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/signatures) |
| ml-kem | 0.3.8 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/KEMs) |
| mockall | 0.15.0 | MIT OR Apache-2.0 | [source](https://github.com/asomers/mockall) |
| mockall_derive | 0.15.0 | MIT OR Apache-2.0 | [source](https://github.com/asomers/mockall) |
| module-lattice | 0.2.7 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/KEMs) |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | [source](https://github.com/rust-native-tls/rust-native-tls) |
| nu-ansi-term | 0.50.3 | MIT | [source](https://github.com/nushell/nu-ansi-term) |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | [source](https://github.com/rust-num/num-bigint) |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | [source](https://github.com/jhpratt/num-conv) |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | [source](https://github.com/rust-num/num-integer) |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | [source](https://github.com/rust-num/num-traits) |
| objc2 | 0.6.5 | MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-encode | 4.1.0 | MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-foundation | 0.3.2 | MIT | [source](https://github.com/madsmtm/objc2) |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/madsmtm/objc2) |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | [source](https://github.com/matklad/once_cell) |
| openwarden | 0.1.1 | Apache-2.0 | [source](https://github.com/talaagent/openwarden) |
| p256 | 0.14.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| p384 | 0.14.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| p521 | 0.14.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| password-hash | 0.5.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits/tree/master/password-hash) |
| password-hash | 0.6.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| pbkdf2 | 0.13.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/password-hashes) |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | [source](https://github.com/servo/rust-url/) |
| phc | 0.6.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | [source](https://github.com/taiki-e/pin-project-lite) |
| pkcs1 | 0.8.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| pkcs5 | 0.8.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| pkcs8 | 0.11.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/pkg-config-rs) |
| poly1305 | 0.9.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/universal-hashes) |
| polyval | 0.7.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/universal-hashes) |
| potential_utf | 0.1.6 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | [source](https://github.com/jhpratt/powerfmt) |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | [source](https://github.com/cryptocorrosion/cryptocorrosion) |
| predicates | 3.1.4 | MIT OR Apache-2.0 | [source](https://github.com/assert-rs/predicates-rs) |
| predicates-core | 1.0.10 | MIT OR Apache-2.0 | [source](https://github.com/assert-rs/predicates-rs) |
| predicates-tree | 1.0.13 | MIT OR Apache-2.0 | [source](https://github.com/assert-rs/predicates-rs) |
| primefield | 0.14.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| primeorder | 0.14.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/proc-macro2) |
| procwatch | 0.1.0 | MIT | [source](https://crates.io/crates/procwatch) |
| psl | 2.1.284 | MIT/Apache-2.0 | [source](https://github.com/addr-rs/psl) |
| psl-types | 2.0.11 | MIT/Apache-2.0 | [source](https://github.com/addr-rs/psl-types) |
| quote | 1.0.47 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/quote) |
| rand | 0.10.5 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand) |
| rand | 0.9.5 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand) |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand) |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand_core) |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand) |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | [source](https://github.com/rust-random/rand) |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | [source](https://github.com/rust-windowing/raw-window-handle) |
| rayon | 1.12.0 | MIT OR Apache-2.0 | [source](https://github.com/rayon-rs/rayon) |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | [source](https://github.com/rayon-rs/rayon) |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/ref-cast) |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/ref-cast) |
| regex | 1.13.2 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/regex) |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/regex) |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/regex) |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | [source](https://github.com/seanmonstar/reqwest) |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | [source](https://github.com/seanmonstar/reqwest) |
| reqwest-middleware | 0.5.2 | MIT OR Apache-2.0 | [source](https://github.com/TrueLayer/reqwest-middleware) |
| rfc6979 | 0.6.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/signatures) |
| ring | 0.17.14 | Apache-2.0 AND ISC | [source](https://github.com/briansmith/ring) |
| rsa | 0.10.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/RSA) |
| rune | 0.0.1 | MIT | [source](https://crates.io/crates/rune) |
| rune-a11y | 0.0.1 | MIT | [source](https://crates.io/crates/rune-a11y) |
| rune-alloc | 0.1.0 | MIT | [source](https://crates.io/crates/rune-alloc) |
| rune-codecs | 0.1.0 | MIT | [source](https://crates.io/crates/rune-codecs) |
| rune-core | 0.0.1 | MIT | [source](https://crates.io/crates/rune-core) |
| rune-cpu-boot | 0.0.1 | MIT | [source](https://crates.io/crates/rune-cpu-boot) |
| rune-deflate | 0.1.0 | MIT | [source](https://crates.io/crates/rune-deflate) |
| rune-devtools | 0.0.1 | MIT | [source](https://crates.io/crates/rune-devtools) |
| rune-edit | 0.0.1 | MIT | [source](https://crates.io/crates/rune-edit) |
| rune-el | 0.0.1 | MIT | [source](https://crates.io/crates/rune-el) |
| rune-font | 0.1.0 | MIT | [source](https://crates.io/crates/rune-font) |
| rune-gpu | 0.0.1 | MIT | [source](https://crates.io/crates/rune-gpu) |
| rune-host | 0.0.1 | MIT | [source](https://crates.io/crates/rune-host) |
| rune-image | 0.0.1 | MIT | [source](https://crates.io/crates/rune-image) |
| rune-jpeg | 0.1.0 | MIT | [source](https://crates.io/crates/rune-jpeg) |
| rune-json | 0.1.0 | MIT | [source](https://crates.io/crates/rune-json) |
| rune-justify | 0.1.0 | MIT | [source](https://crates.io/crates/rune-justify) |
| rune-layout | 0.0.1 | MIT | [source](https://crates.io/crates/rune-layout) |
| rune-media-av | 0.0.1 | MIT | [source](https://crates.io/crates/rune-media-av) |
| rune-media-surface | 0.0.1 | MIT | [source](https://crates.io/crates/rune-media-surface) |
| rune-motion | 0.1.0 | MIT | [source](https://crates.io/crates/rune-motion) |
| rune-objc | 0.1.0 | MIT | [source](https://crates.io/crates/rune-objc) |
| rune-paint | 0.0.1 | MIT | [source](https://crates.io/crates/rune-paint) |
| rune-present | 0.0.1 | MIT | [source](https://crates.io/crates/rune-present) |
| rune-preview | 0.0.1 | MIT | [source](https://crates.io/crates/rune-preview) |
| rune-render-core | 0.0.1 | MIT | [source](https://crates.io/crates/rune-render-core) |
| rune-render-fx | 0.0.1 | MIT | [source](https://crates.io/crates/rune-render-fx) |
| rune-runtime | 0.0.1 | MIT | [source](https://crates.io/crates/rune-runtime) |
| rune-runtime-a11y | 0.0.1 | MIT | [source](https://crates.io/crates/rune-runtime-a11y) |
| rune-runtime-paint | 0.0.1 | MIT | [source](https://crates.io/crates/rune-runtime-paint) |
| rune-shape | 0.0.1 | MIT | [source](https://crates.io/crates/rune-shape) |
| rune-shell | 0.0.1 | MIT | [source](https://crates.io/crates/rune-shell) |
| rune-spell | 0.0.1 | MIT | [source](https://crates.io/crates/rune-spell) |
| rune-staging | 0.0.1 | MIT | [source](https://crates.io/crates/rune-staging) |
| rune-svg | 0.0.1 | MIT AND BSD-3-Clause | [source](https://crates.io/crates/rune-svg) |
| rune-text | 0.0.1 | MIT | [source](https://crates.io/crates/rune-text) |
| rune-text-fonts | 0.0.1 | MIT AND OFL-1.1 | [source](https://crates.io/crates/rune-text-fonts) |
| rune-text-raster | 0.0.1 | MIT | [source](https://crates.io/crates/rune-text-raster) |
| rune-text-types | 0.0.1 | MIT | [source](https://crates.io/crates/rune-text-types) |
| rune-transfer | 0.0.1 | MIT | [source](https://crates.io/crates/rune-transfer) |
| rune-unicode | 0.1.0 | MIT | [source](https://crates.io/crates/rune-unicode) |
| rune-vector | 0.0.1 | MIT | [source](https://crates.io/crates/rune-vector) |
| rune-webp | 0.1.0 | MIT | [source](https://crates.io/crates/rune-webp) |
| rune-wgsl | 0.0.1 | MIT | [source](https://crates.io/crates/rune-wgsl) |
| rune-wgsl-gpu | 0.0.1 | MIT | [source](https://crates.io/crates/rune-wgsl-gpu) |
| rune-window | 0.0.1 | MIT | [source](https://crates.io/crates/rune-window) |
| rusqlite | 0.43.0 | MIT | [source](https://github.com/rusqlite/rusqlite) |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | [source](https://github.com/djc/rustc-version-rs) |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [source](https://github.com/bytecodealliance/rustix) |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | [source](https://github.com/rustls/rustls) |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | [source](https://github.com/rustls/pki-types) |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | [source](https://github.com/rustls/rustls-platform-verifier) |
| rustls-webpki | 0.103.17 | ISC | [source](https://github.com/rustls/webpki) |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | [source](https://github.com/dtolnay/ryu) |
| salsa20 | 0.11.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/stream-ciphers) |
| schemars | 0.9.0 | MIT | [source](https://github.com/GREsau/schemars) |
| schemars | 1.2.3 | MIT | [source](https://github.com/GREsau/schemars) |
| schemars_derive | 1.2.3 | MIT | [source](https://github.com/GREsau/schemars) |
| scrypt | 0.12.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/password-hashes) |
| sec1 | 0.8.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| secrecy | 0.10.3 | Apache-2.0 OR MIT | [source](https://github.com/iqlusioninc/crates/tree/main/secrecy) |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | [source](https://github.com/kornelski/rust-security-framework) |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | [source](https://github.com/kornelski/rust-security-framework) |
| semver | 1.0.28 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/semver) |
| serde | 1.0.230 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/serde) |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/bytes) |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/serde) |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/serde) |
| serde_derive_internals | 0.30.0 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/serde) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | [source](https://github.com/serde-rs/json) |
| serde_qs | 1.1.3 | MIT/Apache-2.0 | [source](https://github.com/samscott89/serde_qs) |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/serde-repr) |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | [source](https://github.com/nox/serde_urlencoded) |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | [source](https://github.com/jonasbb/serde_with/) |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | [source](https://github.com/jonasbb/serde_with/) |
| serdect | 0.4.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| sha3 | 0.12.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/hashes) |
| shake | 0.1.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/XOFs) |
| sharded-slab | 0.1.7 | MIT | [source](https://github.com/hawkw/sharded-slab) |
| shlex | 2.0.1 | MIT OR Apache-2.0 | [source](https://github.com/comex/rust-shlex) |
| signature | 3.0.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/traits) |
| slab | 0.4.12 | MIT | [source](https://github.com/tokio-rs/slab) |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | [source](https://github.com/smallvec/smallvec) |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | [source](https://github.com/rust-lang/socket2) |
| spki | 0.8.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/formats) |
| sponge-cursor | 0.1.0 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/utils) |
| ssh-cipher | 0.4.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/SSH) |
| ssh-derive | 0.4.2 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/SSH) |
| ssh-encoding | 0.4.3 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/SSH) |
| ssh-key | 0.7.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/SSH) |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | [source](https://github.com/storyyeller/stable_deref_trait) |
| strsim | 0.11.1 | MIT | [source](https://github.com/rapidfuzz/strsim-rs) |
| subtle | 2.6.1 | BSD-3-Clause | [source](https://github.com/dalek-cryptography/subtle) |
| syn | 2.0.119 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/syn) |
| syn | 3.0.10 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/syn) |
| sync_wrapper | 1.0.3 | Apache-2.0 | [source](https://github.com/Actyx/sync_wrapper) |
| synstructure | 0.14.0 | MIT | [source](https://github.com/mystor/synstructure) |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | [source](https://github.com/Stebalien/tempfile) |
| termtree | 0.5.1 | MIT | [source](https://github.com/rust-cli/termtree) |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/thiserror) |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | [source](https://github.com/dtolnay/thiserror) |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | [source](https://github.com/Amanieu/thread_local-rs) |
| time | 0.3.55 | MIT OR Apache-2.0 | [source](https://github.com/time-rs/time) |
| time-core | 0.1.9 | MIT OR Apache-2.0 | [source](https://github.com/time-rs/time) |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | [source](https://github.com/time-rs/time) |
| tinystr | 0.8.5 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | [source](https://github.com/Lokathor/tinyvec) |
| tokio | 1.55.0 | MIT | [source](https://github.com/tokio-rs/tokio) |
| tokio-macros | 2.7.2 | MIT | [source](https://github.com/tokio-rs/tokio) |
| tokio-native-tls | 0.3.1 | MIT | [source](https://github.com/tokio-rs/tls) |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | [source](https://github.com/rustls/tokio-rustls) |
| tokio-util | 0.7.20 | MIT | [source](https://github.com/tokio-rs/tokio) |
| totp-rs | 5.7.2 | MIT | [source](https://github.com/constantoine/totp-rs) |
| tower | 0.5.3 | MIT | [source](https://github.com/tower-rs/tower) |
| tower-http | 0.6.11 | MIT | [source](https://github.com/tower-rs/tower-http) |
| tower-layer | 0.3.3 | MIT | [source](https://github.com/tower-rs/tower) |
| tower-service | 0.3.3 | MIT | [source](https://github.com/tower-rs/tower) |
| tracing | 0.1.45 | MIT | [source](https://github.com/tokio-rs/tracing) |
| tracing-attributes | 0.1.32 | MIT | [source](https://github.com/tokio-rs/tracing) |
| tracing-core | 0.1.37 | MIT | [source](https://github.com/tokio-rs/tracing) |
| tracing-log | 0.2.0 | MIT | [source](https://github.com/tokio-rs/tracing) |
| tracing-subscriber | 0.3.24 | MIT | [source](https://github.com/tokio-rs/tracing) |
| try-lock | 0.2.5 | MIT | [source](https://github.com/seanmonstar/try-lock) |
| typenum | 1.20.1 | MIT OR Apache-2.0 | [source](https://github.com/paholg/typenum) |
| unicase | 2.10.0 | MIT OR Apache-2.0 | [source](https://github.com/seanmonstar/unicase) |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | [source](https://github.com/dtolnay/unicode-ident) |
| universal-hash | 0.6.1 | MIT OR Apache-2.0 | [source](https://github.com/RustCrypto/traits) |
| untrusted | 0.9.0 | ISC | [source](https://github.com/briansmith/untrusted) |
| url | 2.5.9 | MIT OR Apache-2.0 | [source](https://github.com/servo/rust-url) |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | [source](https://github.com/hsivonen/utf8_iter) |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | [source](https://github.com/hsivonen/utf_types) |
| uuid | 1.30.0 | Apache-2.0 OR MIT | [source](https://github.com/uuid-rs/uuid) |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | [source](https://github.com/mcgoo/vcpkg-rs) |
| version_check | 0.9.5 | MIT/Apache-2.0 | [source](https://github.com/SergioBenitez/version_check) |
| want | 0.3.2 | MIT | [source](https://github.com/seanmonstar/want) |
| wnaf | 0.14.1 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/elliptic-curves) |
| writeable | 0.6.4 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| xaes-256-gcm | 0.1.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/AEADs) |
| yoke | 0.8.4 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| yoke-derive | 0.8.4 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | [source](https://github.com/google/zerocopy) |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | [source](https://github.com/google/zerocopy) |
| zerofrom | 0.1.8 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/utils) |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | [source](https://github.com/RustCrypto/utils) |
| zeroizing-alloc | 0.1.1 | MIT OR Apache-2.0 | [source](https://github.com/1Password/zeroizing-alloc) |
| zerotrie | 0.2.5 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zerovec | 0.11.9 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zerovec-derive | 0.11.7 | Unicode-3.0 | [source](https://github.com/unicode-org/icu4x) |
| zmij | 1.0.23 | MIT | [source](https://github.com/dtolnay/zmij) |
| zxcvbn | 3.1.2 | MIT | [source](https://github.com/shssoichiro/zxcvbn-rs) |
