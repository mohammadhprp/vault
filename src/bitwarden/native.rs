//! Native SDK compatibility path for authenticated Bitwarden V1 and V2 accounts.
//! This read-only path is separate from the older writable saved-session adapter.
mod mutations;
mod resume;
pub use resume::NativeResume;
mod tokens;
use super::*;
use bitwarden_api_api::models::SyncResponseModel;
use bitwarden_api_identity::models::{KdfType, PasswordPreloginResponseModel};
use bitwarden_core::auth::ClientManagedTokenHandler;
use bitwarden_core::client::encryption_settings::EncryptionSettingsError;
use bitwarden_core::key_management::{
    MasterPasswordAuthenticationData, MasterPasswordError, UserDecryptionData,
    account_cryptographic_state::{
        AccountKeysResponseParseError, WrappedAccountCryptographicState,
    },
    crypto::{InitUserCryptoMethod, InitUserCryptoRequest},
};
use bitwarden_core::key_management::{PrivateKeySlotId, SymmetricKeySlotId};
use bitwarden_core::{Client as SdkClient, ClientSettings, DeviceType};
use bitwarden_crypto::{EncString as SdkEncString, Kdf as SdkKdf, SymmetricKeyAlgorithm};
use bitwarden_vault::{
    Cipher, CipherRepromptType, CipherView, Folder as SdkFolder, VaultClientExt,
};
#[cfg(not(test))]
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{
    collections::{BTreeMap, HashMap},
    num::NonZeroU32,
    sync::{Arc, OnceLock},
};
use tokens::MemoryTokens;
use zeroize::Zeroize;

pub(super) const READ_ONLY: &str = "Native SDK preview is read-only. Use Bitwarden to edit items.";

// The SDK revision is pinned and supports V2 signed security state and cipher formats.
// This is a protocol compatibility declaration, not the app's release number.
pub(super) const V2_COMPAT_VERSION: &str = "2026.11.0";

fn runtime() -> Result<&'static tokio::runtime::Runtime> {
    static RUNTIME: OnceLock<Option<tokio::runtime::Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
        .ok_or(NETWORK)
}

fn validate_kdf(kdf: &SdkKdf) -> Result<()> {
    let legacy = match kdf {
        SdkKdf::PBKDF2 { iterations } => Kdf::Pbkdf2 {
            iterations: iterations.get(),
        },
        SdkKdf::Argon2id {
            iterations,
            memory,
            parallelism,
        } => Kdf::Argon2id {
            iterations: iterations.get(),
            memory_mib: memory.get(),
            parallelism: parallelism.get(),
        },
    };
    KdfPolicy::default()
        .check(&legacy)
        .map_err(|_| "Account key settings outside supported limits.")
}
// A one-line private diagnostic contains only an allowlisted stage code. It
// intentionally never serializes Identity/Sync responses or SDK error payloads.
#[cfg(test)]
fn record_stage(_stage: &str) {}
#[cfg(not(test))]
fn record_stage(stage: &str) {
    let dir = support();
    if std::fs::create_dir_all(&dir).is_ok()
        && let Ok(mut file) = tempfile::NamedTempFile::new_in(&dir)
        && file.write_all(stage.as_bytes()).is_ok()
    {
        let _ = file.persist(dir.join("v2-stage.txt"));
    }
}
fn record_missing(stage: &'static str, field: &'static str, message: &'static str) -> &'static str {
    // The SDK supplies static names from its response models, never data values.
    if field.len() <= 120
        && field
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    {
        record_stage(&format!("{stage} missing field: {field}"));
    } else {
        record_stage(stage);
    }
    message
}
#[cfg(test)]
fn record_wire_shape(_keys: &Value, _unlock: &Value) {}
#[cfg(not(test))]
fn record_wire_shape(keys: &Value, unlock: &Value) {
    fn kind(value: Option<&Value>) -> &'static str {
        match value {
            None => "missing",
            Some(Value::Null) => "null",
            Some(Value::Object(_)) => "object",
            Some(Value::Array(_)) => "array",
            Some(Value::String(_)) => "string",
            Some(Value::Number(_)) => "number",
            Some(Value::Bool(_)) => "boolean",
        }
    }
    let pair = wire_field(
        keys,
        "publicKeyEncryptionKeyPair",
        "PublicKeyEncryptionKeyPair",
    );
    let signing = wire_field(keys, "signatureKeyPair", "SignatureKeyPair");
    let security = wire_field(keys, "securityState", "SecurityState");
    let private_key =
        pair.and_then(|pair| wire_field(pair, "wrappedPrivateKey", "WrappedPrivateKey"));
    let shape = json!({
        "publicKeyEncryptionKeyPair": kind(pair),
        "wrappedPrivateKey": kind(private_key),
        "privateKeyUsesCoseEncoding": private_key.and_then(Value::as_str).is_some_and(|s| s.starts_with("7.")),
        "signedPublicKey": kind(pair.and_then(|pair| wire_field(pair, "signedPublicKey", "SignedPublicKey"))),
        "signatureKeyPair": kind(signing),
        "wrappedSigningKey": kind(signing.and_then(|pair| wire_field(pair, "wrappedSigningKey", "WrappedSigningKey"))),
        "securityState": kind(security),
        "signedSecurityState": kind(security.and_then(|state| wire_field(state, "securityState", "SecurityState"))),
        "masterKeyEncryptedUserKey": kind(wire_field(unlock, "masterKeyEncryptedUserKey", "MasterKeyEncryptedUserKey")),
        "masterKeyWrappedUserKey": kind(wire_field(unlock, "masterKeyWrappedUserKey", "MasterKeyWrappedUserKey")),
        "kdf": kind(wire_field(unlock, "kdf", "Kdf")),
        "salt": kind(wire_field(unlock, "salt", "Salt")),
        "containedKeyId": kind(wire_field(unlock, "containedKeyId", "ContainedKeyId"))
    });
    let dir = support();
    if let Ok(mut file) = tempfile::NamedTempFile::new_in(&dir)
        && file.write_all(shape.to_string().as_bytes()).is_ok()
    {
        let _ = file.persist(dir.join("v2-wire-shape.json"));
    }
}
fn stage_error(stage: &'static str, message: &'static str) -> &'static str {
    record_stage(stage);
    message
}
fn account_key_error(error: AccountKeysResponseParseError) -> &'static str {
    match error {
        AccountKeysResponseParseError::MissingField(field) => {
            record_missing("V2-K1", field.0, "V2 account key field is missing [K1].")
        }
        AccountKeysResponseParseError::MalformedField => {
            stage_error("V2-K2", "V2 account key format is unsupported [K2].")
        }
        AccountKeysResponseParseError::InconsistentState => {
            stage_error("V2-K3", "V2 account key state is inconsistent [K3].")
        }
    }
}
fn unlock_error(error: MasterPasswordError) -> &'static str {
    match error {
        MasterPasswordError::MissingField(field) => {
            record_missing("V2-U1", field.0, "V2 unlock field is missing [U1].")
        }
        MasterPasswordError::EncryptionKeyMalformed => {
            stage_error("V2-U2", "V2 wrapped key format is unsupported [U2].")
        }
        MasterPasswordError::KdfMalformed | MasterPasswordError::InvalidKdfConfiguration => {
            stage_error("V2-U3", "V2 unlock key settings are unsupported [U3].")
        }
        MasterPasswordError::KeyIdMalformed => {
            stage_error("V2-U4", "V2 key identifier format is unsupported [U4].")
        }
        _ => stage_error("V2-U5", "V2 unlock data was rejected [U5]."),
    }
}
fn sdk_unlock_error(error: EncryptionSettingsError) -> &'static str {
    match error {
        EncryptionSettingsError::Crypto(error) => {
            let stage = match error {
                bitwarden_crypto::CryptoError::WrongCoseKeyId => "V2-S1-key-id",
                bitwarden_crypto::CryptoError::WrongKeyType => "V2-S1-key-type",
                bitwarden_crypto::CryptoError::InvalidKeyLen => "V2-S1-key-length",
                bitwarden_crypto::CryptoError::InvalidKey => "V2-S1-invalid-key",
                bitwarden_crypto::CryptoError::KeyDecrypt => "V2-S1-key-decrypt",
                bitwarden_crypto::CryptoError::Decrypt => "V2-S1-decrypt",
                bitwarden_crypto::CryptoError::InsufficientKdfParameters => "V2-S1-kdf",
                _ => "V2-S1",
            };
            stage_error(stage, "V2 master key verification failed [S1].")
        }
        EncryptionSettingsError::CryptoInitialization => {
            stage_error("V2-S2", "V2 signed account state was rejected [S2].")
        }
        _ => stage_error("V2-S3", "V2 local cryptographic setup failed [S3]."),
    }
}
const RECORDS_UNREADABLE: &str = "V2 records could not be verified [R1].";

