use super::{
    LOGO, State,
    theme::Theme,
    ui::{TYPES, login, space, status},
};
use crate::core;
use rune::{
    App, Cx, El, Key, KeyEvent, ScrollSpec, SharedWindowSpec, TextEdit, TextStyle, Tray, TrayEvent,
    TrayIcon, TrayItem, TraySpec, Tx, WindowOptions, col, row, text_input,
};
use std::sync::{Arc, Mutex};

const SIZE: (f32, f32) = (408., 570.);

#[derive(Default)]
pub struct Panel {
    query: TextEdit,
    pub(super) filter: i32,
    folder: Option<String>,
    pub(super) tab: usize,
    pub(super) detail: Option<usize>,
    pub(super) reveal: Option<(usize, String)>,
    actions: Option<usize>,
    cursor: Option<usize>,
    filters: bool,
    pub(super) add: bool,
    pub(super) editing: bool,
}

impl Panel {
    pub(super) fn clock_visible(&self, items: &[crate::bitwarden::Item]) -> bool {
        !self.editing
            && !self.add
            && !self.filters
            && self.tab != 1
            && self.tab != 3
            && self.detail.map_or(self.filter == 7, |i| {
                items
                    .get(i)
                    .is_some_and(|item| !item.deleted && !item.get("totp").is_empty())
            })
    }
    pub(super) fn rebind(
        &mut self,
        old: &[crate::bitwarden::Item],
        new: &[crate::bitwarden::Item],
    ) {
        self.detail = self.detail.and_then(|i| old.get(i)).and_then(|item| {
            let id = item.raw["id"].as_str()?;
            new.iter()
                .position(|row| row.raw["id"].as_str() == Some(id))
        });
        self.reveal = None;
        self.actions = None;
        self.cursor = None;
    }
}

fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    s.touch();
    match event.key {
        Key::Escape if s.popup.editing => {
            s.editor = None;
            s.popup.editing = false
        }
        Key::Escape if s.popup.actions.is_some() => s.popup.actions = None,
        Key::Escape if s.popup.detail.is_some() => {
            s.popup.detail = None;
            s.popup.reveal = None
        }
        Key::Escape if s.popup.filters || s.popup.add => {
            s.popup.filters = false;
            s.popup.add = false
        }
        Key::Escape if !s.popup.query.text.is_empty() => s.popup.query = TextEdit::new(""),
        Key::Escape | Key::Command('w') => tx.close_window(),
        Key::Command('l') => s.lock(),
        Key::Enter if s.account.is_none() => s.login(),
        _ if s.account.is_none() || s.popup.editing => return false,
        Key::Command('f') => tx.focus("find", true),
        Key::Down | Key::Up | Key::Enter => {
            let rows = s.search(
                &s.popup.query.text,
                s.popup.filter,
                s.popup.folder.as_deref(),
            );
            let current = rows.iter().position(|&i| Some(i) == s.popup.cursor);
            if event.key == Key::Enter {
                s.popup.detail = rows.get(current.unwrap_or(0)).copied()
            } else {
                let next = core::navigate(
                    current.map_or(-1, |i| i as i32),
                    rows.len(),
                    if event.key == Key::Up { -1 } else { 1 },
                );
                s.popup.cursor = rows.get(next as usize).copied();
                if let Some(i) = s.popup.cursor {
                    tx.scroll_into_view(format!("match-{i}"))
                }
            }
        }
        _ => return false,
    }
    true
}

fn panel_spec() -> SharedWindowSpec<State> {
    SharedWindowSpec::new("quick", "vault", SIZE, view)
        // A nonactivating launcher can leave keyboard input with Terminal.
        .options(
            WindowOptions::default()
                .borderless(true)
                .transparent(true)
                .resizable(false)
                .always_on_top(true),
        )
        .on_key(key)
        .on_focus(|s, focused, tx| {
            s.popup_visible = focused;
            if !focused {
                tx.close_window()
            } else {
                tx.focus(
                    if s.account.is_some() {
                        "find"
                    } else if s.step != 0 {
                        "code"
                    } else if s.locked_email().is_some() {
                        "password"
                    } else {
                        "email"
                    },
                    false,
                )
            }
        })
        .on_close(|s, _| {
            s.popup_visible = false;
            if s.popup.editing {
                s.editor = None
            }
            s.popup = Panel::default();
            s.generated.clear_and_hide();
            s.show_generated = false;
            s.pin_setup = false;
            s.new_pin.clear_and_hide();
            s.confirm_pin.clear_and_hide();
            if s.account.is_none() && !s.busy() && s.step == 0 {
                s.password.clear_and_hide()
            }
        })
}

