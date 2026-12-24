use super::{State, editor, state::now, theme::Theme};
use crate::{bitwarden::Change, core, otp};
use rune::{
    Color, Cx, El, ScrollSpec, TextEdit, TextStyle, col, el, row, secret_input, text, text_input,
};

const TYPES: [&str; 9] = [
    "All items",
    "Logins",
    "Secure notes",
    "Cards",
    "Identities",
    "SSH keys",
    "Favorites",
    "Authenticator",
    "Trash",
];
fn space() -> El {
    el().grow(1.)
}
fn logo(s: &State, size: f32) -> El {
    el().size(size, size).pixels(&s.logo)
}
fn status(s: &State, t: &Theme) -> El {
    let (label, color) = match s.message {
        "Copied" => ("✓  Copied · clears in 30 seconds", t.success),
        _ if s.busy() => (s.message, t.muted),
        _ => (s.message, t.danger),
    };
    text(label.to_owned())
        .font(TextStyle::new(12., 500.))
        .color(color)
}
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = Theme::new(cx.system_dark());
    let root = col().w_full().h_full().fill(t.bg);
    if s.account.is_none() {
        return root.center().fill(t.side).child(login(s, &t));
    }
    let mut body = row().grow(1.).min_h(0.).w_full();
    if !s.quick {
        body = body
            .child(sidebar(s, &t))
            .child(el().w(1.).h_full().fill(t.border))
    }
    if let Some(e) = &s.editor {
        body = body.child(editor::view(e, &t))
    } else if s.page != 0 {
        body = body.child(tools(s, &t))
    } else {
        if !s.quick || !s.details {
            body = body.child(list(s, &t))
        }
        if !s.quick || s.details {
            body = body
                .child(el().w(1.).h_full().fill(t.border))
                .child(detail(s, &t))
        }
    }
    let mut out = root.child(body);
    if !s.message.is_empty() {
        out = out.child(row().px(16.).py(8.).child(status(s, &t)))
    }
    if s.quick {
        let mut tabs = row().w_full().h(52.).center().gap(8.).fill(t.side);
        for (page, name) in ["Vault", "Generator", "Settings"].iter().enumerate() {
            tabs = tabs.child(t.button(name, name, s.page == page as i32, move |s| {
                s.page = page as i32;
                s.details = false;
                s.reveal = false
            }))
        }
        out = out.child(tabs);
    }
    out
}

fn login(s: &State, t: &Theme) -> El {
    let mut art = row().w_full().h(112.).center().radius(12.).fill(t.selected);
    for i in 0..14 {
        for j in 0..6 {
            let size = if i < 7 { 6 - i } else { i - 7 } as f32;
            art = art.child(
                el().size(size, size)
                    .radius(4.)
                    .absolute(12. + i as f32 * 22., 10. + j as f32 * 17.)
                    .fill(t.blue.alpha(0.15)),
            );
        }
    }
    let mut panel = col()
        .w(366.)
        .padding(24.)
        .gap(12.)
        .radius(16.)
        .fill(t.panel)
        .border(1., t.border)
        .child(art.child(logo(s, 108.)));
    let style = TextStyle::new(13., 400.);
    if s.step == 0 {
        panel = panel
            .child(t.title("Sign in to vault"))
            .child(t.meta("Connect your personal Bitwarden account."))
            .child(
                t.field(
                    text_input(&s.email, style)
                        .key("email")
                        .label("Email")
                        .placeholder("Email address", t.muted)
                        .on_edit(|s: &mut State| &mut s.email),
                ),
            )
            .child(
                t.field(
                    secret_input(&s.password, style)
                        .key("password")
                        .label("Master password")
                        .placeholder("Master password", t.muted)
                        .on_secret_edit(|s: &mut State| &mut s.password),
                ),
            )
            .child(
                row()
                    .items_center()
                    .child(t.meta("Server"))
                    .child(space())
                    .child(t.button(
                        "server",
                        if s.eu {
                            "bitwarden.eu  ▾"
                        } else {
                            "bitwarden.com  ▾"
                        },
                        false,
                        |s| {
                            if !s.busy() {
                                s.eu = !s.eu
                            }
                        },
                    )),
            );
    } else {
        panel = panel
            .child(t.title(if s.step == 1 {
                "Verify this device"
            } else {
                "Two-step login"
            }))
            .child(t.meta(if s.step == 2 {
                "Enter the code from your authenticator."
            } else {
                "Enter the code Bitwarden emailed you."
            }))
            .child(
                t.field(
                    secret_input(&s.code, style)
                        .key("code")
                        .label("Verification code")
                        .placeholder("Verification code", t.muted)
                        .on_secret_edit(|s: &mut State| &mut s.code),
                ),
            )
            .child(t.button("back", "Back to sign in", false, State::lock));
    }
    if !s.busy() {
        panel = panel.child(
            t.button(
                "submit",
                if s.step == 0 { "Sign in" } else { "Verify" },
                true,
                State::login,
            )
            .w_full(),
        )
    }
    if !s.message.is_empty() {
        panel = panel.child(status(s, t))
    }
    panel
}