const PRELOGIN_FORMAT: &str = "Unsupported Bitwarden prelogin key settings.";
const ACCOUNT_FORMAT: &str = "Unsupported Bitwarden account encryption data.";
const SYNC_FORMAT: &str = "Unsupported Bitwarden sync response.";

fn prelogin_parameters(
    pre: PasswordPreloginResponseModel,
    email: &str,
) -> Result<(SdkKdf, String)> {
    // The official SDK wire model deliberately supports both styles. The hosted
    // service can still return the flat legacy KDF metadata even from the modern
    // endpoint. This is authentication metadata only, not a V1 encryption downgrade.
    let (kind, iterations, memory, parallelism) = if let Some(settings) = pre.kdf_settings {
        if pre.kdf.is_some_and(|v| v != settings.kdf_type)
            || pre.kdf_iterations.is_some_and(|v| v != settings.iterations)
            || pre.kdf_memory.is_some_and(|v| settings.memory != Some(v))
            || pre
                .kdf_parallelism
                .is_some_and(|v| settings.parallelism != Some(v))
        {
            return Err(PRELOGIN_FORMAT);
        }
        (
            settings.kdf_type,
            settings.iterations,
            settings.memory,
            settings.parallelism,
        )
    } else {
        (
            pre.kdf.ok_or(PRELOGIN_FORMAT)?,
            pre.kdf_iterations.ok_or(PRELOGIN_FORMAT)?,
            pre.kdf_memory,
            pre.kdf_parallelism,
        )
    };
    let nz = |value: i32| {
        u32::try_from(value)
            .ok()
            .and_then(NonZeroU32::new)
            .ok_or(PRELOGIN_FORMAT)
    };
    let iterations = nz(iterations)?;
    let kdf = match kind {
        KdfType::PBKDF2_SHA256 => SdkKdf::PBKDF2 { iterations },
        KdfType::Argon2id => SdkKdf::Argon2id {
            iterations,
            memory: nz(memory.ok_or(PRELOGIN_FORMAT)?)?,
            parallelism: nz(parallelism.ok_or(PRELOGIN_FORMAT)?)?,
        },
        _ => return Err(PRELOGIN_FORMAT),
    };
    validate_kdf(&kdf)?;
    let salt = pre.salt.unwrap_or_else(|| email.trim().to_lowercase());
    if salt.is_empty() || salt.len() > 1024 {
        return Err(PRELOGIN_FORMAT);
    }
    Ok((kdf, salt))
}

pub(super) struct Pending {
    password: SecretString,
    kdf: SdkKdf,
    sdk: SdkClient,
    tokens: Arc<MemoryTokens>,
}
fn sdk_client(settings: Option<ClientSettings>) -> Result<(SdkClient, Arc<MemoryTokens>)> {
    let tokens = Arc::new(MemoryTokens::default());
    let sdk = runtime()?.block_on(async {
        SdkClient::new_with_token_handler(settings, ClientManagedTokenHandler::new(tokens.clone()))
    });
    Ok((sdk, tokens))
}

