use super::editor::Editor;
use crate::{
    bitwarden::{self, Account, Change, Item, Response},
    core, otp,
};
use arboard::{Clipboard, SetExtApple};
use openwarden::{ExposeSecret, SecretString};
use rand::Rng;
use rune::{Pixels, SecretInput, TextEdit, TrayIcon};
use std::{
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

struct Copy {
    at: u64,
    value: SecretString,
}
impl Drop for Copy {
    fn drop(&mut self) {
        if cfg!(test) {
            return;
        }
        use openwarden::ExposeSecret;
        if let Ok(mut pb) = Clipboard::new()
            && let Ok(text) = pb.get_text()
            && text == self.value.expose_secret()
        {
            let _ = pb.clear();
        }
    }
}

// One monotonic schedule for both windows. A successful online unlock already
// fetches a fresh snapshot from Bitwarden, so it starts the three-minute clock.
#[derive(Default)]
struct AutoSync {
    due: Option<Instant>,
    last_success: Option<Instant>,
    failures: u32,
}
impl AutoSync {
    const INTERVAL: Duration = Duration::from_secs(180);
    fn loaded(&mut self, now: Instant, cached: bool) {
        self.failures = 0;
        if !cached {
            self.last_success = Some(now);
        }
        self.due = Some(if cached { now } else { now + Self::INTERVAL });
    }
    fn failed(&mut self, now: Instant) {
        self.failures = (self.failures + 1).min(4);
        self.due = Some(now + Duration::from_secs((180 * (1 << self.failures)).min(1800)));
    }
    fn ready(&self, now: Instant, unlocked: bool, blocked: bool) -> bool {
        unlocked && !blocked && self.due.is_some_and(|due| now >= due)
    }
}
pub struct State {
    pub updates: crate::update::Updates,
    pub logo: Pixels,
    pub email: TextEdit,
    pub password: SecretInput,
    pub saved: Option<bitwarden::Saved>,
    native_resume: Option<bitwarden::NativeResume>,
    snapshot: Option<std::sync::Arc<serde_json::Value>>,
    pub cached: bool,
    pub pin: Option<bitwarden::Pin>,
    pub use_pin: bool,
    pub new_pin: SecretInput,
    pub confirm_pin: SecretInput,
    pin_attempts: u8,
    pub code: SecretInput,
    pub eu: bool,
    pub step: i32,
    challenge: Option<std::sync::Arc<bitwarden::SignIn>>,
    pub account: Option<std::sync::Arc<Account>>,
    pub items: Vec<Item>,
    pub folders: Vec<bitwarden::Folder>,
    // None includes every folder. An empty ID selects unfiled items.
    pub folder: Option<String>,
    pub folder_editor: Option<super::folder_editor::FolderEditor>,
    pub folders_hidden: bool,
    pub query: TextEdit,
    pub filter: i32,
    pub selected: Option<usize>,
    pub popup: super::popup::Panel,
    pub(super) popup_visible: bool,
    pub main: Option<rune::AppHandle<State>>,
    pub page: i32,
    pub reveal: Option<String>,
    pub categories_hidden: bool,
    pub confirm: bool,
    pub message: &'static str,
    pub minutes: u64,
    pub generated: SecretInput,
    pub show_generated: bool,
    pub uppercase: bool,
    pub digits: bool,
    pub symbols: bool,
    pub pin_setup: bool,
    pub icons: super::favicons::Cache,
    pub length: usize,
    pub editor: Option<Editor>,
    pending: Option<Receiver<bitwarden::Result<Response>>>,
    auto_sync: AutoSync,
    background_refresh: bool,
    last: u64,
    last_clock_second: u64,
    last_sync_minute: Option<u64>,
    copy: Option<Copy>,
}

impl State {
    pub fn new() -> Self {
        let pic = TrayIcon::from_png_resized(super::LOGO, 320).unwrap();
        Self {
            updates: Default::default(),
            logo: Pixels::from_rgba(pic.width, pic.height, pic.rgba),
            email: TextEdit::new(""),
            password: SecretInput::empty(),
            saved: None,
            native_resume: None,
            snapshot: None,
            cached: false,
            pin: None,
            use_pin: false,
            new_pin: SecretInput::empty(),
            confirm_pin: SecretInput::empty(),
            pin_attempts: 0,
            code: SecretInput::empty(),
            eu: false,
            step: 0,
            challenge: None,
            account: None,
            items: vec![],
            folders: vec![],
            folder: None,
            folder_editor: None,
            folders_hidden: false,
            query: TextEdit::new(""),
            filter: 0,
            selected: None,
            popup: super::popup::Panel::default(),
            popup_visible: false,
            main: None,
            page: 0,
            reveal: None,
            categories_hidden: false,
            confirm: false,
            message: "",
            minutes: 5,
            generated: SecretInput::empty(),
            show_generated: false,
            uppercase: true,
            digits: true,
            symbols: true,
            pin_setup: false,
            icons: Default::default(),
            length: 24,
            editor: None,
            pending: None,
            auto_sync: Default::default(),
            background_refresh: false,
            last: now(),
            last_clock_second: now(),
            last_sync_minute: None,
            copy: None,
        }
    }
    pub fn startup() -> Self {
        let mut s = Self::new();
        if !std::env::args().skip(1).any(|a| a.starts_with("--")) {
            s.updates.check(false);
            match bitwarden::Saved::load() {
                Ok(Some(saved)) => {
                    s.eu = saved.eu();
                    s.email = TextEdit::new(saved.email());
                    s.saved = Some(saved);
                }
                Err(message) => s.message = message,
                _ => {}
            }
        }
        s
    }
    pub fn sign_out(&mut self) {
        self.lock();
        self.icons.enabled = false;
        self.disable_pin();
        if let Err(message) = bitwarden::Saved::forget() {
            self.message = message;
            return;
        }
        self.saved = None;
        self.native_resume = None;
        self.snapshot = None;
        self.email = TextEdit::new("");
    }
    pub fn disable_pin(&mut self) {
        self.pin = None;
        self.use_pin = false;
        self.new_pin.clear_and_hide();
        self.confirm_pin.clear_and_hide();
    }
    pub fn enable_pin(&mut self) {
        self.pin_setup = false;
        let Some(account) = &self.account else { return };
        let pin = self.new_pin.expose_secret(|v| SecretString::from(v));
        let valid = self.confirm_pin.expose_secret(|v| {
            (6..=12).contains(&v.len())
                && v.bytes().all(|b| b.is_ascii_digit())
                && v == openwarden::ExposeSecret::expose_secret(&pin)
        });
        self.new_pin.clear_and_hide();
        self.confirm_pin.clear_and_hide();
        if !valid {
            self.message = "Enter the same 6–12 digits twice.";
            return;
        }
        match account.set_pin(&pin) {
            Ok(pin) => {
                self.pin = Some(pin);
                self.pin_attempts = 0;
                self.message = "";
            }
            Err(message) => self.message = message,
        }
    }
    pub fn touch(&mut self) {
        if core::expired(now().saturating_sub(self.last), self.minutes) {
            self.lock()
        }
        self.last = now()
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn lock(&mut self) {
        // Never block the UI on an in-flight mutation or retain its unlocked SDK.
        if let Some(account) = self.account.as_ref()
            && account.native_mode()
        {
            self.native_resume = if self.busy() {
                None
            } else {
                account.seal_native_resume()
            };
        }
        self.cached = false;
        if self.saved.is_none() {
            self.snapshot = None
        }
        self.icons.clear();
        self.show_generated = false;
        self.pin_setup = false;
        self.challenge = None;
        self.new_pin.clear_and_hide();
        self.confirm_pin.clear_and_hide();
        self.use_pin = self.pin.is_some();
        self.popup = Default::default();
        self.pending = None;
        self.auto_sync = Default::default();
        self.background_refresh = false;
        self.account = None;
        self.items.clear();
        self.folders.clear();
        self.folder = None;
        self.folder_editor = None;
        self.editor = None;
        self.copy = None;
        self.password.clear_and_hide();
        self.generated.clear_and_hide();
        self.code.clear_and_hide();
        self.step = 0;
        self.query = TextEdit::new("");
        self.page = 0;
        self.filter = 0;
        self.select(None);
        self.message = "";
        self.last = now();
    }
    // Only actual clock-dependent content needs an idle redraw. This avoids
    // invalidating both native windows when locked or merely showing a list.
    fn clock_dirty(&mut self, time: u64) -> bool {
        let second_changed = time != self.last_clock_second;
        self.last_clock_second = time;
        let main_visible = self
            .main
            .as_ref()
            .is_none_or(|h| h.is_visible() && h.is_minimized() != Some(true));
        let main_otp = main_visible
            && self.page == 0
            && self.editor.is_none()
            && self.folder_editor.is_none()
            && self
                .selected
                .and_then(|i| self.items.get(i))
                .is_some_and(|item| !item.deleted && !item.get("totp").is_empty());
        let popup_otp = self.popup_visible && self.popup.clock_visible(&self.items);
        let minute = self
            .auto_sync
            .last_success
            .map(|at| at.elapsed().as_secs() / 60);
        let minute_changed = minute != self.last_sync_minute;
        self.last_sync_minute = minute;
        let settings =
            (main_visible && self.page == 2) || (self.popup_visible && self.popup.tab == 3);
        (second_changed && (main_otp || popup_otp)) || (minute_changed && settings)
    }

    pub fn tick(&mut self) -> bool {
        self.tick_at(now())
    }

    fn tick_at(&mut self, time: u64) -> bool {
        let mut changed = self.updates.poll() | self.icons.poll() | self.clock_dirty(time);
        if time < self.last || core::expired(time - self.last, self.minutes) {
            self.lock();
            return true;
        }
        if self
            .copy
            .as_ref()
            .is_some_and(|c| time.saturating_sub(c.at) >= 30)
        {
            self.copy = None;
            if self.message == "Copied" {
                self.message = "";
                changed = true;
            }
        }
        if let Some(rx) = &self.pending {
            let response = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return changed,
                Err(_) => Err("Operation interrupted."),
            };
            self.pending = None;
            changed = true;
            let background = std::mem::take(&mut self.background_refresh);
            match response {
                Ok(Response::Verify(step, challenge)) => {
                    self.challenge = Some(challenge);
                    self.password.clear_and_hide();
                    self.step = step;
                    self.code.clear_and_hide();
                    self.message = "";
                }
                Ok(Response::AuthenticatedFailure(message)) => {
                    // Authentication already accepted the one-time code. Never retain the
                    // pending master password or prompt to re-submit a consumed code.
                    self.challenge = None;
                    self.step = 0;
                    self.password.clear_and_hide();
                    self.code.clear_and_hide();
                    self.message = message;
                }
                Ok(Response::Loaded(account, items, folders, snapshot, cached)) => {
                    let initial = self.account.is_none() || self.cached;
                    // Preserve the selected record across a background data reorder,
                    // without leaving an old revealed secret visible.
                    let selected = if background {
                        self.selected
                            .and_then(|i| self.items.get(i))
                            .and_then(|old| {
                                let id = old.raw["id"].as_str()?;
                                items
                                    .iter()
                                    .position(|item| item.raw["id"].as_str() == Some(id))
                            })
                    } else {
                        None
                    };
                    if background {
                        self.popup.rebind(&self.items, &items);
                    }
                    self.auto_sync.loaded(Instant::now(), cached);
                    self.snapshot = Some(snapshot);
                    self.native_resume = None;
                    self.challenge = None;
                    if !background || self.message != "Copied" {
                        self.message = "";
                    }
                    self.pin_attempts = 0;
                    if !cached && initial {
                        self.saved = account.saved.clone();
                        if let Some(saved) = &self.saved {
                            self.eu = saved.eu();
                            self.email = TextEdit::new(saved.email());
                            if let Err(message) = saved.store() {
                                self.message = message
                            }
                        } else if account.native_mode() {
                            self.disable_pin();
                            // Native cryptographic mode is an implementation detail,
                            // not a warning. Partial records have a separate warning UI.
                        } else {
                            self.message = "No refresh token. Sign in again after locking."
                        }
                    }
                    if self
                        .folder
                        .as_ref()
                        .is_some_and(|id| !folders.iter().any(|f| &f.id == id))
                    {
                        self.folder = None
                    }
                    self.cached = cached;
                    self.folders = folders;
                    if !background {
                        self.popup = Default::default();
                    }
                    self.account = Some(account);
                    self.items = items;
                    if !self.cached {
                        self.icons.load(&self.items, self.eu)
                    }
                    self.editor = None;
                    self.folder_editor = None;
                    self.select(selected);
                    self.password.clear_and_hide();
                    self.code.clear_and_hide();
                    self.step = 0;
                }
                Err(message) => {
                    if self.account.is_some() {
                        self.auto_sync.failed(Instant::now());
                    }
                    if matches!(
                        message,
                        bitwarden::V2_STATE_CHANGED | bitwarden::V2_SESSION_EXPIRED
                    ) && (self.native_mode() || self.native_resume.is_some())
                    {
                        self.lock();
                        self.native_resume = None;
                        self.message = message;
                        return true;
                    }
                    self.message = message;
                    if message == bitwarden::UPGRADE_REQUIRED && self.step > 0 {
                        self.challenge = None;
                        self.step = 0;
                    }
                    if message == bitwarden::BAD_PIN {
                        self.pin_attempts += 1;
                        if self.pin_attempts >= 5 {
                            self.disable_pin();
                            self.message = "Incorrect PIN. Use your master password.";
                        }
                    }
                    self.code.clear_and_hide();
                    if self.step == 0 {
                        self.password.clear_and_hide()
                    }
                }
            }
        }
        let blocked = self.busy()
            || self.editor.is_some()
            || self.folder_editor.is_some()
            || self.popup.editing
            || self.confirm;
        if self
            .auto_sync
            .ready(Instant::now(), self.account.is_some(), blocked)
        {
            self.refresh(true);
            changed = true;
        }
        changed
    }
    fn run(&mut self, job: impl FnOnce() -> bitwarden::Result<Response> + Send + 'static) {
        let (send, recv) = mpsc::channel();
        self.pending = Some(recv);
        std::thread::spawn(move || {
            let _ = send.send(job());
        });
    }
    pub fn login(&mut self) {
        if self.busy() {
            return;
        }
        if let Some(resume) = self.native_resume.clone() {
            if self.password.is_empty() {
                self.message = "Enter your master password.";
                return;
            }
            let password = self
                .password
                .expose_secret(|value| SecretString::from(value));
            self.password.clear_and_hide();
            self.message = "Unlocking…";
            self.run(move || resume.unlock(password));
            return;
        }
        if let Some(saved) = self.saved.clone() {
            if self.password.is_empty() {
                self.message = if self.use_pin {
                    "Enter your PIN."
                } else {
                    "Enter your master password."
                };
                return;
            }
            let pin = if self.use_pin { self.pin.clone() } else { None };
            let snapshot = self.snapshot.clone();
            let password = self.password.expose_secret(|v| SecretString::from(v));
            self.password.clear_and_hide();
            self.message = "Unlocking…";
            self.run(move || saved.resume(password, pin, snapshot));
            return;
        }
        let email = self.email.text.trim().to_lowercase();
        let code = self.code.expose_secret(|s| SecretString::from(s.trim()));
        if !core::can_submit(
            &email,
            self.password.len(),
            self.step,
            openwarden::ExposeSecret::expose_secret(&code).len(),
        ) {
            self.message = if self.step == 0 {
                "Enter an email and master password."
            } else {
                "Enter your verification code."
            };
            return;
        }
        let (step, eu) = (self.step, self.eu);
        if step != 0 {
            let Some(challenge) = self.challenge.clone() else {
                self.lock();
                self.message = "Sign in again to verify.";
                return;
            };
            self.message = "Verifying…";
            self.run(move || challenge.submit(step, code));
            return;
        }
        let password = self.password.expose_secret(|s| SecretString::from(s));
        self.password.clear_and_hide();
        self.message = "Connecting to Bitwarden…";
        self.run(move || bitwarden::login(email, password, eu));
    }
    pub fn locked_email(&self) -> Option<&str> {
        self.native_resume
            .as_ref()
            .map(|r| r.email())
            .or_else(|| self.saved.as_ref().map(|s| s.email()))
    }
    pub fn native_encryption(&self) -> Option<&'static str> {
        self.account
            .as_ref()
            .and_then(|account| account.native_encryption())
    }
    pub fn sync_status(&self) -> String {
        if self.cached {
            return "Cached snapshot · reconnecting when available".into();
        }
        if self.auto_sync.failures > 0 {
            return "Sync failed · automatic retry scheduled".into();
        }
        if self.busy() {
            return "Syncing or processing a change…".into();
        }
        match self.auto_sync.last_success {
            Some(last) => {
                let elapsed = last.elapsed().as_secs();
                if elapsed < 60 {
                    "Last sync: just now".into()
                } else {
                    format!("Last sync: {} min ago", elapsed / 60)
                }
            }
            None => "Last sync: not available".into(),
        }
    }
    pub fn native_unreadable(&self) -> usize {
        self.account
            .as_ref()
            .map_or(0, |account| account.native_unreadable())
    }
    pub fn native_mode(&self) -> bool {
        self.account
            .as_ref()
            .is_some_and(|account| account.native_mode())
    }
    fn refresh(&mut self, background: bool) {
        if self.busy() {
            return;
        }
        let Some(account) = self.account.clone() else {
            return;
        };
        if !background {
            self.message = "Syncing…";
        }
        self.background_refresh = background;
        let cached = self.cached;
        self.run(move || {
            if cached {
                account.reconnect()
            } else {
                account.sync()
            }
        });
    }
    pub fn sync(&mut self, change: Option<Change>) {
        if change.is_none() {
            self.refresh(false);
            return;
        }
        if self.busy() {
            return;
        }
        let Some(account) = self.account.clone() else {
            return;
        };
        self.message = "Syncing…";
        if self.cached {
            self.message = "Sync before making changes.";
            return;
        }
        self.run(move || {
            let receipt = if let Some(change) = &change {
                account.change(change)?
            } else {
                None
            };
            let response = account.sync()?;
            if let Some(change) = change
                && let Response::Loaded(_, items, folders, ..) = &response
            {
                match change {
                    Change::Save(mut expected) => {
                        if let Some(id) = receipt.as_ref() {
                            expected.raw["id"] = serde_json::json!(id);
                        }
                        if !expected.raw["id"].is_null()
                            && !items.iter().any(|actual| expected.matches_edit(actual))
                        {
                            return Err("Edit not confirmed. Check the item in Bitwarden.");
                        }
                    }
                    Change::FolderSave { name, .. } => {
                        if let Some(id) = receipt.as_ref()
                            && !folders.iter().any(|folder| {
                                folder.id == *id && folder.name() == name.expose_secret()
                            })
                        {
                            return Err("Folder change unconfirmed. Sync before retrying.");
                        }
                    }
                    Change::Trash(_) | Change::Restore(_) => {
                        if let Some(id) = receipt.as_ref()
                            && !items.iter().any(|item| {
                                item.raw["id"].as_str() == Some(id.as_str())
                                    && item.deleted == matches!(change, Change::Trash(_))
                            })
                        {
                            return Err("Change not confirmed. Sync before retrying.");
                        }
                    }
                }
            }
            Ok(response)
        });
    }
    pub fn results(&self) -> Vec<usize> {
        self.search(&self.query.text, self.filter, self.folder.as_deref())
    }
    pub fn folder_name(&self, id: &str) -> &str {
        self.folders
            .iter()
            .find(|f| f.id == id)
            .map_or("Unknown folder", |f| f.name())
    }
    pub fn search(&self, query: &str, filter: i32, folder: Option<&str>) -> Vec<usize> {
        let q = query.to_lowercase();
        let mut rows: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                if folder.is_some_and(|id| item.raw["folderId"].as_str().unwrap_or_default() != id)
                {
                    return None;
                }
                let score = item.rank(&q, filter);
                (score > 0).then(|| (-score, item.get("name").to_lowercase(), i))
            })
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, _, i)| i).collect()
    }
    pub fn select(&mut self, id: Option<usize>) {
        self.selected = id;
        self.reveal = None;
        self.confirm = false
    }
    pub fn generate(&mut self) {
        let mut sets = vec![b"abcdefghijkmnopqrstuvwxyz".as_slice()];
        if self.uppercase {
            sets.push(b"ABCDEFGHJKLMNPQRSTUVWXYZ")
        }
        if self.digits {
            sets.push(b"23456789")
        }
        if self.symbols {
            sets.push(b"!@#$%&*-_")
        }
        let alphabet = sets.concat();
        let mut rng = rand::rng();
        loop {
            let candidate = zeroize::Zeroizing::new(
                (0..self.length)
                    .map(|_| alphabet[rng.random_range(0..alphabet.len())] as char)
                    .collect::<String>(),
            );
            if sets
                .iter()
                .all(|set| candidate.bytes().any(|b| set.contains(&b)))
            {
                self.generated = SecretInput::new(candidate.as_str());
                break;
            }
        }
    }
    pub fn copy_field(&mut self, index: usize, name: &str) {
        let Some(item) = self.items.get(index) else {
            return;
        };
        if item.deleted {
            return;
        }
        let value = if name == "totp" {
            otp::generate(item.get(name), now())
                .map(|v| v.0)
                .unwrap_or_default()
        } else {
            item.get(name).into()
        };
        self.copy(value)
    }
    pub fn copy(&mut self, value: String) {
        if value.is_empty() {
            self.message = "Nothing to copy.";
            return;
        }
        self.copy = None;
        if cfg!(test)
            || Clipboard::new()
                .and_then(|mut pb| pb.set().exclude_from_history().text(value.as_str()))
                .is_ok()
        {
            self.copy = Some(Copy {
                at: now(),
                value: SecretString::from(value),
            });
            self.message = "Copied";
        } else {
            self.message = "Clipboard unavailable."
        }
    }
    #[cfg(test)]
    pub fn copied(&self) -> Option<&str> {
        use openwarden::ExposeSecret;
        self.copy.as_ref().map(|copy| copy.value.expose_secret())
    }
}

