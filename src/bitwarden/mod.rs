mod items;
mod native;
mod session;
use crate::core;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
pub use items::{Change, Folder, Item};
pub use native::NativeResume;
use openwarden::{EncString, ExposeSecret, Kdf, KdfPolicy, MasterKey, SecretString, SymmetricKey};
use reqwest::blocking::Client;
use serde_json::{Value, json};
pub use session::{BAD_PIN, Pin, Saved};
use std::{path::PathBuf, time::Duration};

pub type Result<T> = std::result::Result<T, &'static str>;
const NETWORK: &str = "Cannot reach Bitwarden. Check your connection.";
const FORMAT: &str = "Unsupported Bitwarden response.";
const CRYPTO: &str = "Cannot decrypt this vault. Check the account and key format.";
pub const V2_STATE_CHANGED: &str = "Account encryption state changed. Sign in again.";
pub const V2_SESSION_EXPIRED: &str =
    "Bitwarden session expired or access was revoked. Sign in again.";
pub const UPGRADE_REQUIRED: &str = "Bitwarden requires a newer encryption protocol. This version of Vault is not compatible; use the current official Bitwarden client.";

// Bitwarden can return its identity error at the top level or inside ErrorModel.
// Inspect known fields only; never display or log raw authentication responses.
fn identity_message(body: &Value) -> impl Iterator<Item = &str> {
    [
        "/ErrorModel/Message",
        "/errorModel/message",
        "/error_description",
        "/Message",
        "/message",
    ]
    .into_iter()
    .filter_map(|path| body.pointer(path).and_then(Value::as_str))
}

fn requires_upgrade(body: &Value) -> bool {
    body.get("error").and_then(Value::as_str) == Some("invalid_client_version")
        || identity_message(body).any(|message| {
            message
                .trim()
                .trim_end_matches('.')
                .eq_ignore_ascii_case("Please update your app to continue using Bitwarden")
        })
}
pub struct Account {
    client: Client,
    api: String,
    token: SecretString,
    key: Option<SymmetricKey>,
    native: Option<native::Session>,
    pub saved: Option<Saved>,
}
impl Account {
    pub fn native_mode(&self) -> bool {
        self.native.is_some()
    }
}
pub enum Response {
    Verify(i32, std::sync::Arc<SignIn>),
    // The one-time code was accepted; the credential-bearing pending state must be discarded.
    AuthenticatedFailure(&'static str),
    Loaded(
        std::sync::Arc<Account>,
        Vec<Item>,
        Vec<Folder>,
        std::sync::Arc<Value>,
        bool,
    ),
}

pub fn support() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support/io.github.mohammadhprp.vault")
}
fn device() -> Result<String> {
    let dir = support();
    let path = dir.join("device");
    if let Ok(value) = std::fs::read_to_string(&path)
        && uuid::Uuid::parse_str(&value).is_ok()
    {
        return Ok(value);
    }
    let id = uuid::Uuid::new_v4().to_string();
    std::fs::create_dir_all(dir)
        .and_then(|_| std::fs::write(path, &id))
        .map_err(|_| "Cannot save this device identifier.")?;
    Ok(id)
}

fn number(obj: &Value, k: &str) -> Option<u32> {
    obj[k].as_u64()?.try_into().ok()
}

fn challenge(body: &Value) -> i32 {
    let message = identity_message(body)
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let mut providers = 0;
    if let Some(map) = body
        .get("TwoFactorProviders2")
        .or_else(|| body.get("twoFactorProviders2"))
        .and_then(Value::as_object)
    {
        for key in map.keys() {
            providers |= match key.as_str() {
                "0" => 1,
                "1" => 2,
                _ => 4,
            }
        }
    }
    core::challenge(&message, providers)
}

// Bitwarden's SyncController uses this compatibility level to include SSHKey
// ciphers. Keep the actual vault build version in the User-Agent.
const SYNC_VERSION: &str = "2024.12.0";
fn client() -> Result<Client> {
    client_with_version(SYNC_VERSION)
}
fn client_with_version(version: &'static str) -> Result<Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "bitwarden-client-name",
        reqwest::header::HeaderValue::from_static("desktop"),
    );
    headers.insert(
        "bitwarden-client-version",
        reqwest::header::HeaderValue::from_static(version),
    );
    Client::builder()
        .default_headers(headers)
        .https_only(true)
        .connect_timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(40))
        .user_agent(concat!("vault/", env!("CARGO_PKG_VERSION"), " (macOS)"))
        .build()
        .map_err(|_| NETWORK)
}
fn kdf(pre: &Value) -> Result<Kdf> {
    Kdf::from_wire(
        number(pre, "kdf")
            .and_then(|n| n.try_into().ok())
            .ok_or(FORMAT)?,
        number(pre, "kdfIterations").ok_or(FORMAT)?,
        number(pre, "kdfMemory"),
        number(pre, "kdfParallelism"),
    )
    .map_err(|_| FORMAT)
}
pub struct SignIn {
    client: Client,
    email: String,
    eu: bool,
    native: native::Pending,
    hash: SecretString,
    id: String,
}

pub fn login(email: String, password: SecretString, eu: bool) -> Result<Response> {
    native::login(email, password, eu, device()?)
}

