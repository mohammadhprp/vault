use super::*;
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

const SERVICE: &str = "io.github.mohammadhprp.vault.session";
const SLOT: &str = "personal-v1";
const KEYCHAIN: &str = "Cannot access the saved session in Keychain.";
const INVALID: &str = "Incorrect master password or damaged session.";
pub const BAD_PIN: &str = "Incorrect PIN.";

// Only the server-wrapped key and encrypted refresh token survive locking.
#[derive(Clone)]
pub struct Saved(Value);

impl Saved {
    #[cfg(test)]
    pub fn new(
        email: &str,
        eu: bool,
        pre: &Value,
        wrapped: &str,
        refresh: &str,
        key: &SymmetricKey,
    ) -> Result<Self> {
        let mut saved = Self(json!({"email":email,"eu":eu,"wrapped":wrapped,
            "kdf":pre["kdf"],"kdfIterations":pre["kdfIterations"],
            "kdfMemory":pre["kdfMemory"],"kdfParallelism":pre["kdfParallelism"]}));
        saved.rotate(refresh, key)?;
        Ok(saved)
    }
    fn rotate(&mut self, refresh: &str, key: &SymmetricKey) -> Result<()> {
        self.0["refresh"] = json!(
            EncString::encrypt(key, refresh.as_bytes())
                .map_err(|_| CRYPTO)?
                .to_string()
        );
        Ok(())
    }
    pub fn load() -> Result<Option<Self>> {
        match get_generic_password(SERVICE, SLOT) {
            Ok(data) => {
                let saved = Self(serde_json::from_slice(&data).map_err(|_| KEYCHAIN)?);
                if saved.0["eu"].as_bool().is_none() || saved.0["email"].as_str().is_none() {
                    return Err(KEYCHAIN);
                }
                Ok(Some(saved))
            }
            Err(e) if e.code() == -25300 => Ok(None),
            Err(_) => Err(KEYCHAIN),
        }
    }
    pub fn store(&self) -> Result<()> {
        set_generic_password(
            SERVICE,
            SLOT,
            &serde_json::to_vec(&self.0).map_err(|_| KEYCHAIN)?,
        )
        .map_err(|_| KEYCHAIN)
    }
    pub fn forget() -> Result<()> {
        match delete_generic_password(SERVICE, SLOT) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == -25300 => Ok(()),
            Err(_) => Err(KEYCHAIN),
        }
    }
    pub fn email(&self) -> &str {
        self.0["email"].as_str().unwrap_or_default()
    }
    pub fn eu(&self) -> bool {
        self.0["eu"] == true
    }
    fn unlock(&self, password: &SecretString) -> Result<SymmetricKey> {
        let master = MasterKey::derive(
            password,
            self.email(),
            &kdf(&self.0)?,
            &KdfPolicy::default(),
        )
        .map_err(|_| FORMAT)?;
        self.0["wrapped"]
            .as_str()
            .ok_or(FORMAT)?
            .parse::<EncString>()
            .and_then(|v| v.decrypt_key(&master.stretch()))
            .map_err(|_| INVALID)
    }
    pub fn resume(
        self,
        password: SecretString,
        pin: Option<Pin>,
        snapshot: Option<std::sync::Arc<Value>>,
    ) -> Result<Response> {
        let key = match pin {
            Some(p) => p.unlock(&password)?,
            None => self.unlock(&password)?,
        };
        drop(password);
        if let Some(snapshot) = snapshot {
            let domain = if self.eu() {
                "bitwarden.eu"
            } else {
                "bitwarden.com"
            };
            return std::sync::Arc::new(Account {
                client: client()?,
                api: format!("https://api.{domain}"),
                token: SecretString::from(""),
                key: Some(key),
                native: None,
                saved: Some(self),
            })
            .decode(snapshot, true);
        }
        self.refresh(key)
    }
    fn refresh(mut self, key: SymmetricKey) -> Result<Response> {
        let refresh = self.0["refresh"]
            .as_str()
            .ok_or(FORMAT)?
            .parse::<EncString>()
            .and_then(|v| v.decrypt_string(&key))
            .map_err(|_| CRYPTO)?;
        let domain = if self.eu() {
            "bitwarden.eu"
        } else {
            "bitwarden.com"
        };
        let client = client()?;
        let response = client
            .post(format!("https://identity.{domain}/connect/token"))
            .header("Device-Type", "7")
            .form(&[
                ("grant_type", "refresh_token"),
                ("client_id", "desktop"),
                ("refresh_token", refresh.expose_secret()),
            ])
            .send()
            .map_err(|_| NETWORK)?;
        if matches!(response.status().as_u16(), 400 | 401 | 403) {
            // Refresh can independently encounter a server compatibility gate.
            if response
                .json::<Value>()
                .is_ok_and(|body| requires_upgrade(&body))
            {
                return Err(UPGRADE_REQUIRED);
            }
            return Err("Session expired. Sign out and sign in again.");
        }
        let body: Value = response
            .error_for_status()
            .map_err(|_| NETWORK)?
            .json()
            .map_err(|_| FORMAT)?;
        let token = SecretString::from(body["access_token"].as_str().ok_or(FORMAT)?);
        if let Some(next) = body["refresh_token"].as_str() {
            self.rotate(next, &key)?
        }
        std::sync::Arc::new(Account {
            client,
            api: format!("https://api.{domain}"),
            token,
            key: Some(key),
            native: None,
            saved: Some(self),
        })
        .sync()
    }
}

