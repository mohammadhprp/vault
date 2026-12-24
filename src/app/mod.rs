mod editor;
mod state;
mod theme;
mod ui;
use crate::core;
use rune::{App, AppSpec, Key, KeyEvent, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx};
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
        Key::Escape if s.editor.is_some() => s.editor = None,
        Key::Escape if s.step != 0 => s.lock(),
        Key::Enter if s.account.is_none() => s.login(),
        _ if s.account.is_none() || s.editor.is_some() => return false,
        Key::Command('f') => tx.focus("search", true),
        Key::Command('r') => s.sync(None),
        Key::Command('n') => s.edit(1, None),
        Key::Escape if !s.query.text.is_empty() => s.query = rune::TextEdit::new(""),
        Key::Escape if s.quick => tx.close_window(),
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
            if let Some(&i) = s.results().first() {
                s.select(s.selected.filter(|v| s.results().contains(v)).or(Some(i)));
                s.details = true
            }
        }
        _ => return false,
    }
    true
}

fn mode(s: &mut State, tx: &mut Tx, quick: bool) {
    s.tick();
    s.quick = quick;
    s.details = false;
    s.page = 0;
    s.reveal = false;
    tx.set_window_size_limits(Some(if quick { (390., 490.) } else { (860., 540.) }), None);
    tx.resize_window_instant(if quick { (420., 590.) } else { (1080., 710.) });
    tx.focus(
        if s.account.is_some() {
            "search"
        } else {
            "email"
        },
        false,
    );
}

pub fn run() {
    let app = App::new(AppSpec {
        on_key: Some(key),
        ..AppSpec::new("vault", (1080., 710.), State::new, ui::view)
    })
    .accessory()
    .keep_running()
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
        s.reveal = false;
        s.generated.clear_and_hide();
        s.password.clear_and_hide();
        s.code.clear_and_hide();
        s.editor = None;
        s.query = rune::TextEdit::new("");
        s.confirm = false;
    });
    let handle = app.handle();
    let ticker = handle.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(500));
            ticker.update(|s, _| s.tick());
        }
    });
    let headless = std::env::args().skip(1).any(|a| a.starts_with("--"));
    let _tray = if headless {
        None
    } else {
        let icon = TrayIcon::from_png_resized(LOGO, 40)
            .unwrap()
            .point_size(20., 20.);
        let spec = TraySpec::new("io.github.mohammadhprp.vault", "vault", icon)
            .tooltip("vault")
            .menu(vec![
                TrayItem::action("quick", "Quick Access"),
                TrayItem::action("open", "Open vault"),
                TrayItem::action("lock", "Lock vault"),
                TrayItem::Separator,
                TrayItem::action("quit", "Quit vault"),
            ]);
        let h = handle.clone();
        Some(
            Tray::new(spec, move |event| {
                let action = match event {
                    TrayEvent::Activate { .. } => "quick".into(),
                    TrayEvent::Menu(id) => id,
                    _ => return,
                };
                match action.as_str() {
                    "lock" => h.update(|s, _| s.lock()),
                    "quit" => h.update(|s, tx| {
                        s.lock();
                        tx.quit()
                    }),
                    _ => {
                        h.open();
                        h.focus();
                        h.update(move |s, tx| mode(s, tx, action == "quick"))
                    }
                }
            })
            .expect("Unable to create menu bar item"),
        )
    };
    app.run();
}