#[cfg(test)]
pub(super) fn fixture_pending() -> Pending {
    let (sdk, tokens) = sdk_client(None).unwrap();
    Pending {
        password: SecretString::from("fixture only"),
        kdf: SdkKdf::PBKDF2 {
            iterations: NonZeroU32::new(100_000).unwrap(),
        },
        sdk,
        tokens,
    }
}

pub(super) fn login(
    email: String,
    password: SecretString,
    eu: bool,
    id: String,
) -> Result<Response> {
    let domain = if eu { "bitwarden.eu" } else { "bitwarden.com" };
    let identity = format!("https://identity.{domain}");
    let api = format!("https://api.{domain}");
    let client = client_with_version(V2_COMPAT_VERSION)?;
    let response = client
        .post(format!("{identity}/accounts/prelogin/password"))
        .json(&json!({"email": email}))
        .send()
        .map_err(|_| NETWORK)?;
    if response.status().as_u16() == 429 {
        return Err("Too many attempts. Wait before trying again.");
    }
    let pre = response
        .error_for_status()
        .map_err(|_| "Bitwarden rejected modern prelogin.")?
        .json::<PasswordPreloginResponseModel>()
        .map_err(|_| PRELOGIN_FORMAT)?;
    let (kdf, salt) = prelogin_parameters(pre, &email)?;
    let authentication =
        MasterPasswordAuthenticationData::derive(password.expose_secret(), &kdf, &salt)
            .map_err(|_| CRYPTO)?;
    let hash = SecretString::from(
        authentication
            .master_password_authentication_hash
            .to_string(),
    );
    let (sdk, tokens) = sdk_client(Some(ClientSettings {
        identity_url: identity,
        api_url: api,
        device_type: DeviceType::MacOsDesktop,
        device_identifier: Some(id.clone()),
        bitwarden_client_version: Some(V2_COMPAT_VERSION.into()),
        user_agent: concat!("vault/", env!("CARGO_PKG_VERSION"), " (macOS; SDK)").into(),
        ..Default::default()
    }))?;
    Arc::new(SignIn {
        client,
        email,
        eu,
        hash,
        id,
        native: Pending {
            password,
            kdf,
            sdk,
            tokens,
        },
    })
    .submit(0, SecretString::from(""))
}

// To avoid storing plaintext account keys or a refresh bearer token on disk, the
// native preview has no Keychain resume or PIN path. Lock discards this SDK client.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AccountEncryption {
    V1,
    V2,
}
impl AccountEncryption {
    fn label(self) -> &'static str {
        match self {
            Self::V1 => "V1",
            Self::V2 => "V2",
        }
    }
    fn algorithm(self) -> SymmetricKeyAlgorithm {
        match self {
            Self::V1 => SymmetricKeyAlgorithm::Aes256CbcHmac,
            Self::V2 => SymmetricKeyAlgorithm::XAes256Gcm,
        }
    }
}
pub(super) struct Session {
    sdk: SdkClient,
    // Encrypted account keys and unlock envelope only. A change invalidates this
    // unlocked session rather than attempting a rotation or a weaker decryption mode.
    account_keys: Value,
    unlock: Value,
    user_id: uuid::Uuid,
    unreadable: AtomicUsize,
    encryption: AccountEncryption,
    tokens: Arc<MemoryTokens>,
    email: String,
    eu: bool,
    kdf: SdkKdf,
}

fn parse_sync(body: &Value) -> Result<SyncResponseModel> {
    let mut body = body.clone();
    // The identity API calls this same envelope MasterKeyWrappedUserKey,
    // whereas the SDK's older sync model names it MasterKeyEncryptedUserKey.
    // Accept those documented wire names only, rejecting conflicting values.
    let decryption_key = if body.get("userDecryption").is_some() {
        "userDecryption"
    } else {
        "UserDecryption"
    };
    let unlock = body
        .get_mut(decryption_key)
        .and_then(|decryption| {
            let key = if decryption.get("masterPasswordUnlock").is_some() {
                "masterPasswordUnlock"
            } else {
                "MasterPasswordUnlock"
            };
            decryption.get_mut(key)
        })
        .and_then(Value::as_object_mut);
    if let Some(fields) = unlock {
        let aliases = [
            "masterKeyEncryptedUserKey",
            "MasterKeyEncryptedUserKey",
            "masterKeyWrappedUserKey",
            "MasterKeyWrappedUserKey",
        ];
        let mut envelope: Option<Value> = None;
        for name in aliases {
            if let Some(value) = fields.remove(name) {
                if value.is_null() {
                    continue;
                }
                if envelope.as_ref().is_some_and(|old| old != &value) {
                    return Err(stage_error(
                        "V2-U0",
                        "Conflicting V2 wrapped key fields [U0].",
                    ));
                }
                envelope = Some(value);
            }
        }
        if let Some(value) = envelope {
            fields.insert("masterKeyEncryptedUserKey".into(), value);
        }
    }
    serde_json::from_value(body).map_err(|_| stage_error("V2-W1", SYNC_FORMAT))
}
fn wire_field<'a>(object: &'a Value, lower: &str, upper: &str) -> Option<&'a Value> {
    match (object.get(lower), object.get(upper)) {
        (Some(a), Some(b)) if a != b => None,
        (Some(value), _) | (_, Some(value)) => Some(value),
        _ => None,
    }
}
fn account_material(body: &Value) -> Result<(&Value, &Value, uuid::Uuid)> {
    let profile = wire_field(body, "profile", "Profile").ok_or(ACCOUNT_FORMAT)?;
    let keys = wire_field(profile, "accountKeys", "AccountKeys")
        .filter(|v| v.is_object())
        .ok_or(ACCOUNT_FORMAT)?;
    let decryption = wire_field(body, "userDecryption", "UserDecryption").ok_or(ACCOUNT_FORMAT)?;
    let unlock = wire_field(decryption, "masterPasswordUnlock", "MasterPasswordUnlock")
        .filter(|v| v.is_object())
        .ok_or(ACCOUNT_FORMAT)?;
    let id = wire_field(profile, "id", "Id")
        .and_then(Value::as_str)
        .ok_or(ACCOUNT_FORMAT)?;
    let id = uuid::Uuid::parse_str(id).map_err(|_| ACCOUNT_FORMAT)?;
    Ok((keys, unlock, id))
}