#[test]
fn quick_panel_releases_native_window_on_close() {
    assert!(!panel_spec().keep_running);
}

pub fn install(app: &mut App<State>) -> Option<Arc<Mutex<Option<Tray>>>> {
    // Register the fixture only for explicitly selected quick-access tooling. A real
    // panel is opened on demand and released on close, never retained hidden at startup.
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args
        .iter()
        .any(|a| a.starts_with("--") && a != "--vault-smoke-test")
    {
        #[cfg(debug_assertions)]
        if args
            .windows(2)
            .any(|a| a[0] == "--window" && a[1] == "quick")
            || args.iter().any(|a| a == "--list-windows")
        {
            app.shared_window(panel_spec());
        }
        return None;
    }
    let holder: Arc<Mutex<Option<Tray>>> = Arc::default();
    let weak = Arc::downgrade(&holder);
    let main = app.handle();
    let icon = TrayIcon::from_png_resized(LOGO, 40)
        .unwrap()
        .point_size(20., 20.);
    let spec = TraySpec::new("io.github.mohammadhprp.vault", "vault", icon)
        .tooltip("vault")
        .menu_on_primary_click(false)
        .menu(vec![
            TrayItem::action("open", "Open vault"),
            TrayItem::action("lock", "Lock vault"),
            TrayItem::action("updates", "Check for Updates…"),
            TrayItem::Separator,
            TrayItem::action("quit", "Quit vault"),
        ]);
    let active_panel = Arc::new(Mutex::new(None::<rune::WindowHandle>));
    let tray = Tray::new(spec, move |event| match event {
        TrayEvent::Activate { .. } => {
            main.update_if(|s, _| s.tick());
            let Ok(mut active) = active_panel.lock() else {
                return;
            };
            if let Some(panel) = active.as_ref().filter(|panel| !panel.is_closed()) {
                panel.focus();
                return;
            }
            let panel = main.open_shared_window(panel_spec());
            if let Some(holder) = weak.upgrade()
                && let Ok(lock) = holder.lock()
                && let Some([x, y, w, h]) = lock.as_ref().and_then(Tray::rect)
            {
                for d in rune::displays() {
                    let (left, top) = d.position;
                    if x < left
                        || x >= left + d.size.0 as i32
                        || y < top
                        || y >= top + d.size.1 as i32
                    {
                        continue;
                    }
                    let ((l, t), (width, _)) = d.work_area();
                    let pw = (SIZE.0 as f64 * d.scale) as i32;
                    let px = (x + w / 2 - pw / 2).clamp(l, (l + width as i32 - pw).max(l));
                    panel.set_position((px, t.max(y + h) + 4));
                    break;
                }
            }
            *active = Some(panel);
        }
        TrayEvent::Menu(id) => match id.as_str() {
            "open" => {
                main.open();
                main.focus()
            }
            "lock" => main.update(|s, _| s.lock()),
            "updates" => {
                main.update(|s, _| s.updates.check(true));
                main.open();
                main.focus();
            }
            "quit" => main.update(|s, tx| {
                s.lock();
                tx.quit()
            }),
            _ => {}
        },
        _ => {}
    })
    .expect("Unable to create menu bar item");
    *holder.lock().unwrap() = Some(tray);
    Some(holder)
}

