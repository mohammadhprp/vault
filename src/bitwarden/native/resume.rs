//! Ephemeral password-protected native lock state. The refresh token is sealed
//! by the verified SDK user key, and neither the token nor vault is persisted.
use super::*;
use bitwarden_crypto::{Decryptable, PrimitiveEncryptable};

#[derive(Clone)]
pub struct NativeResume {
    email: String,
    eu: bool,
    user_id: uuid::Uuid,
    kdf: SdkKdf,
    account_keys: Value,
    unlock: Value,
    sealed_refresh: SdkEncString,
}
impl NativeResume {
    pub fn email(&self) -> &str {
        &self.email
    }
    fn open_crypto(
        &self,
        password: SecretString,
        settings: Option<ClientSettings>,
    ) -> Result<Session> {
        let (sdk, tokens) = sdk_client(settings)?;
        let pending = Pending {
            password,
            kdf: self.kdf.clone(),
            sdk,
            tokens,
        };
        let body = json!({"profile":{"id":self.user_id,"email":self.email,"accountKeys":self.account_keys},
            "userDecryption":{"masterPasswordUnlock":self.unlock}});
        let session = pending.initialize_session(&self.email, self.eu, &body)?;
        let mut context = session.sdk.internal.get_key_store().context_mut();
        let mut refresh: String = self
            .sealed_refresh
            .decrypt(&mut context, SymmetricKeySlotId::User)
            .map_err(|_| "Cannot unlock the protected session.")?;
        let secret = SecretString::from(refresh.as_str());
        refresh.zeroize();
        drop(context);
        session.tokens.set_refresh_only(secret)?;
        Ok(session)
    }
    pub fn unlock(self, password: SecretString) -> Result<Response> {
        let domain = if self.eu {
            "bitwarden.eu"
        } else {
            "bitwarden.com"
        };
        let identity = format!("https://identity.{domain}");
        let api = format!("https://api.{domain}");
        let client = client_with_version(V2_COMPAT_VERSION)?;
        let session = self.open_crypto(
            password,
            Some(ClientSettings {
                identity_url: identity,
                api_url: api.clone(),
                device_type: DeviceType::MacOsDesktop,
                device_identifier: Some(device()?),
                bitwarden_client_version: Some(V2_COMPAT_VERSION.into()),
                user_agent: concat!("vault/", env!("CARGO_PKG_VERSION"), " (macOS; SDK)").into(),
                ..Default::default()
            }),
        )?;
        let token = session.tokens.ensure_access(&client, self.eu)?;
        let body = fetch_sync(&client, &api, &token)?;
        let (keys, unlock, id) = account_material(&body)?;
        if keys != &session.account_keys || unlock != &session.unlock || id != session.user_id {
            return Err(V2_STATE_CHANGED);
        }
        Arc::new(Account {
            client,
            api,
            token: SecretString::from(""),
            key: None,
            saved: None,
            native: Some(session),
        })
        .decode_native(body)
    }
}
impl Account {
    pub fn seal_native_resume(&self) -> Option<NativeResume> {
        let session = self.native.as_ref()?;
        let refresh = session.tokens.refresh_secret()?;
        let mut context = session.sdk.internal.get_key_store().context_mut();
        let sealed_refresh = refresh
            .expose_secret()
            .encrypt(&mut context, SymmetricKeySlotId::User)
            .ok()?;
        Some(NativeResume {
            email: session.email.clone(),
            eu: session.eu,
            user_id: session.user_id,
            kdf: session.kdf.clone(),
            account_keys: session.account_keys.clone(),
            unlock: session.unlock.clone(),
            sealed_refresh,
        })
    }
}
#[cfg(test)]
pub(super) fn verify_sealed_resume(account: &Account, password: &str) {
    let session = account.native.as_ref().unwrap();
    session
        .tokens
        .install(
            SecretString::from("synthetic-access"),
            Some(SecretString::from("synthetic-protected-refresh")),
            Some(3600),
        )
        .unwrap();
    let resume = account.seal_native_resume().unwrap();
    assert!(
        !resume
            .sealed_refresh
            .to_string()
            .contains("synthetic-protected-refresh")
    );
    assert!(
        resume
            .open_crypto(SecretString::from("wrong fixture password"), None)
            .is_err()
    );
    let reopened = resume
        .open_crypto(SecretString::from(password), None)
        .unwrap();
    assert_eq!(reopened.encryption, session.encryption);
    assert!(!reopened.tokens.has_access());
    assert_eq!(
        reopened.tokens.refresh_secret().unwrap().expose_secret(),
        "synthetic-protected-refresh"
    );
}