fn fetch_sync(client: &Client, api: &str, token: &SecretString) -> Result<Value> {
    let response = client
        .get(format!("{api}/sync?excludeDomains=true"))
        .bearer_auth(token.expose_secret())
        .send()
        .map_err(|_| NETWORK)?;
    if matches!(response.status().as_u16(), 401 | 403) {
        return Err(V2_SESSION_EXPIRED);
    }
    response
        .error_for_status()
        .map_err(|_| "Bitwarden rejected sync.")?
        .json()
        .map_err(|_| SYNC_FORMAT)
}

impl Pending {
    pub(super) fn finish(
        &self,
        sign_in: &SignIn,
        api: String,
        token: SecretString,
        refresh: Option<SecretString>,
        expires: Option<u64>,
    ) -> Result<Response> {
        self.tokens
            .install(SecretString::from(token.expose_secret()), refresh, expires)?;
        record_stage("V2-authenticated");
        let body = fetch_sync(&sign_in.client, &api, &token)?;
        self.finish_body(sign_in, api, token, body)
    }
    fn finish_body(
        &self,
        sign_in: &SignIn,
        api: String,
        token: SecretString,
        body: Value,
    ) -> Result<Response> {
        if !self.tokens.has_access() {
            self.tokens
                .install(SecretString::from(token.expose_secret()), None, None)?;
        }
        let session = self.initialize_session(&sign_in.email, sign_in.eu, &body)?;
        let account = Arc::new(Account {
            client: sign_in.client.clone(),
            api,
            token: SecretString::from(""),
            key: None,
            saved: None,
            native: Some(session),
        });
        account.decode_native(body)
    }
    fn initialize_session(&self, email: &str, eu: bool, body: &Value) -> Result<Session> {
        record_stage("V2-sync-received");
        let (keys, unlock, id) =
            account_material(body).map_err(|_| stage_error("V2-W2", ACCOUNT_FORMAT))?;
        record_wire_shape(keys, unlock);
        let parsed = parse_sync(body)?;
        let profile = parsed.profile.as_deref().ok_or(ACCOUNT_FORMAT)?;
        if profile
            .email
            .as_deref()
            .is_none_or(|value| !value.eq_ignore_ascii_case(email))
        {
            return Err("Bitwarden returned a different account. Sign in again.");
        }
        let account_crypto = WrappedAccountCryptographicState::try_from(
            profile.account_keys.as_deref().ok_or(ACCOUNT_FORMAT)?,
        )
        .map_err(account_key_error)?;
        // The authenticated response, not a client-version guess or UI selector,
        // declares the account's actual cryptographic state. The SDK rejects mixed
        // private-key/signing/security formats. Refuse any extra signed-public-key
        // evidence on a V1 state rather than silently treating it as legacy.
        let encryption = match &account_crypto {
            WrappedAccountCryptographicState::V1 { .. } => {
                let pair = wire_field(
                    keys,
                    "publicKeyEncryptionKeyPair",
                    "PublicKeyEncryptionKeyPair",
                )
                .ok_or(ACCOUNT_FORMAT)?;
                if wire_field(pair, "signedPublicKey", "SignedPublicKey")
                    .is_some_and(|value| !value.is_null())
                    || wire_field(keys, "signatureKeyPair", "SignatureKeyPair")
                        .is_some_and(|value| !value.is_null())
                    || wire_field(keys, "securityState", "SecurityState")
                        .is_some_and(|value| !value.is_null())
                {
                    return Err(stage_error(
                        "SDK-K3",
                        "Conflicting signed account state [K3].",
                    ));
                }
                AccountEncryption::V1
            }
            WrappedAccountCryptographicState::V2 { .. } => AccountEncryption::V2,
        };
        record_stage(if encryption == AccountEncryption::V1 {
            "SDK-V1-account-keys-parsed"
        } else {
            "V2-account-keys-parsed"
        });
        let master_password_unlock =
            UserDecryptionData::try_from(parsed.user_decryption.as_deref().ok_or(ACCOUNT_FORMAT)?)
                .map_err(unlock_error)?
                .master_password_unlock
                .ok_or(ACCOUNT_FORMAT)?;
        validate_kdf(&master_password_unlock.kdf)?;
        // Require an authenticated master-key envelope for native V1. Do not
        // silently accept old unauthenticated AES-CBC wrapping in this preview.
        if encryption == AccountEncryption::V1
            && !matches!(
                &master_password_unlock.master_key_wrapped_user_key,
                SdkEncString::Aes256Cbc_HmacSha256_B64 { .. }
                    | SdkEncString::Cose_Encrypt0_B64 { .. }
            )
        {
            return Err(stage_error(
                "SDK-V1-U2",
                "Unauthenticated legacy master-key envelope [U2].",
            ));
        }
        let expected_key_id = master_password_unlock.contained_key_id.clone();
        if master_password_unlock.salt.is_empty() || master_password_unlock.salt.len() > 1024 {
            return Err(ACCOUNT_FORMAT);
        }
        record_stage("V2-master-envelope-parsed");
        let sdk = self.sdk.clone();
        runtime()?.block_on(async {
            // Strict decryption never silently substitutes empty fields on invalid ciphertext.
            sdk.flags()
                .load(HashMap::from([(
                    "pm-34500-strict-cipher-decryption".to_owned(),
                    true,
                )]))
                .await;
            if !sdk.flags().get().await.strict_cipher_decryption {
                return Err(stage_error(
                    "V2-S0",
                    "Strict V2 decryption could not be enabled [S0].",
                ));
            }
            sdk.crypto()
                .initialize_user_crypto(InitUserCryptoRequest {
                    user_id: Some(bitwarden_uuid::UserId::new(id)),
                    kdf_params: self.kdf.clone(),
                    email: email.to_owned(),
                    account_cryptographic_state: account_crypto,
                    method: InitUserCryptoMethod::MasterPasswordUnlock {
                        password: self.password.expose_secret().to_owned(),
                        master_password_unlock,
                    },
                    upgrade_token: None,
                })
                .await
                .map_err(sdk_unlock_error)?;
            // The official SDK chooses and verifies the user key against the
            // actual account state. Also verify the advertised contained key ID
            // when present and ensure the protected private key was unwrapped.
            let context = sdk.internal.get_key_store().context();
            if context
                .get_symmetric_key_algorithm(SymmetricKeySlotId::User)
                .map_err(|_| stage_error("SDK-S4", "SDK user key is unavailable [S4]."))?
                != encryption.algorithm()
            {
                return Err(stage_error(
                    "SDK-S4",
                    "SDK account key algorithm mismatch [S4].",
                ));
            }
            if expected_key_id.as_ref().is_some_and(|expected| {
                context
                    .get_symmetric_key_id(SymmetricKeySlotId::User)
                    .as_ref()
                    != Some(expected)
            }) {
                return Err(stage_error(
                    "SDK-S5",
                    "SDK account key identity did not verify [S5].",
                ));
            }
            if !context.has_private_key(PrivateKeySlotId::UserPrivateKey) {
                return Err(stage_error(
                    "SDK-S6",
                    "SDK account private key did not verify [S6].",
                ));
            }
            Ok(())
        })?;
        record_stage(if encryption == AccountEncryption::V1 {
            "SDK-V1-account-state-verified"
        } else {
            "V2-account-state-verified"
        });
        Ok(Session {
            sdk,
            account_keys: keys.clone(),
            unlock: unlock.clone(),
            user_id: id,
            unreadable: AtomicUsize::new(0),
            encryption,
            tokens: self.tokens.clone(),
            email: email.to_owned(),
            eu,
            kdf: self.kdf.clone(),
        })
    }
}