impl SignIn {
    fn request(&self, step: i32, code: &SecretString) -> reqwest::blocking::RequestBuilder {
        let Self {
            email,
            hash,
            client,
            id,
            ..
        } = self;
        let identity = if self.eu {
            "https://identity.bitwarden.eu"
        } else {
            "https://identity.bitwarden.com"
        };
        let mut form = vec![
            ("grant_type", "password"),
            ("username", email.as_str()),
            ("password", hash.expose_secret()),
            ("scope", "api offline_access"),
            ("client_id", "desktop"),
            ("deviceType", "7"),
            ("deviceIdentifier", id.as_str()),
            ("deviceName", "vault for macOS"),
        ];
        match step {
            1 => form.push(("newDeviceOtp", code.expose_secret())),
            2 | 3 => {
                form.push(("twoFactorProvider", if step == 2 { "0" } else { "1" }));
                form.push(("twoFactorToken", code.expose_secret()));
            }
            _ => {}
        }
        client
            .post(format!("{identity}/connect/token"))
            .header("Auth-Email", URL_SAFE_NO_PAD.encode(email))
            .header("Device-Type", "7")
            .form(&form)
    }
    pub fn submit(self: std::sync::Arc<Self>, step: i32, code: SecretString) -> Result<Response> {
        let Self {
            client,
            email,
            eu,
            hash,
            id,
            native,
        } = self.as_ref();
        let domain = if *eu { "bitwarden.eu" } else { "bitwarden.com" };
        let api = format!("https://api.{domain}");
        let response = self
            .request(step, &code)
            .send()
            .map_err(|_| "Cannot reach Bitwarden sign-in.")?;
        if response.status().as_u16() == 429 {
            return Err("Too many attempts. Wait before trying again.");
        }
        let success = response.status().is_success();
        let body: Value = response
            .json()
            .map_err(|_| "Unsupported Bitwarden authentication response.")?;
        if !success {
            if requires_upgrade(&body) {
                return Err(UPGRADE_REQUIRED);
            }
            let next = challenge(&body);
            if next == 4 {
                return Err("This account requires an unsupported authentication method.");
            }
            if next == 3 && step != 3 {
                client.post(format!("{api}/two-factor/send-email-login"))
                .json(&json!({"email":email,"masterPasswordHash":hash.expose_secret(),"deviceIdentifier":id}))
                .send().and_then(|r|r.error_for_status()).map_err(|_|"Could not request an email code.")?;
            }
            if next > 0 && step != next {
                return Ok(Response::Verify(next, self));
            }
            return Err(if step == 0 {
                "Sign-in failed. Check your region, email and password."
            } else {
                "Code rejected or expired. Try again."
            });
        }
        // A successful token is authenticated, but the actual V1/V2 encryption
        // mode is only chosen by the SDK from the account's protected state.
        // No second legacy token request and no silent cryptographic fallback.
        let result = (|| {
            if [
                "ForcePasswordReset",
                "forcePasswordReset",
                "ResetMasterPassword",
                "resetMasterPassword",
                "ApiUseKeyConnector",
                "apiUseKeyConnector",
            ]
            .into_iter()
            .any(|key| body[key] == true)
            {
                return Err(
                    "This account needs an unsupported security action. Use the official Bitwarden client.",
                );
            }
            let token = SecretString::from(
                body["access_token"]
                    .as_str()
                    .ok_or("Unsupported Bitwarden authentication token response.")?,
            );
            let refresh = body["refresh_token"].as_str().map(SecretString::from);
            let expires = body["expires_in"].as_u64();
            native.finish(self.as_ref(), api, token, refresh, expires)
        })();
        Ok(match result {
            Ok(response) => response,
            Err(message) => Response::AuthenticatedFailure(message),
        })
    }
}

#[test]
fn upgrade_required_is_not_a_password_or_verification_error() {
    let message = "Please update your app to continue using Bitwarden";
    for body in [
        json!({"Message": message}),
        json!({"error":"invalid_client_version"}),
        json!({"message": message}),
        json!({"ErrorModel": {"Message": message}}),
        json!({"errorModel": {"message": message}}),
        json!({"error_description": message}),
        json!({"error_description": "invalid_grant", "ErrorModel": {"Message": message}}),
    ] {
        assert!(requires_upgrade(&body));
    }
    assert!(!requires_upgrade(
        &json!({"Message":"Invalid username or password."})
    ));
    assert!(!requires_upgrade(
        &json!({"Message":"New device verification required."})
    ));
    assert!(!requires_upgrade(&Value::Null));
}

#[test]
fn challenges() {
    assert_eq!(
        challenge(&json!({"ErrorModel":{"Message":"New device verification required."}})),
        1
    );
    assert_eq!(challenge(&json!({"TwoFactorProviders2":{"0":null}})), 2);
}

#[test]
fn verification_reuses_device_and_submits_to_token_endpoint() {
    let attempt = SignIn {
        client: client().unwrap(),
        email: "demo@example.invalid".into(),
        eu: false,
        native: native::fixture_pending(),
        hash: SecretString::from("synthetic"),
        id: "sample-device".into(),
    };
    for step in [0, 1, 2, 3] {
        let request = attempt
            .request(step, &SecretString::from("012345"))
            .build()
            .unwrap();
        assert_eq!(request.url().path(), "/connect/token");
        assert!(request.headers().contains_key("auth-email"));
        let body = request.body().unwrap().as_bytes().unwrap();
        let form: std::collections::HashMap<_, _> = url::form_urlencoded::parse(body).collect();
        assert_eq!(form["deviceIdentifier"], "sample-device");
        assert_eq!(form.contains_key("newDeviceOtp"), step == 1);
        assert_eq!(form.contains_key("twoFactorToken"), step >= 2);
        if step == 1 {
            assert_eq!(form["newDeviceOtp"], "012345")
        }
    }
}
