use super::{State, editor, icons, state::now, theme::Theme};
use crate::{bitwarden::Change, core, otp};
use rune::{Color, Cx, El, ScrollSpec, TextStyle, col, el, row, secret_input, text, text_input};

pub(super) const TYPES: [&str; 9] = [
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
pub(super) fn space() -> El {
    el().grow(1.)
}
pub(super) fn logo(s: &State, size: f32) -> El {
    el().size(size, size).pixels(&s.logo)
}
pub(super) fn status(s: &State, t: &Theme) -> El {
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
    let mut root = col().w_full().h_full().fill(t.bg);
    if let Some(message) = s.updates.banner() {
        let mut banner = row()
            .h(46.)
            .px(16.)
            .items_center()
            .gap(8.)
            .fill(t.selected)
            .child(t.label(&message))
            .child(space());
        if s.updates.ready.is_some() {
            if s.busy() || s.editor.is_some() || s.step != 0 {
                banner = banner.child(t.meta("Finish your current task to install."));
            } else {
                banner = banner.child(t.button("install", "Install and restart", true, |s| {
                    if !s.busy() && s.editor.is_none() && s.step == 0 {
                        s.lock();
                        s.updates.install()
                    }
                }));
            }
        }
        root = root.child(
            banner.child(t.button("dismiss-update", "Dismiss", false, |s| s.updates.dismiss())),
        );
    }
    if s.account.is_none() && s.items.is_empty() {
        return root
            .fill(t.side)
            .child(col().grow(1.).center().child(login(s, &t)));
    }
    let mut body = row().grow(1.).min_h(0.).w_full();
    body = body
        .child(super::sidebar::view(s, &t))
        .child(el().w(1.).h_full().fill(t.border));
    if let Some(e) = &s.editor
        && !s.popup.editing
    {
        body = body.child(editor::view(e, &t, s))
    } else if s.page != 0 {
        body = body.child(tools(s, &t, s.page, false))
    } else {
        body = body
            .child(list(s, &t))
            .child(el().w(1.).h_full().fill(t.border))
            .child(detail(s, &t));
    }
    let mut out = root.child(body);
    if !s.message.is_empty() {
        out = out.child(row().px(16.).py(8.).child(status(s, &t)))
    }

    out
}

pub(super) fn login(s: &State, t: &Theme) -> El {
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
    if let Some(saved) = &s.saved {
        let label = if s.use_pin { "PIN" } else { "Master password" };
        panel = panel
            .child(t.title("Unlock vault"))
            .child(t.meta(saved.email()))
            .child(
                t.field(
                    secret_input(&s.password, style)
                        .key("password")
                        .label(label)
                        .placeholder(label, t.muted)
                        .on_secret_edit(|s: &mut State| &mut s.password),
                ),
            );
    } else if s.step == 0 {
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
                if s.saved.is_some() {
                    "Unlock"
                } else if s.step == 0 {
                    "Sign in"
                } else {
                    "Verify"
                },
                true,
                State::login,
            )
            .w_full(),
        )
    }
    if s.saved.is_some() && !s.busy() {
        let mut actions = row().items_center().gap(8.);
        if s.pin.is_some() {
            actions = actions.child(t.button(
                "switch-unlock",
                if s.use_pin {
                    "Use master password"
                } else {
                    "Use PIN"
                },
                false,
                |s| {
                    s.use_pin = !s.use_pin;
                    s.password.clear_and_hide();
                    s.message = "";
                },
            ));
        }
        panel = panel.child(actions.child(space()).child(t.button(
            "forget",
            "Sign out",
            false,
            State::sign_out,
        )));
    }
    if !s.message.is_empty() {
        panel = panel.child(status(s, t))
    }
    panel
}