impl Account {
    pub fn native_encryption(&self) -> Option<&'static str> {
        self.native
            .as_ref()
            .map(|session| session.encryption.label())
    }
    pub fn native_unreadable(&self) -> usize {
        self.native
            .as_ref()
            .map_or(0, |session| session.unreadable.load(Ordering::Relaxed))
    }
    pub(super) fn sync_native(self: Arc<Self>) -> Result<Response> {
        let session = self.native.as_ref().ok_or(FORMAT)?;
        let token = session.tokens.ensure_access(&self.client, session.eu)?;
        let body = fetch_sync(&self.client, &self.api, &token)?;
        self.decode_native(body)
    }
    fn decode_native(self: Arc<Self>, body: Value) -> Result<Response> {
        let session = self.native.as_ref().ok_or(FORMAT)?;
        let (keys, unlock, id) = account_material(&body)?;
        if keys != &session.account_keys || unlock != &session.unlock || id != session.user_id {
            return Err(V2_STATE_CHANGED);
        }
        let parsed = parse_sync(&body)?;
        let mut items = Vec::new();
        let mut folders = Vec::new();
        let mut unreadable = 0usize;
        let mut eligible_items = 0usize;
        let mut unreadable_items = 0usize;
        let rows = wire_field(&body, "ciphers", "Ciphers")
            .and_then(Value::as_array)
            .ok_or(SYNC_FORMAT)?;
        let ciphers = parsed.ciphers.ok_or(SYNC_FORMAT)?;
        if rows.len() != ciphers.len() {
            return Err(SYNC_FORMAT);
        }
        runtime()?.block_on(async {
            let vault = session.sdk.vault();
            for (row, encrypted) in rows.iter().zip(ciphers) {
                let Some(kind) = number(row, "type").and_then(|n| i32::try_from(n).ok()) else {
                    continue;
                };
                // Require explicit metadata and skip restricted items before decryption.
                if row.get("organizationId").is_some_and(|v| !v.is_null())
                    || row.get("reprompt").and_then(Value::as_i64) != Some(0)
                    || !row["partialData"].is_null()
                    || row["viewPassword"] == false
                    || !core::access(kind, 0, false, !row["deletedDate"].is_null())
                {
                    continue;
                }
                eligible_items += 1;
                let Ok(cipher) = Cipher::try_from(encrypted) else {
                    unreadable_items += 1;
                    unreadable += 1;
                    continue;
                };
                if cipher.organization_id.is_some() || cipher.reprompt != CipherRepromptType::None {
                    continue;
                }
                let Ok(view) = vault.ciphers().decrypt(cipher).await else {
                    unreadable_items += 1;
                    unreadable += 1;
                    continue;
                };
                if let Some(item) = map_view(view, kind, row)? {
                    items.push(item);
                }
            }
            for folder in parsed.folders.unwrap_or_default() {
                let revision = folder.revision_date.clone();
                let Ok(folder) = SdkFolder::try_from(folder) else {
                    unreadable += 1;
                    continue;
                };
                // The preview intentionally uses the low-level SDK adapter, not its remote repository.
                #[allow(deprecated)]
                let Ok(view) = vault.folders().decrypt(folder) else {
                    unreadable += 1;
                    continue;
                };
                let Some(id) = view.id.map(|id| id.to_string()) else {
                    unreadable += 1;
                    continue;
                };
                let mut name = view.name;
                folders.push(Folder::new(&id, &name).with_revision(revision));
                name.zeroize();
            }
            Ok::<(), &'static str>(())
        })?;
        if eligible_items > 0 && unreadable_items == eligible_items {
            return Err(stage_error("V2-R1", RECORDS_UNREADABLE));
        }
        session.unreadable.store(unreadable, Ordering::Relaxed);
        record_stage(match (session.encryption, unreadable > 0) {
            (AccountEncryption::V1, false) => "SDK-V1-records-verified",
            (AccountEncryption::V1, true) => "SDK-V1-partial-records-verified",
            (AccountEncryption::V2, false) => "V2-records-verified",
            (AccountEncryption::V2, true) => "V2-partial-records-verified",
        });
        folders.sort_by_cached_key(|f| f.name().to_lowercase());
        folders.push(Folder::new("", "No folder"));
        // Native preview retains no offline snapshot. Item.raw carries only metadata and
        // encrypted fields, which are never used for writes in the native backend.
        Ok(Response::Loaded(
            self,
            items,
            folders,
            Arc::new(Value::Null),
            false,
        ))
    }
}

