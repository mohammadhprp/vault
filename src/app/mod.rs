mod editor;
mod favicons;
mod folder_editor;
mod icons;
mod popup;
mod sidebar;
mod state;
#[cfg(test)]
mod tests;
mod theme;
mod tools;
mod ui;
use crate::core;
use rune::{App, AppSpec, Key, KeyEvent, Tx};
use state::State;
use std::time::Duration;

const LOGO: &[u8] = include_bytes!("../../assets/logo.png");

fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    s.touch();
    match event.key {
        Key::Command('q') => {
            s.lock();
            tx.quit()
        }
        Key::Command('w') => tx.close_window(),
        Key::Command('l') => s.lock(),
        Key::Escape if s.page == 3 => s.page = 0,
        _ if s.page == 3 => return false,
        Key::Escape if s.folder_editor.is_some() => s.folder_editor = None,
        Key::Escape if s.editor.is_some() => s.editor = None,
        Key::Escape if s.step != 0 => s.lock(),
        Key::Enter if s.account.is_none() => s.login(),
        _ if s.account.is_none() || s.editor.is_some() => return false,
        Key::Command('f') => tx.focus("search", true),
        Key::Command('r') => s.sync(None),
        Key::Command('n') => s.page = 3,
        Key::Escape if !s.query.text.is_empty() => s.query = rune::TextEdit::new(""),
        Key::Up | Key::Down => {
            let rows = s.results();
            let pos = rows
                .iter()
                .position(|&i| Some(i) == s.selected)
                .map_or(-1, |i| i as i32);
            let next = core::navigate(pos, rows.len(), if event.key == Key::Up { -1 } else { 1 });
            s.select(rows.get(next as usize).copied());
            if let Some(i) = s.selected {
                tx.scroll_into_view(format!("row-{i}"))
            }
        }
        Key::Enter => {
            let rows = s.results();
            if let Some(&i) = rows.first() {
                s.select(s.selected.filter(|v| rows.contains(v)).or(Some(i)));
            }
        }
        _ => return false,
    }
    true
}

pub fn run() {
    let mut app = App::new(AppSpec {
        #[cfg(debug_assertions)]
        scenes: &[
            ("sample", sample),
            ("notes", |s| {
                sample(s);
                s.items[4].fields.insert(
                    "notes".into(),
                    openwarden::SecretString::from(format!(
                        "First line\n{}\n{}\nLast line",
                        "Example text for the note. ".repeat(9),
                        "A".repeat(90)
                    )),
                );
                s.popup.detail = Some(4);
                s.edit(2, Some(4));
            }),
            ("editor", |s| {
                sample(s);
                s.items[0].raw["id"] = serde_json::json!("fixture");
                s.edit(1, Some(0));
                s.popup.editing = true;
            }),
            ("detail", |s| {
                sample(s);
                s.popup.detail = Some(0)
            }),
            ("create", |s| {
                sample(s);
                s.edit(1, None)
            }),
            ("new", |s| {
                sample(s);
                s.page = 3
            }),
            ("generator", |s| {
                sample(s);
                s.generate();
                s.popup.tab = 1
            }),
            ("settings", |s| {
                sample(s);
                s.popup.tab = 3
            }),
            ("codes", |s| {
                sample(s);
                s.popup.tab = 2;
                s.popup.filter = 7
            }),
            ("verification", |s| s.step = 1),
            ("filled", |s| {
                s.email = rune::TextEdit::new("alex@example.invalid");
                s.password = rune::SecretInput::new("example only");
            }),
        ],
        on_key: Some(key),
        ..AppSpec::new("vault", (1080., 710.), State::startup, ui::view)
    })
    .keep_running()
    .on_reopen(|s, _, _| {
        if let Some(main) = &s.main {
            main.open();
            main.focus();
            true
        } else {
            false
        }
    })
    .on_power(|s, event, _| {
        if matches!(
            event,
            rune::PowerEvent::WillSleep | rune::PowerEvent::ScreenLocked
        ) {
            s.lock()
        }
    })
    .on_close(|s, _| {
        if s.account.is_none() {
            s.lock()
        }
        s.reveal = None;
        if s.page == 3 {
            s.page = 0
        }
        s.new_pin.clear_and_hide();
        s.confirm_pin.clear_and_hide();
        s.generated.clear_and_hide();
        s.password.clear_and_hide();
        s.code.clear_and_hide();
        s.editor = None;
        s.folder_editor = None;
        s.query = rune::TextEdit::new("");
        s.confirm = false;
    });
    let handle = app.handle();
    let main = handle.clone();
    handle.update(move |s, _| s.main = Some(main));
    let ticker = handle.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(500));
            ticker.update_if(|s, _| s.tick());
        }
    });
    let _tray = popup::install(&mut app);
    app.run();
}

#[cfg(debug_assertions)]
fn sample(s: &mut State) {
    use crate::bitwarden::{Folder, Item};
    s.folders = vec![
        Folder::new("home", "Personal"),
        Folder::new("work", "Work"),
        Folder::new("", "No folder"),
    ];
    for (kind, name, user) in [
        (1, "GitHub", "alex-example"),
        (1, "Linear", "alex@studio.example"),
        (3, "Travel Visa", ""),
        (5, "Build server", ""),
        (2, "Home Wi-Fi", ""),
        (4, "Alex Morgan", ""),
        (1, "Figma", "alex@studio.example"),
        (1, "iCloud", "alex@example.com"),
        (1, "Notion", "alex@studio.example"),
        (1, "Proton Mail", "alex@example.com"),
        (3, "Studio Mastercard", ""),
        (2, "Travel checklist", ""),
    ] {
        let mut fields = std::collections::BTreeMap::new();
        fields.insert("name".into(), openwarden::SecretString::from(name));
        if kind == 1 {
            for (k, v) in [
                ("username", user),
                ("password", "example only"),
                (
                    "uri",
                    match name {
                        "GitHub" => "https://github.com/login",
                        "Linear" => "https://linear.app/login",
                        "Figma" => "https://www.figma.com/login",
                        "iCloud" => "https://www.icloud.com",
                        "Notion" => "https://www.notion.so/login",
                        _ => "https://mail.proton.me",
                    },
                ),
                ("totp", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"),
            ] {
                fields.insert(k.into(), openwarden::SecretString::from(v));
            }
        }
        s.items.push(Item {
            kind,
            fields,
            favorite: s.items.len() < 2,
            deleted: false,
            raw: serde_json::json!({"folderId":match name {
                "GitHub"|"Linear"|"Figma"|"Build server"|"Studio Mastercard"=>Some("work"),
                "Home Wi-Fi"|"iCloud"|"Travel Visa"=>Some("home"),
                _=>None,
            }}),
        });
    }
    s.select(Some(0));
}