fn sidebar(s: &State, t: &Theme) -> El {
    let mut side = col()
        .w(220.)
        .h_full()
        .padding(12.)
        .gap(4.)
        .fill(t.side)
        .child(
            row()
                .items_center()
                .gap(8.)
                .h(52.)
                .child(logo(s, 38.))
                .child(text("vault").font(TextStyle::new(15., 600.)).color(t.ink)),
        );
    for i in [0, 6, 7, 1, 2, 3, 4, 5, 8] {
        if i == 1 {
            side = side.child(row().padding(8.).child(t.meta("Types")))
        }
        let count = s.items.iter().filter(|item| item.rank("", i) > 0).count();
        let active = s.page == 0 && s.filter == i;
        side = side.child(
            row()
                .key(format!("filter-{i}"))
                .h(32.)
                .px(10.)
                .gap(8.)
                .items_center()
                .radius(8.)
                .fill(if active { t.selected } else { t.side })
                .hover_fill(t.hover)
                .child(t.label(TYPES[i as usize]).grow(1.))
                .child(t.meta(&count.to_string()))
                .on_press(move |s: &mut State| {
                    s.touch();
                    s.page = 0;
                    s.filter = i;
                    s.query = TextEdit::new("");
                    s.select(None)
                }),
        );
    }
    side.child(space())
        .child(t.button("tools", "Password generator", false, |s| s.page = 1))
        .child(t.button("settings", "Settings", false, |s| s.page = 2))
        .child(
            row()
                .gap(8.)
                .child(t.button("sync", "Sync", false, |s| s.sync(None)))
                .child(t.button("lock", "Lock  ⌘L", false, State::lock)),
        )
}

fn list(s: &State, t: &Theme) -> El {
    let mut panel = col().h_full().gap(8.).padding(12.);
    panel = if s.quick {
        panel.grow(1.)
    } else {
        panel.w(300.)
    };
    let heading = if s.quick {
        "Quick Access"
    } else {
        TYPES[s.filter as usize]
    };
    let action = if s.quick {
        t.button("lock", "Lock", false, State::lock)
    } else {
        t.button("new", "+ New", true, |s| s.page = 3)
    };
    panel = panel
        .child(
            row()
                .items_center()
                .h(40.)
                .child(t.title(heading))
                .child(space())
                .child(action),
        )
        .child(
            t.field(
                text_input(&s.query, TextStyle::new(13., 400.))
                    .key("search")
                    .label("Search vault")
                    .placeholder("Search vault                         ⌘F", t.muted)
                    .on_edit(|s: &mut State| &mut s.query),
            ),
        );
    if s.quick {
        let mut filters = row().gap(6.);
        for (i, title) in [(0, "All"), (6, "Favorites"), (7, "Codes"), (5, "SSH")] {
            filters = filters.child(t.button(title, title, s.filter == i, move |s| s.filter = i));
        }
        panel = panel.child(filters)
    }
    let mut rows = col().key("results").grow(1.).min_h(0.).scroll(ScrollSpec {
        stick_bottom: false,
    });
    let results = s.results();
    if results.is_empty() {
        rows = rows.child(t.meta("No matching items"))
    }
    for i in results {
        let item = &s.items[i];
        let name = item.get("name");
        let sub = if item.get("username").is_empty() {
            TYPES[item.kind as usize]
        } else {
            item.get("username")
        };
        let mut line = row()
            .key(format!("row-{i}"))
            .items_center()
            .gap(8.)
            .h(56.)
            .px(8.)
            .radius(8.)
            .fill(if s.selected == Some(i) {
                t.selected
            } else {
                t.bg
            })
            .hover_fill(t.hover)
            .child(
                row()
                    .size(32., 32.)
                    .center()
                    .fill(t.selected)
                    .radius(8.)
                    .child(
                        t.label(&name.chars().take(1).collect::<String>().to_uppercase())
                            .color(t.blue),
                    ),
            )
            .child(
                col()
                    .grow(1.)
                    .min_w(0.)
                    .gap(3.)
                    .child(
                        text(name.to_owned())
                            .font(TextStyle::new(14., 500.))
                            .truncate()
                            .color(t.ink),
                    )
                    .child(t.meta(sub)),
            )
            .on_press(move |s: &mut State| {
                s.touch();
                s.select(Some(i))
            });
        if item.favorite {
            line = line.child(text("★").color(t.warning))
        }
        if s.quick && !item.deleted {
            for (field, label) in [("username", "User"), ("password", "Pass"), ("totp", "Code")] {
                if !item.get(field).is_empty() {
                    line = line.child(
                        t.button(&format!("{field}-{i}"), label, false, move |s| {
                            s.copy_field(i, field)
                        })
                        .px(6.),
                    )
                }
            }
        }
        rows = rows.child(line)
    }
    panel.child(rows)
}