fn map_view(mut view: CipherView, kind: i32, raw: &Value) -> Result<Option<Item>> {
    if view.organization_id.is_some()
        || view.reprompt != CipherRepromptType::None
        || view.partial
        || !view.view_password
        || view.r#type as i32 != kind
        || !view.collection_ids.is_empty()
    {
        return Ok(None);
    }
    let mut fields = BTreeMap::new();
    let mut add = |name: &str, value: Option<String>| {
        if let Some(mut value) = value {
            fields.insert(name.into(), SecretString::from(value.as_str()));
            value.zeroize();
        }
    };
    add("name", Some(std::mem::take(&mut view.name)));
    add("notes", view.notes.take());
    if let Some(mut login) = view.login.take() {
        add("username", login.username.take());
        add("password", login.password.take());
        add("totp", login.totp.take());
        if let Some(mut uris) = login.uris.take() {
            if let Some(uri) = uris.first_mut() {
                add("uri", uri.uri.take());
            }
        }
    }
    if let Some(mut card) = view.card.take() {
        add("cardholderName", card.cardholder_name.take());
        add("brand", card.brand.take());
        add("number", card.number.take());
        add("expMonth", card.exp_month.take());
        add("expYear", card.exp_year.take());
        add("code", card.code.take());
    }
    if let Some(mut identity) = view.identity.take() {
        add("title", identity.title.take());
        add("firstName", identity.first_name.take());
        add("middleName", identity.middle_name.take());
        add("lastName", identity.last_name.take());
        add("company", identity.company.take());
        add("email", identity.email.take());
        add("phone", identity.phone.take());
        add("username", identity.username.take());
        add("address1", identity.address1.take());
        add("address2", identity.address2.take());
        add("address3", identity.address3.take());
        add("city", identity.city.take());
        add("state", identity.state.take());
        add("postalCode", identity.postal_code.take());
        add("country", identity.country.take());
        add("ssn", identity.ssn.take());
        add("passportNumber", identity.passport_number.take());
        add("licenseNumber", identity.license_number.take());
    }
    if let Some(ssh) = view.ssh_key.take() {
        add("publicKey", Some(ssh.public_key));
        add("keyFingerprint", Some(ssh.fingerprint));
        add("privateKey", Some(ssh.private_key));
    }
    Ok(Some(Item {
        kind,
        favorite: view.favorite,
        deleted: view.deleted_date.is_some(),
        fields,
        raw: raw.clone(),
    }))
}

#[test]
fn kdf_limits_reject_invalid_server_values() {
    let email = "example@example.invalid";
    for value in [0, -1, 1, 10000001] {
        let pre: PasswordPreloginResponseModel =
            serde_json::from_value(json!({"kdfSettings":{"kdfType":0,"iterations":value}}))
                .unwrap();
        assert!(prelogin_parameters(pre, email).is_err());
    }
    let pre: PasswordPreloginResponseModel = serde_json::from_value(
        json!({"kdfSettings":{"kdfType":0,"iterations":600000},"salt":"explicit"}),
    )
    .unwrap();
    assert_eq!(prelogin_parameters(pre, email).unwrap().1, "explicit");
}

#[test]
fn accepts_hosted_flat_prelogin_without_downgrading_v2() {
    let email = " Fixture@EXAMPLE.INVALID ";
    for body in [
        json!({"kdf":0,"kdfIterations":600000,"kdfMemory":null,"kdfParallelism":null}),
        json!({"Kdf":0,"KdfIterations":600000,"KdfMemory":null,"KdfParallelism":null}),
        json!({"kdf":0,"kdfIterations":600000,"kdfSettings":{"kdfType":0,"iterations":600000}}),
    ] {
        let (kdf, salt) =
            prelogin_parameters(serde_json::from_value(body).unwrap(), email).unwrap();
        assert!(matches!(kdf, SdkKdf::PBKDF2 { iterations } if iterations.get() == 600000));
        assert_eq!(salt, "fixture@example.invalid");
    }
    let body =
        json!({"kdf":1,"kdfIterations":3,"kdfMemory":64,"kdfParallelism":4,"salt":"explicit"});
    let (kdf, salt) = prelogin_parameters(serde_json::from_value(body).unwrap(), email).unwrap();
    assert!(
        matches!(kdf, SdkKdf::Argon2id { iterations,memory,parallelism } if iterations.get()==3 && memory.get()==64 && parallelism.get()==4)
    );
    assert_eq!(salt, "explicit");
    for body in [
        json!({"kdf":0}),
        json!({"kdf":1,"kdfIterations":3}),
        json!({"kdf":0,"kdfIterations":600000,"kdfSettings":{"kdfType":0,"iterations":100000}}),
    ] {
        assert!(prelogin_parameters(serde_json::from_value(body).unwrap(), email).is_err());
    }
}

