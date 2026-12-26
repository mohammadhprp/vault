//! Client-owned bearer tokens for SDK API calls. Tokens exist only in memory.
use super::*;
use bitwarden_core::auth::ClientManagedTokens;
use std::{
    fmt,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Default)]
struct TokenState {
    access: Option<SecretString>,
    refresh: Option<SecretString>,
    expires: Option<Instant>,
}

#[derive(Default)]
pub(super) struct MemoryTokens(Mutex<TokenState>);
impl fmt::Debug for MemoryTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MemoryTokens([REDACTED])")
    }
}
#[async_trait::async_trait]
impl ClientManagedTokens for MemoryTokens {
    async fn get_access_token(&self) -> Option<String> {
        self.0
            .lock()
            .ok()?
            .access
            .as_ref()
            .map(|v| v.expose_secret().to_owned())
    }
}
impl MemoryTokens {
    pub(super) fn install(
        &self,
        access: SecretString,
        refresh: Option<SecretString>,
        expires: Option<u64>,
    ) -> Result<()> {
        // Validate the HTTP bearer format without logging the token or a parsing error.
        reqwest::header::HeaderValue::from_str(access.expose_secret()).map_err(|_| FORMAT)?;
        let mut state = self.0.lock().map_err(|_| V2_SESSION_EXPIRED)?;
        *state = TokenState {
            access: Some(access),
            refresh: refresh.filter(|v| !v.expose_secret().is_empty()),
            expires: expires
                .map(|seconds| Instant::now() + Duration::from_secs(seconds.min(24 * 3600))),
        };
        Ok(())
    }
    pub(super) fn has_access(&self) -> bool {
        self.0.lock().is_ok_and(|s| s.access.is_some())
    }
    pub(super) fn refresh_secret(&self) -> Option<SecretString> {
        self.0
            .try_lock()
            .ok()?
            .refresh
            .as_ref()
            .map(|v| SecretString::from(v.expose_secret()))
    }
    pub(super) fn set_refresh_only(&self, refresh: SecretString) -> Result<()> {
        let mut state = self.0.lock().map_err(|_| V2_SESSION_EXPIRED)?;
        *state = TokenState {
            access: None,
            refresh: Some(refresh),
            expires: None,
        };
        Ok(())
    }
    /// Refresh before starting a request. Never blindly retry a mutating API call.
    pub(super) fn ensure_access(&self, client: &Client, eu: bool) -> Result<SecretString> {
        let identity = if eu {
            "https://identity.bitwarden.eu"
        } else {
            "https://identity.bitwarden.com"
        };
        self.ensure_access_at(client, identity)
    }
    fn ensure_access_at(&self, client: &Client, identity: &str) -> Result<SecretString> {
        let mut state = self.0.lock().map_err(|_| V2_SESSION_EXPIRED)?;
        if let Some(access) = &state.access
            && state
                .expires
                .is_none_or(|expiry| expiry > Instant::now() + Duration::from_secs(45))
        {
            return Ok(SecretString::from(access.expose_secret()));
        }
        let refresh = state.refresh.as_ref().ok_or(V2_SESSION_EXPIRED)?;
        let response = client
            .post(format!("{identity}/connect/token"))
            .form(&[
                ("grant_type", "refresh_token"),
                ("client_id", "desktop"),
                ("refresh_token", refresh.expose_secret()),
            ])
            .send()
            .map_err(|_| NETWORK)?;
        if matches!(response.status().as_u16(), 400 | 401 | 403) {
            return Err(V2_SESSION_EXPIRED);
        }
        let mut body: Value = response
            .error_for_status()
            .map_err(|_| NETWORK)?
            .json()
            .map_err(|_| FORMAT)?;
        let mut access = body["access_token"]
            .take()
            .as_str()
            .ok_or(FORMAT)?
            .to_owned();
        reqwest::header::HeaderValue::from_str(&access).map_err(|_| FORMAT)?;
        let secret = SecretString::from(access.as_str());
        access.zeroize();
        state.access = Some(SecretString::from(secret.expose_secret()));
        if let Some(next) = body["refresh_token"]
            .take()
            .as_str()
            .filter(|s| !s.is_empty())
        {
            state.refresh = Some(SecretString::from(next));
        }
        state.expires = body["expires_in"]
            .as_u64()
            .map(|seconds| Instant::now() + Duration::from_secs(seconds.min(24 * 3600)));
        Ok(secret)
    }
}