fn detail(s: &State, t: &Theme) -> El {
    let mut pane = col()
        .grow(1.)
        .min_w(0.)
        .h_full()
        .gap(12.)
        .padding(20.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let Some(i) = s.selected.filter(|i| s.results().contains(i)) else {
        return pane
            .center()
            .child(logo(s, 88.))
            .child(t.title("Select an item"))
            .child(t.meta("Search with ⌘F or browse your vault."));
    };
    let item = &s.items[i];
    if s.quick {
        pane = pane.child(t.button("back", "‹  Back", false, |s| s.select(None)))
    }
    pane = pane.child(t.title(item.get("name")));
    if item.deleted {
        return pane.child(t.button("restore", "Restore", true, move |s| {
            if let Some(item) = s.items.get(i) {
                s.sync(Some(Change::Restore(item.raw.clone())))
            }
        }));
    }
    pane = pane.child(
        row()
            .gap(8.)
            .child(t.button("edit", "Edit", false, move |s| {
                if let Some(item) = s.items.get(i) {
                    s.edit(item.kind, Some(i))
                }
            }))
            .child(t.button(
                "reveal",
                if s.reveal { "Hide" } else { "Reveal" },
                false,
                |s| s.reveal = !s.reveal,
            )),
    );
    for (field, _) in &item.fields {
        if field == "name" || item.get(field).is_empty() {
            continue;
        }
        let key = field.clone();
        let value = if field == "totp" {
            otp::generate(item.get(field), now())
                .map_or("Invalid TOTP".into(), |(v, n)| format!("{v}   {n}s"))
        } else if !s.reveal && core::sensitive(field) {
            "••••••••••••".into()
        } else {
            item.get(field).to_string()
        };
        pane = pane.child(
            row()
                .items_center()
                .padding(12.)
                .radius(8.)
                .fill(t.panel)
                .border(1., t.border)
                .child(
                    col().min_w(0.).grow(1.).gap(6.).child(t.meta(field)).child(
                        text(value)
                            .font(TextStyle::new(14., 500.).mono())
                            .color(t.ink)
                            .truncate(),
                    ),
                )
                .child(t.button(&format!("copy-{field}"), "Copy", false, move |s| {
                    s.copy_field(i, &key)
                })),
        );
    }
    pane.child(t.button(
        "trash",
        if s.confirm {
            "Confirm move to Trash"
        } else {
            "Move to Trash"
        },
        false,
        move |s| {
            if s.confirm {
                if let Some(item) = s.items.get(i) {
                    s.sync(Some(Change::Trash(item.raw.clone())))
                }
            } else {
                s.confirm = true
            }
        },
    ))
}

fn tools(s: &State, t: &Theme) -> El {
    let mut pane = col().grow(1.).padding(24.).gap(16.);
    if s.page == 3 {
        pane = pane.child(t.title("New item"));
        for (i, label) in TYPES.iter().enumerate().take(6).skip(1) {
            pane = pane.child(t.button(label, label, false, move |s| {
                s.page = 0;
                s.edit(i as i32, None)
            }))
        }
    } else if s.page == 1 {
        pane = pane
            .child(t.title("Password generator"))
            .child(
                row()
                    .items_center()
                    .gap(16.)
                    .child(t.button("minus", "−", false, |s| {
                        s.length = s.length.saturating_sub(1).max(14);
                        s.generate()
                    }))
                    .child(t.label(&format!("{} characters", s.length)))
                    .child(t.button("plus", "+", false, |s| {
                        s.length = (s.length + 1).min(100);
                        s.generate()
                    })),
            )
            .child(t.button("generate", "Generate password", true, State::generate));
        if !s.generated.is_empty() {
            let mut strength = row().gap(4.).role("img").label("Generated password length");
            for n in [14, 16, 20, 24, 32] {
                strength = strength.child(el().grow(1.).h(5.).radius(2.).fill(if s.length >= n {
                    Color::srgb(0xfcba00)
                } else {
                    t.border
                }));
            }
            pane = pane.child(strength).child(t.meta(if s.length >= 20 {
                "Very strong random password"
            } else {
                "Strong random password"
            }));
            pane = pane.child(t.label("••••••••••••••••")).child(t.button(
                "copy",
                "Copy password",
                false,
                |s| s.copy(s.generated.expose_secret(str::to_owned)),
            ));
        }
    } else {
        pane = pane
            .child(t.title("Settings"))
            .child(t.meta("Lock after inactivity"));
        let mut options = row().gap(8.);
        for n in [1, 5, 15, 30] {
            options = options.child(t.button(
                &format!("time{n}"),
                &format!("{n} min"),
                n == s.minutes,
                move |s| s.minutes = n,
            ))
        }
        pane = pane
            .child(options)
            .child(t.button("sync", "Sync now", false, |s| s.sync(None)))
            .child(t.button("logout", "Sign out", false, |s| {
                s.lock();
                s.email = TextEdit::new("")
            }))
            .child(logo(s, 80.))
            .child(t.meta("vault 0.1.0   ·   Blood + Rune"));
    }
    pane.child(t.button("return", "Back to vault", false, |s| s.page = 0))
}