#[test]
fn genuine_v2_state_and_cipher_round_trip() {
    use bitwarden_core::key_management::{KeySlotIds, MasterPasswordUnlockData};
    use bitwarden_crypto::{KeyStore, MasterKey as SdkMasterKey};
    let email = "fixture@example.invalid";
    let password = "synthetic disposable password";
    let kdf = SdkKdf::PBKDF2 {
        iterations: NonZeroU32::new(100_000).unwrap(),
    };
    let store: KeyStore<KeySlotIds> = KeyStore::default();
    let mut context = store.context_mut();
    let (slot, wrapped) = WrappedAccountCryptographicState::make(&mut context, false).unwrap();
    #[allow(deprecated)]
    let user_key = context.dangerous_get_symmetric_key(slot).unwrap();
    let master = SdkMasterKey::derive(password, email, &kdf).unwrap();
    let unlock = MasterPasswordUnlockData {
        kdf: kdf.clone(),
        salt: email.into(),
        master_key_wrapped_user_key: master.encrypt_user_key(user_key).unwrap(),
        contained_key_id: user_key.key_id(),
    };
    let account_keys = serde_json::to_value(
        wrapped
            .to_wrapped_request_model(&slot, &mut context)
            .unwrap(),
    )
    .unwrap();
    drop(context);
    drop(store);
    let id = uuid::Uuid::new_v4();
    let unlock_wire = json!({"kdf":{"kdfType":0,"iterations":100000},"salt":email,
        "masterKeyEncryptedUserKey":unlock.master_key_wrapped_user_key.to_string(),
        "containedKeyId":unlock.contained_key_id.as_ref().map(ToString::to_string)});
    let mut sync_body = runtime().unwrap().block_on(async {
        let user_id = bitwarden_uuid::UserId::new(id);
        let request = |password: &str| InitUserCryptoRequest {
            user_id: Some(user_id), kdf_params: kdf.clone(), email: email.into(),
            account_cryptographic_state: wrapped.clone(),
            method: InitUserCryptoMethod::MasterPasswordUnlock {
                password: password.into(), master_password_unlock: unlock.clone(),
            }, upgrade_token: None,
        };
        let bad = SdkClient::new(None);
        assert!(bad.crypto().initialize_user_crypto(request("wrong synthetic password")).await.is_err());
        let sdk = SdkClient::new(None);
        sdk.flags().load(HashMap::from([("pm-34500-strict-cipher-decryption".into(), true)])).await;
        assert!(sdk.flags().get().await.strict_cipher_decryption);
        sdk.crypto().initialize_user_crypto(request(password)).await.unwrap();
        let make_view = |secret: &str| -> CipherView {
            serde_json::from_value(json!({
                "name":"Synthetic demo", "notes":"fixture note", "type":1, "reprompt":0,
                "collectionIds":[], "favorite":false, "organizationUseTotp":false,
                "edit":true, "viewPassword":true, "creationDate":"2026-01-01T00:00:00Z",
                "revisionDate":"2026-01-01T00:00:00Z", "login":{"username":"demo", "password":secret},
            })).unwrap()
        };
        let ciphers = sdk.vault().ciphers();
        let encrypted = ciphers.encrypt(make_view("fixture pass")).await.unwrap().cipher;
        assert!(encrypted.data.is_some(), "fixture must exercise V2 blob encryption");
        let unrelated = ciphers.encrypt(make_view("different pass")).await.unwrap().cipher;
        let mut tampered = encrypted.clone();
        tampered.key = unrelated.key;
        let tampered_wire = serde_json::to_value(&tampered).unwrap();
        assert!(ciphers.decrypt(tampered).await.is_err());
        let encrypted_wire = serde_json::to_value(&encrypted).unwrap();
        let view = ciphers.decrypt(encrypted).await.unwrap();
        let raw = json!({"type":1,"reprompt":0,"id":"fixture"});
        let item = map_view(view, 1, &raw).unwrap().unwrap();
        assert_eq!(item.fields["password"].expose_secret(), "fixture pass");
        assert!(!item.raw.to_string().contains("fixture pass"));
        let mut protected = make_view("protected");
        protected.reprompt = CipherRepromptType::Password;
        assert!(map_view(protected, 1, &raw).unwrap().is_none());
        json!({"profile":{"id":id,"email":email,"accountKeys":account_keys},
            "userDecryption":{"masterPasswordUnlock":unlock_wire},"ciphers":[encrypted_wire,tampered_wire],"folders":[]})
    });
    // Exercise the same account-identity, API model parsing, key initialization, strict
    // decryption and display mapping used by the real post-authentication entry point.
    let envelope =
        sync_body["userDecryption"]["masterPasswordUnlock"]["masterKeyEncryptedUserKey"].take();
    sync_body["userDecryption"]["masterPasswordUnlock"]["masterKeyWrappedUserKey"] = envelope;
    let sign_in = SignIn {
        client: client_with_version(V2_COMPAT_VERSION).unwrap(),
        email: email.into(),
        eu: false,
        native: Pending {
            password: SecretString::from(password),
            kdf,
            sdk: runtime().unwrap().block_on(async { SdkClient::new(None) }),
            tokens: Arc::default(),
        },
        hash: SecretString::from("synthetic"),
        id: "fixture".into(),
    };
    let Response::Loaded(account, items, _, snapshot, cached) = sign_in
        .native
        .finish_body(
            &sign_in,
            "https://example.invalid".into(),
            SecretString::from("synthetic"),
            sync_body.clone(),
        )
        .unwrap()
    else {
        panic!("V2 state should load");
    };
    assert_eq!(items.len(), 1);
    assert_eq!(account.native_unreadable(), 1);
    assert_eq!(items[0].fields["password"].expose_secret(), "fixture pass");
    assert!(account.saved.is_none() && account.key.is_none() && snapshot.is_null() && !cached);
    assert!(account.native_mode());
    resume::verify_sealed_resume(&account, password);
    mutations::verify_mock_writes(
        email,
        password,
        sign_in.native.kdf.clone(),
        sync_body.clone(),
        true,
    );
    assert!(matches!(
        account.set_pin(&SecretString::from("123456")),
        Err(READ_ONLY)
    ));
    sync_body["userDecryption"]["masterPasswordUnlock"]["salt"] = json!("changed");
    assert!(matches!(
        account.decode_native(sync_body),
        Err(V2_STATE_CHANGED)
    ));
}