fn list(s: &State, t: &Theme) -> El {
    let mut panel = col().h_full().gap(8.).padding(12.);
    panel = panel.w(300.);
    let heading = s
        .folder
        .as_deref()
        .map_or(TYPES[s.filter as usize], |id| s.folder_name(id));
    let action = t.button("new", "+ New", true, |s| s.page = 3);
    panel = panel
        .child(
            row()
                .items_center()
                .h(40.)
                .child(t.title(heading).min_w(0.).grow(1.))
                .child(space())
                .child(action),
        )
        .child(
            t.search(
                text_input(&s.query, TextStyle::new(13., 400.))
                    .key("search")
                    .label("Search vault")
                    .placeholder("Search vault", t.muted)
                    .on_edit(|s: &mut State| &mut s.query),
                true,
            ),
        );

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
            .child(icons::badge(item, 34.))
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
            line = line.child(rune::icon(&icons::STAR, 15.).color(t.warning))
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

    let mut hero = row()
        .items_center()
        .gap(12.)
        .h(60.)
        .child(icons::badge(item, 48.))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(4.)
                .child(
                    text(item.get("name").to_owned())
                        .font(TextStyle::new(21., 600.))
                        .color(t.ink)
                        .truncate(),
                )
                .child(t.meta(match item.kind {
                    1 => "Login",
                    2 => "Secure note",
                    3 => "Card",
                    4 => "Identity",
                    _ => "SSH key",
                })),
        );
    if item.favorite {
        hero = hero.child(rune::icon(&icons::STAR, 18.).color(t.warning))
    }
    if item.deleted {
        return pane
            .child(hero)
            .child(t.button("restore", "Restore", true, move |s| {
                if let Some(item) = s.items.get(i) {
                    s.sync(Some(Change::Restore(item.raw.clone())))
                }
            }));
    }
    pane = pane.child(hero.child(t.button("edit", "Edit", false, move |s| {
        if let Some(item) = s.items.get(i) {
            let kind = item.kind;
            s.reveal = None;
            s.edit(kind, Some(i))
        }
    })));
    if let Some(id) = item.raw["folderId"].as_str() {
        pane = pane.child(
            row()
                .gap(6.)
                .items_center()
                .child(rune::icon(&icons::FOLDER, 15.).color(t.muted))
                .child(t.meta(s.folder_name(id))),
        )
    }
    let mut fields: Vec<_> = item
        .fields
        .keys()
        .filter(|k| k.as_str() != "name" && !item.get(k).is_empty())
        .collect();
    fields.sort_by_key(|k| match k.as_str() {
        "username" => 0,
        "password" => 1,
        "totp" => 2,
        "uri" => 3,
        "notes" => 5,
        _ => 4,
    });
    let mut group = col().radius(12.).fill(t.side).border(1., t.border).px(14.);
    for (n, field) in fields.iter().copied().enumerate() {
        if n > 0 {
            group = group.child(el().h(1.).fill(t.border))
        }
        let key = field.clone();
        let visible = s.reveal.as_ref() == Some(field);
        let secret = core::sensitive(field) && field != "totp";
        let mut line = row().items_center().h(74.).gap(6.);
        let label = super::popup::caption(field);
        let mut chars = label.chars();
        let title = chars
            .next()
            .map(|c| c.to_uppercase().to_string() + chars.as_str())
            .unwrap_or_default();
        let mut content = col().grow(1.).min_w(0.).gap(6.).child(t.meta(&title));
        if field == "totp" {
            if let Some((code, seconds)) = otp::generate(item.get(field), now()) {
                let code = if code.len() == 6 {
                    format!("{} {}", &code[..3], &code[3..])
                } else {
                    code
                };
                content = content.child(
                    row()
                        .items_center()
                        .gap(12.)
                        .child(
                            text(code)
                                .font(TextStyle::new(18., 600.).mono())
                                .color(t.accent),
                        )
                        .child(rune::icon(&icons::CLOCK, 14.).color(t.muted))
                        .child(t.meta(&format!("{seconds}s")).color(if seconds <= 5 {
                            t.warning
                        } else {
                            t.muted
                        })),
                );
            } else {
                content = content.child(t.label("Invalid verification code"))
            }
        } else {
            let value = if secret && !visible {
                "••••••••••••"
            } else {
                item.get(field)
            };
            let font = TextStyle::new(14., 500.);
            content = content.child(
                text(value.to_owned())
                    .font(if secret { font.mono() } else { font })
                    .color(t.ink)
                    .truncate(),
            );
        }
        line = line.child(content);
        if secret {
            let name = field.clone();
            line = line.child(t.icon_button(
                &format!("reveal-{field}"),
                &format!("{} {label}", if visible { "Hide" } else { "Show" }),
                if visible { &icons::HIDE } else { &icons::EYE },
                move |s| {
                    if s.selected == Some(i) {
                        s.reveal = if visible { None } else { Some(name.clone()) }
                    }
                },
            ));
        }
        group = group.child(line.child(t.icon_button(
            &format!("copy-{field}"),
            &format!("Copy {label}"),
            &icons::COPY,
            move |s| s.copy_field(i, &key),
        )));
    }
    if !fields.is_empty() {
        pane = pane.child(group)
    }
    pane.child(
        row().items_center().child(
            t.button(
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
            )
            .fill(t.bg)
            .child(rune::icon(&icons::TRASH, 15.).color(t.danger))
            .gap(8.),
        ),
    )
}

pub(super) fn tools(s: &State, t: &Theme, page: i32, popup: bool) -> El {
    let mut pane = col()
        .grow(1.)
        .min_h(0.)
        .padding(24.)
        .gap(14.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if page == 3 {
        pane = pane.child(t.title("New item"));
        for (i, label) in TYPES.iter().enumerate().take(6).skip(1) {
            pane = pane.child(t.button(label, label, false, move |s| {
                s.page = 0;
                s.edit(i as i32, None)
            }))
        }
    } else if page == 1 {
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
        pane = pane.child(options);
        if s.saved.is_some() {
            pane = pane
                .child(t.label("PIN unlock"))
                .child(t.meta("Master password required after restarting vault."));
            if s.pin.is_some() {
                pane =
                    pane.child(t.button("disable-pin", "Disable PIN", false, State::disable_pin));
            } else {
                let style = TextStyle::new(13., 400.);
                pane = pane
                    .child(
                        t.field(
                            secret_input(&s.new_pin, style)
                                .key("new-pin")
                                .label("New PIN")
                                .placeholder("New PIN · 6–12 digits", t.muted)
                                .on_secret_edit(|s: &mut State| &mut s.new_pin),
                        ),
                    )
                    .child(
                        t.field(
                            secret_input(&s.confirm_pin, style)
                                .key("confirm-pin")
                                .label("Confirm PIN")
                                .placeholder("Confirm PIN", t.muted)
                                .on_secret_edit(|s: &mut State| &mut s.confirm_pin),
                        ),
                    )
                    .child(t.button("enable-pin", "Enable PIN", false, State::enable_pin));
            }
        }
        pane = pane
            .child(t.button("sync", "Sync now", false, |s| s.sync(None)))
            .child(t.button("logout", "Sign out", false, State::sign_out))
            .child(t.button("updates", "Check for updates", false, |s| {
                s.updates.check(true);
                if let Some(main) = &s.main {
                    main.open();
                    main.focus()
                }
            }))
            .child(t.meta(concat!(
                "vault ",
                env!("CARGO_PKG_VERSION"),
                "   ·   Blood + Rune"
            )));
    }
    if popup {
        pane
    } else {
        pane.child(t.button("return", "Back to vault", false, |s| s.page = 0))
    }
}