pub(super) fn edit(s: &mut State, kind: i32, index: Option<usize>) {
    if s.editor.is_some() {
        s.message = "Finish your open edit first.";
        return;
    }
    s.edit_in_folder(kind, index, s.popup.folder.clone());
    s.popup.editing = s.editor.is_some();
    s.popup.add = false;
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = Theme::new(cx.system_dark());
    let p = &s.popup;
    let mut panel = col()
        .w_full()
        .h_full()
        .radius(12.)
        .clip_rounded(12.)
        .border(1., t.border)
        .fill(t.bg);
    let header = row()
        .w_full()
        .h(46.)
        .px(12.)
        .gap(8.)
        .items_center()
        .fill(t.panel)
        .child(t.title("vault"))
        .child(space())
        .child(
            t.icon_button("expand", "Open vault", &super::icons::ARROW, |s| {
                if let Some(h) = &s.main {
                    h.open();
                    h.focus()
                }
            }),
        );
    if s.account.is_none() && s.items.is_empty() {
        return panel
            .child(header)
            .child(col().grow(1.).center().child(login(s, &t)));
    }
    panel = panel.child(header.child(t.icon_button(
        "lock",
        "Lock vault",
        &super::icons::LOCK,
        State::lock,
    )));
    let content = if let Some(editor) = &s.editor
        && p.editing
    {
        super::editor::view(editor, &t, s)
    } else if p.add {
        super::tools::new_item(&t, true)
    } else if p.filters {
        let mut menu = col()
            .padding(16.)
            .gap(2.)
            .grow(1.)
            .min_h(0.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(
                row()
                    .items_center()
                    .child(t.title("Filter vault"))
                    .child(space())
                    .child(
                        t.icon_button("cancel", "Close filters", &super::icons::CLOSE, |s| {
                            s.popup.filters = false
                        }),
                    ),
            );
        for i in [0, 6, 7, 1, 2, 3, 4, 5] {
            if i == 1 {
                menu = menu.child(t.meta("Categories"))
            }
            menu = menu.child(t.option(
                TYPES[i],
                TYPES[i],
                super::icons::TYPES[i],
                p.folder.is_none() && p.filter == i as i32,
                move |s| {
                    s.popup.filter = i as i32;
                    s.popup.folder = None;
                    s.popup.filters = false;
                    s.popup.actions = None;
                    s.popup.cursor = None;
                },
            ));
        }
        menu = menu.child(t.meta("My folders"));
        for f in &s.folders {
            let id = f.id.clone();
            menu = menu.child(t.option(
                &format!("folder-{id}"),
                f.name(),
                &super::icons::FOLDER,
                p.folder.as_ref() == Some(&id),
                move |s| {
                    s.popup.folder = Some(id.clone());
                    s.popup.filter = 0;
                    s.popup.filters = false;
                    s.popup.actions = None;
                    s.popup.cursor = None;
                },
            ));
        }
        menu
    } else if p.tab == 1 || p.tab == 3 {
        super::tools::view(s, &t, if p.tab == 1 { 1 } else { 2 }, true)
    } else if let Some(i) = p.detail.filter(|i| *i < s.items.len()) {
        details(s, &t, i)
    } else {
        results(s, &t)
    };
    panel = panel.child(content);
    if s.native_unreadable() > 0 {
        panel = panel.child(super::ui::partial_records(&t, s))
    } else if s.cached {
        panel = panel.child(super::ui::cached(&t))
    }
    if !s.message.is_empty() {
        panel = panel.child(row().px(12.).py(6.).child(status(s, &t)))
    }
    if p.editing && s.editor.is_some() {
        return panel;
    }
    let mut tabs = row()
        .h(52.)
        .w_full()
        .items_center()
        .gap(4.)
        .px(8.)
        .fill(t.panel);
    for (i, name) in ["Vault", "Generator", "Codes", "Settings"]
        .iter()
        .enumerate()
    {
        use super::icons::*;
        let color = if p.tab == i { t.accent } else { t.muted };
        tabs = tabs.child(
            col()
                .key(*name)
                .role("button")
                .label(*name)
                .center()
                .gap(4.)
                .radius(8.)
                .hover_fill(t.hover)
                .child(rune::icon([&VAULT, &GENERATOR, &CLOCK, &SETTINGS][i], 18.).color(color))
                .child(t.meta(name).color(color))
                .on_press(move |s: &mut State| {
                    s.touch();
                    if i == 1 {
                        s.generate()
                    } else {
                        s.generated.clear_and_hide();
                        s.show_generated = false
                    }
                    s.popup = Panel {
                        tab: i,
                        filter: if i == 2 { 7 } else { 0 },
                        ..Default::default()
                    };
                })
                .grow(1.)
                .px(6.),
        )
    }
    panel.child(tabs)
}

fn results(s: &State, t: &Theme) -> El {
    let p = &s.popup;
    let rows = s.search(&p.query.text, p.filter, p.folder.as_deref());
    let heading = p
        .folder
        .as_deref()
        .map_or(TYPES[p.filter as usize], |id| s.folder_name(id));
    let body = col()
        .grow(1.)
        .min_h(0.)
        .padding(12.)
        .gap(10.)
        .child(
            row()
                .items_center()
                .child(t.button("filters", &format!("{heading}  ▾"), false, |s| {
                    s.popup.filters = true
                }))
                .child(space())
                .child(t.button("add", "+ New", true, |s| s.popup.add = true)),
        )
        .child(
            t.search(
                text_input(&p.query, TextStyle::new(13., 400.))
                    .key("find")
                    .label("Search vault")
                    .placeholder("Search vault", t.muted)
                    .on_edit(|s: &mut State| &mut s.popup.query),
                false,
            ),
        );
    let mut list = col().grow(1.).min_h(0.).gap(3.).scroll(ScrollSpec {
        stick_bottom: false,
    });
    if rows.is_empty() {
        list = list.child(t.meta("No matching items"))
    }
    let mut last = None;
    for i in rows {
        let item = &s.items[i];
        if last != Some(item.favorite) && p.query.text.is_empty() {
            list = list.child(if item.favorite {
                row()
                    .gap(6.)
                    .items_center()
                    .child(rune::icon(&super::icons::STAR, 14.).color(t.warning))
                    .child(t.meta("Favorites"))
            } else {
                t.meta("Items")
            });
            last = Some(item.favorite);
        }
        let sub = if item.kind == 5 && !item.get("keyFingerprint").is_empty() {
            item.get("keyFingerprint")
        } else if item.get("username").is_empty() {
            TYPES[item.kind as usize]
        } else {
            item.get("username")
        };
        if p.filter == 7 {
            list = list.child(super::tools::code(s, t, i, p.cursor == Some(i)));
            continue;
        }
        let line = row()
            .items_center()
            .gap(6.)
            .h(52.)
            .px(8.)
            .radius(8.)
            .fill(if p.cursor == Some(i) {
                t.selected
            } else {
                t.bg
            })
            .hover_fill(t.hover)
            .child(super::icons::badge(s, item, 32.))
            .child(
                col()
                    .key(format!("match-{i}"))
                    .grow(1.)
                    .min_w(0.)
                    .gap(3.)
                    .child(t.label(item.get("name")))
                    .child(t.meta(sub))
                    .on_press(move |s: &mut State| {
                        s.touch();
                        s.popup.detail = Some(i)
                    }),
            )
            .child(
                row()
                    .size(30., 30.)
                    .center()
                    .radius(8.)
                    .key(format!("actions-{i}"))
                    .role("button")
                    .label("Copy field")
                    .hover_fill(t.selected)
                    .child(rune::icon(&super::icons::COPY, 17.).color(t.muted))
                    .on_press(move |s: &mut State| {
                        s.touch();
                        s.popup.actions = if s.popup.actions == Some(i) {
                            None
                        } else {
                            Some(i)
                        }
                    }),
            )
            .child(
                t.icon_button(
                    &format!("more-{i}"),
                    "View item",
                    &super::icons::RIGHT,
                    move |s| s.popup.detail = Some(i),
                )
                .px(6.),
            );
        list = list.child(line);
        if p.actions == Some(i) {
            for k in item.fields.keys().filter(|k| !item.get(k).is_empty()) {
                let field = k.clone();
                list = list.child(t.option(
                    &format!("copy-{i}-{k}"),
                    &format!("Copy {}", caption(k)),
                    &super::icons::COPY,
                    false,
                    move |s| {
                        s.copy_field(i, &field);
                        s.popup.actions = None;
                    },
                ))
            }
        }
    }
    body.child(list)
}

pub fn caption(field: &str) -> &str {
    match field {
        "totp" => "verification code",
        "uri" => "website",
        "keyFingerprint" => "fingerprint",
        "publicKey" => "public key",
        "privateKey" => "private key",
        "cardholderName" => "cardholder",
        "expMonth" => "expiry month",
        "expYear" => "expiry year",
        _ => field,
    }
}

fn details(s: &State, t: &Theme, i: usize) -> El {
    let pane = col()
        .key("detail-scroll")
        .grow(1.)
        .min_h(0.)
        .padding(14.)
        .gap(8.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    col()
        .key("item-detail")
        .grow(1.)
        .min_h(0.)
        .child(row().px(8.).child(t.button("back", "‹  Back", false, |s| {
            s.popup.detail = None;
            s.popup.reveal = None
        })))
        .child(super::ui::item_view(s, t, i, pane, true))
}

#[test]
fn background_sync_rebinds_detail_without_revealing_secrets() {
    use crate::bitwarden::Item;
    let item = |id: &str| Item {
        kind: 1,
        favorite: false,
        deleted: false,
        fields: Default::default(),
        raw: serde_json::json!({"id":id}),
    };
    let old = vec![item("a"), item("b")];
    let new = vec![item("b"), item("a")];
    let mut panel = Panel {
        detail: Some(0),
        reveal: Some((0, "password".into())),
        actions: Some(0),
        cursor: Some(0),
        ..Default::default()
    };
    panel.rebind(&old, &new);
    assert_eq!(panel.detail, Some(1));
    assert!(panel.reveal.is_none() && panel.actions.is_none() && panel.cursor.is_none());
    panel.rebind(&new, &[item("b")]);
    assert!(panel.detail.is_none());
}