#[test]
fn genuine_legacy_account_is_detected_and_verified_by_native_sdk() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use bitwarden_core::key_management::{KeySlotIds, MasterPasswordUnlockData};
    use bitwarden_crypto::{KeyStore, MasterKey as SdkMasterKey, PublicKeyEncryptionAlgorithm};
    let email = "legacy-fixture@example.invalid";
    let password = "synthetic legacy password";
    let kdf = SdkKdf::PBKDF2 {
        iterations: NonZeroU32::new(100_000).unwrap(),
    };
    let store: KeyStore<KeySlotIds> = KeyStore::default();
    let mut context = store.context_mut();
    let user_slot = context.make_symmetric_key(SymmetricKeyAlgorithm::Aes256CbcHmac);
    let private_slot = context.make_private_key(PublicKeyEncryptionAlgorithm::RsaOaepSha1);
    let wrapped_private_key = context.wrap_private_key(user_slot, private_slot).unwrap();
    let public_key = STANDARD.encode(
        context
            .get_public_key(private_slot)
            .unwrap()
            .to_encoded()
            .unwrap(),
    );
    let wrapped = WrappedAccountCryptographicState::V1 {
        private_key: wrapped_private_key.clone(),
    };
    let other_slot = context.make_symmetric_key(SymmetricKeyAlgorithm::Aes256CbcHmac);
    let other_key_id = context
        .get_symmetric_key_id(other_slot)
        .unwrap()
        .to_string();
    #[allow(deprecated)]
    let user_key = context.dangerous_get_symmetric_key(user_slot).unwrap();
    let master = SdkMasterKey::derive(password, email, &kdf).unwrap();
    let unlock = MasterPasswordUnlockData {
        kdf: kdf.clone(),
        salt: email.into(),
        master_key_wrapped_user_key: master.encrypt_user_key(user_key).unwrap(),
        contained_key_id: user_key.key_id(),
    };
    assert!(unlock.contained_key_id.is_some());
    drop(context);
    drop(store);
    let id = uuid::Uuid::new_v4();
    let account_keys = json!({"publicKeyEncryptionKeyPair": {"wrappedPrivateKey": wrapped_private_key.to_string(),
        "publicKey": public_key, "signedPublicKey": null}, "signatureKeyPair": null, "securityState": null});
    let unlock_wire = json!({"kdf":{"kdfType":0,"iterations":100000},"salt":email,
        "masterKeyEncryptedUserKey":unlock.master_key_wrapped_user_key.to_string(),
        "containedKeyId":unlock.contained_key_id.as_ref().map(ToString::to_string)});
    let body = runtime().unwrap().block_on(async {
        let sdk = SdkClient::new(None);
        sdk.flags().load(HashMap::from([("pm-34500-strict-cipher-decryption".into(), true)])).await;
        sdk.crypto().initialize_user_crypto(InitUserCryptoRequest {
            user_id: Some(bitwarden_uuid::UserId::new(id)), kdf_params: kdf.clone(), email: email.into(),
            account_cryptographic_state: wrapped, method: InitUserCryptoMethod::MasterPasswordUnlock {
                password: password.into(), master_password_unlock: unlock,
            }, upgrade_token: None,
        }).await.unwrap();
        let view: CipherView = serde_json::from_value(json!({
            "name":"Legacy synthetic demo", "notes":"fixture note", "type":1, "reprompt":0,
            "collectionIds":[], "favorite":false, "organizationUseTotp":false,
            "edit":true, "viewPassword":true, "creationDate":"2026-01-01T00:00:00Z",
            "revisionDate":"2026-01-01T00:00:00Z", "login":{"username":"demo", "password":"legacy fixture pass"},
        })).unwrap();
        let encrypted = sdk.vault().ciphers().encrypt(view).await.unwrap().cipher;
        assert!(encrypted.data.is_none(), "V1 fixture must use legacy field encryption");
        json!({"profile":{"id":id,"email":email,"accountKeys":account_keys},
            "userDecryption":{"masterPasswordUnlock":unlock_wire},"ciphers":[serde_json::to_value(encrypted).unwrap()],"folders":[]})
    });
    let make_sign_in = |password: &str| SignIn {
        client: client_with_version(V2_COMPAT_VERSION).unwrap(),
        email: email.into(),
        eu: false,
        native: Pending {
            password: SecretString::from(password),
            kdf: kdf.clone(),
            sdk: runtime().unwrap().block_on(async { SdkClient::new(None) }),
            tokens: Arc::default(),
        },
        hash: SecretString::from("synthetic"),
        id: "fixture".into(),
    };
    let sign_in = make_sign_in(password);
    let Response::Loaded(account, items, _, snapshot, cached) = sign_in
        .native
        .finish_body(
            &sign_in,
            "https://example.invalid".into(),
            SecretString::from("synthetic"),
            body.clone(),
        )
        .unwrap()
    else {
        panic!("genuine V1 account should load through SDK");
    };
    assert_eq!(account.native_encryption(), Some("V1"));
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].fields["password"].expose_secret(),
        "legacy fixture pass"
    );
    assert!(account.saved.is_none() && account.key.is_none() && snapshot.is_null() && !cached);
    assert!(account.native_mode());
    resume::verify_sealed_resume(&account, password);
    mutations::verify_mock_writes(
        email,
        password,
        sign_in.native.kdf.clone(),
        body.clone(),
        false,
    );
    let mut mismatch = body.clone();
    mismatch["userDecryption"]["masterPasswordUnlock"]["containedKeyId"] = json!(other_key_id);
    let sign_in = make_sign_in(password);
    assert!(matches!(
        sign_in.native.finish_body(
            &sign_in,
            "https://example.invalid".into(),
            SecretString::from("synthetic"),
            mismatch
        ),
        Err("SDK account key identity did not verify [S5].")
    ));
    let mut mixed = body.clone();
    mixed["profile"]["accountKeys"]["publicKeyEncryptionKeyPair"]["signedPublicKey"] =
        json!("synthetic incompatible signature");
    let sign_in = make_sign_in(password);
    assert!(matches!(
        sign_in.native.finish_body(
            &sign_in,
            "https://example.invalid".into(),
            SecretString::from("synthetic"),
            mixed
        ),
        Err("Conflicting signed account state [K3].")
    ));
    let sign_in = make_sign_in("wrong synthetic password");
    assert!(
        sign_in
            .native
            .finish_body(
                &sign_in,
                "https://example.invalid".into(),
                SecretString::from("synthetic"),
                body
            )
            .is_err()
    );
}
