use super::editor::Editor;
use crate::{
    bitwarden::{self, Account, Change, Item, Response},
    core, otp,
};
use arboard::{Clipboard, SetExtApple};
use openwarden::SecretString;
use rand::Rng;
use rune::{Pixels, SecretInput, TextEdit, TrayIcon};
use std::{
    sync::mpsc::{self, Receiver},
    time::{SystemTime, UNIX_EPOCH},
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
        use openwarden::ExposeSecret;
        if let Ok(mut pb) = Clipboard::new()
            && let Ok(text) = pb.get_text()
            && text == self.value.expose_secret()
        {
            let _ = pb.clear();
        }
    }
}

pub struct State {
    pub logo: Pixels,
    pub email: TextEdit,
    pub password: SecretInput,
    pub code: SecretInput,
    pub eu: bool,
    pub step: i32,
    pub account: Option<std::sync::Arc<Account>>,
    pub items: Vec<Item>,
    pub folders: Vec<bitwarden::Folder>,
    // None includes every folder. An empty ID selects unfiled items.
    pub folder: Option<String>,
    pub folders_hidden: bool,
    pub query: TextEdit,
    pub filter: i32,
    pub selected: Option<usize>,
    pub popup: super::popup::Panel,
    pub main: Option<rune::AppHandle<State>>,
    pub page: i32,
    pub reveal: Option<String>,
    pub categories_hidden: bool,
    pub confirm: bool,
    pub message: &'static str,
    pub minutes: u64,
    pub generated: SecretInput,
    pub length: usize,
    pub editor: Option<Editor>,
    pending: Option<Receiver<bitwarden::Result<Response>>>,
    last: u64,
    copy: Option<Copy>,
}

impl State {
    pub fn new() -> Self {
        let pic = TrayIcon::from_png_resized(super::LOGO, 320).unwrap();
        Self {
            logo: Pixels::from_rgba(pic.width, pic.height, pic.rgba),
            email: TextEdit::new(""),
            password: SecretInput::empty(),
            code: SecretInput::empty(),
            eu: false,
            step: 0,
            account: None,
            items: vec![],
            folders: vec![],
            folder: None,
            folders_hidden: false,
            query: TextEdit::new(""),
            filter: 0,
            selected: None,
            popup: super::popup::Panel::default(),
            main: None,
            page: 0,
            reveal: None,
            categories_hidden: false,
            confirm: false,
            message: "",
            minutes: 5,
            generated: SecretInput::empty(),
            length: 24,
            editor: None,
            pending: None,
            last: now(),
            copy: None,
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
        self.popup = Default::default();
        self.pending = None;
        self.account = None;
        self.items.clear();
        self.folders.clear();
        self.folder = None;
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
    pub fn tick(&mut self) {
        let time = now();
        if time < self.last || core::expired(time - self.last, self.minutes) {
            self.lock();
            return;
        }
        if self
            .copy
            .as_ref()
            .is_some_and(|c| time.saturating_sub(c.at) >= 30)
        {
            self.copy = None;
            if self.message == "Copied" {
                self.message = ""
            }
        }
        if let Some(rx) = &self.pending {
            let response = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Err("Operation interrupted."),
            };
            self.pending = None;
            match response {
                Ok(Response::Verify(step)) => {
                    self.step = step;
                    self.code.clear_and_hide();
                    self.message = "";
                }
                Ok(Response::Loaded(account, items, folders)) => {
                    if self
                        .folder
                        .as_ref()
                        .is_some_and(|id| !folders.iter().any(|f| &f.id == id))
                    {
                        self.folder = None
                    }
                    self.folders = folders;
                    self.popup = Default::default();
                    self.account = Some(account);
                    self.items = items;
                    self.editor = None;
                    self.select(None);
                    self.password.clear_and_hide();
                    self.code.clear_and_hide();
                    self.step = 0;
                    self.message = "";
                }
                Err(message) => {
                    self.message = message;
                    self.code.clear_and_hide();
                    if self.step == 0 {
                        self.password.clear_and_hide()
                    }
                }
            }
        }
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
        let email = self.email.text.trim().to_lowercase();
        if !core::can_submit(&email, self.password.len(), self.step, self.code.len()) {
            self.message = if self.step == 0 {
                "Enter an email and master password."
            } else {
                "Enter your verification code."
            };
            return;
        }
        let (step, eu) = (self.step, self.eu);
        let password = self.password.expose_secret(|s| SecretString::from(s));
        let code = self.code.expose_secret(|s| SecretString::from(s.trim()));
        self.message = "Connecting to Bitwarden…";
        self.run(move || bitwarden::login(email, password, eu, step, code));
    }
    pub fn sync(&mut self, change: Option<Change>) {
        if self.busy() {
            return;
        }
        let Some(account) = self.account.clone() else {
            return;
        };
        self.message = "Syncing…";
        self.run(move || {
            if let Some(change) = change {
                account.change(change)?
            }
            account.sync()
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
        let alphabet = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*-_";
        let mut rng = rand::rng();
        self.generated = SecretInput::new(
            (0..self.length)
                .map(|_| alphabet[rng.random_range(0..alphabet.len())] as char)
                .collect::<String>(),
        );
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
        if Clipboard::new()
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
}