#[test]
fn post_auth_failure_discards_consumed_verification_and_password() {
    let mut state = State::new();
    state.step = 1;
    state.password = SecretInput::new("synthetic fixture password");
    state.code = SecretInput::new("000000");
    let (send, receive) = mpsc::channel();
    state.pending = Some(receive);
    send.send(Ok(Response::AuthenticatedFailure(
        "Synthetic V2 failure [S1].",
    )))
    .unwrap();
    state.tick();
    assert_eq!(state.step, 0);
    assert!(state.password.is_empty() && state.code.is_empty() && state.challenge.is_none());
    assert_eq!(state.message, "Synthetic V2 failure [S1].");
}

#[test]
fn auto_sync_uses_monotonic_interval_and_backoff() {
    let start = Instant::now();
    let mut scheduler = AutoSync::default();
    assert!(!scheduler.ready(start, true, false));
    scheduler.loaded(start, false);
    assert!(!scheduler.ready(start + Duration::from_secs(179), true, false));
    let due = start + Duration::from_secs(180);
    assert!(scheduler.ready(due, true, false));
    assert!(!scheduler.ready(due, false, false));
    assert!(!scheduler.ready(due, true, true)); // busy, editing or confirmation
    scheduler.failed(due);
    assert!(!scheduler.ready(due + Duration::from_secs(359), true, false));
    assert!(scheduler.ready(due + Duration::from_secs(360), true, false));
    for _ in 0..10 {
        scheduler.failed(due);
    }
    assert!(scheduler.ready(due + Duration::from_secs(1800), true, false));
    scheduler.loaded(due, false);
    assert!(scheduler.ready(due + Duration::from_secs(180), true, false));
    scheduler.loaded(due, true);
    assert!(scheduler.ready(due, true, false)); // cached unlock reconnects immediately
}