// Intentionally has no serialization path. Restarting requires the master password.
#[derive(Clone)]
pub struct Pin {
    salt: String,
    wrapped: String,
}
impl Pin {
    fn derive(pin: &SecretString, salt: &str) -> Result<SymmetricKey> {
        let kdf = Kdf::Argon2id {
            iterations: 3,
            memory_mib: 64,
            parallelism: 4,
        };
        MasterKey::derive(pin, salt, &kdf, &KdfPolicy::default())
            .map(|m| m.stretch())
            .map_err(|_| CRYPTO)
    }
    fn wrap(key: &SymmetricKey, pin: &SecretString) -> Result<Self> {
        let salt = uuid::Uuid::new_v4().to_string();
        let wrapped = EncString::encrypt(&Self::derive(pin, &salt)?, key.to_bytes().as_ref())
            .map_err(|_| CRYPTO)?
            .to_string();
        Ok(Self { salt, wrapped })
    }
    fn unlock(&self, pin: &SecretString) -> Result<SymmetricKey> {
        let key = Self::derive(pin, &self.salt)?;
        self.wrapped
            .parse::<EncString>()
            .and_then(|v| v.decrypt_key(&key))
            .map_err(|_| BAD_PIN)
    }
}

impl Account {
    pub fn reconnect(&self) -> Result<Response> {
        let saved = self.saved.clone().ok_or(FORMAT)?;
        let key = self.key.as_ref().ok_or(native::READ_ONLY)?;
        saved.refresh(SymmetricKey::from_bytes(key.to_bytes().as_ref()).map_err(|_| CRYPTO)?)
    }
    pub fn set_pin(&self, pin: &SecretString) -> Result<Pin> {
        Pin::wrap(self.key.as_ref().ok_or(native::READ_ONLY)?, pin)
    }
}

#[test]
fn only_correct_credentials_unlock_session() {
    let password = SecretString::from("synthetic passphrase");
    let email = "demo@example.invalid";
    let pre = json!({"kdf":0,"kdfIterations":600000});
    let master =
        MasterKey::derive(&password, email, &kdf(&pre).unwrap(), &KdfPolicy::default()).unwrap();
    let key = SymmetricKey::generate().unwrap();
    let wrapped = EncString::encrypt(&master.stretch(), key.to_bytes().as_ref())
        .unwrap()
        .to_string();
    let saved = Saved::new(email, true, &pre, &wrapped, "synthetic refresh", &key).unwrap();
    assert!(!saved.0.to_string().contains("synthetic"));
    let pin = SecretString::from("839105");
    let protected = Pin::wrap(&key, &pin).unwrap();
    let encrypted = EncString::encrypt(&key, b"demo").unwrap().to_string();
    let snapshot = std::sync::Arc::new(
        json!({"ciphers":[{"type":5,"name":encrypted,"reprompt":0,"sshKey":{"keyFingerprint":encrypted}}],"folders":[]}),
    );
    assert!(matches!(
        saved.clone().resume(
            SecretString::from("000000"),
            Some(protected.clone()),
            Some(snapshot.clone())
        ),
        Err(BAD_PIN)
    ));
    let Response::Loaded(_, items, _, _, true) = saved
        .clone()
        .resume(
            SecretString::from("839105"),
            Some(protected.clone()),
            Some(snapshot),
        )
        .unwrap()
    else {
        panic!("expected a local unlock")
    };
    assert_eq!(items[0].get("keyFingerprint"), "demo");
    assert!(protected.unlock(&password).is_err());
    assert!(saved.unlock(&pin).is_err());
    assert!(
        saved.unlock(&password).unwrap().to_bytes().as_ref()
            == protected.unlock(&pin).unwrap().to_bytes().as_ref()
    );
}