#[test]
fn lock_drops_pending_refresh_and_schedule() {
    let mut state = State::new();
    state.auto_sync.loaded(Instant::now(), false);
    state.background_refresh = true;
    let (send, receive) = mpsc::channel();
    state.pending = Some(receive);
    state.lock();
    assert!(!state.busy() && !state.background_refresh && state.auto_sync.due.is_none());
    assert!(send.send(Err("synthetic stale response")).is_err());
}

#[test]
fn idle_ticks_do_not_invalidate_locked_view_and_deadlines_still_apply() {
    let mut state = State::new();
    let start = state.last;
    assert!(!state.tick_at(start));
    assert!(!state.tick_at(start + 1));
    state.password = SecretInput::new("synthetic password");
    assert!(state.tick_at(start + state.minutes * 60 + 1));
    assert!(state.password.is_empty());
}

#[test]
fn pending_response_and_clipboard_expiry_still_invalidate() {
    let mut state = State::new();
    let start = state.last;
    let (send, recv) = mpsc::channel();
    state.pending = Some(recv);
    assert!(!state.tick_at(start + 1));
    send.send(Err("Synthetic response")).unwrap();
    assert!(state.tick_at(start + 2));
    assert_eq!(state.message, "Synthetic response");
    state.copy("synthetic only".into());
    let copied = state.copy.as_ref().unwrap().at;
    assert!(!state.tick_at(copied + 29));
    assert!(state.tick_at(copied + 30));
    assert!(state.copy.is_none());
}

#[test]
fn visible_otp_ticks_once_per_second() {
    let mut state = State::new();
    let start = state.last_clock_second;
    state.items.push(Item {
        kind: 1,
        fields: [("totp".into(), SecretString::from("GEZDGNBVGY3TQOJQ"))].into(),
        favorite: false,
        deleted: false,
        raw: serde_json::json!({"id":"fixture"}),
    });
    state.select(Some(0));
    assert!(!state.clock_dirty(start));
    assert!(state.clock_dirty(start + 1));
    assert!(!state.clock_dirty(start + 1));
    state.page = 1;
    assert!(!state.clock_dirty(start + 2));
}
