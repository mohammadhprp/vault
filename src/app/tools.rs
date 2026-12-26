use super::{State, icons::*, theme::Theme, ui::space};
use rune::{El, ScrollSpec, TextStyle, col, icon, row, secret_input, text};

pub fn new_item(t: &Theme, popup: bool) -> El {
    let mut menu = col()
        .key("new-menu")
        .role("menu")
        .radius(14.)
        .padding(10.)
        .gap(3.)
        .fill(t.panel)
        .border(1., t.border)
        .child(
            row()
                .items_center()
                .px(8.)
                .child(t.title("New item"))
                .child(space())
                .child(t.icon_button("cancel-new", "Close", &CLOSE, move |s| {
                    if popup {
                        s.popup.add = false
                    } else {
                        s.page = 0
                    }
                })),
        );
    for (i, (name, hint)) in [
        ("Login", "Username, password and code"),
        ("Secure note", "Private text or recovery codes"),
        ("Card", "Payment card details"),
        ("Identity", "Contact and address details"),
        ("SSH key", "Public and private keys"),
    ]
    .iter()
    .enumerate()
    {
        let kind = i + 1;
        menu = menu.child(
            row()
                .key(format!("new-{kind}"))
                .role("menuitem")
                .label(*name)
                .focusable(true)
                .h(54.)
                .radius(8.)
                .items_center()
                .px(8.)
                .gap(10.)
                .hover_fill(t.hover)
                .child(
                    row()
                        .size(32., 32.)
                        .radius(8.)
                        .center()
                        .fill(t.selected)
                        .child(icon(TYPES[kind], 18.).color(t.accent)),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(3.)
                        .child(t.label(name))
                        .child(t.meta(hint)),
                )
                .child(icon(&RIGHT, 14.).color(t.muted))
                .on_press(move |s: &mut State| {
                    s.touch();
                    if popup {
                        super::popup::edit(s, kind as i32, None)
                    } else {
                        s.page = 0;
                        s.edit(kind as i32, None)
                    }
                }),
        );
    }
    menu
}

pub fn code(s: &State, t: &Theme, i: usize, active: bool) -> El {
    let item = &s.items[i];
    let mut line = row()
        .items_center()
        .px(8.)
        .gap(8.)
        .h(60.)
        .radius(9.)
        .fill(if active { t.selected } else { t.side })
        .hover_fill(t.hover)
        .child(badge(s, item, 32.))
        .child(
            col()
                .key(format!("match-{i}"))
                .grow(1.)
                .min_w(0.)
                .gap(4.)
                .child(t.label(item.get("name")))
                .child(t.meta(item.get("username")))
                .on_press(move |s: &mut State| {
                    s.touch();
                    s.popup.detail = Some(i)
                }),
        );
    if let Some((code, seconds)) = crate::otp::generate(item.get("totp"), super::state::now()) {
        let formatted = if code.len() == 6 {
            format!("{} {}", &code[..3], &code[3..])
        } else {
            code
        };
        line = line.child(
            row()
                .key(format!("quick-code-{i}"))
                .role("button")
                .label("Copy verification code")
                .focusable(true)
                .h(46.)
                .gap(10.)
                .px(6.)
                .items_center()
                .radius(8.)
                .hover_fill(t.selected)
                .child(
                    text(formatted)
                        .font(TextStyle::new(16., 600.).mono())
                        .color(match seconds {
                            0..=5 => t.danger,
                            6..=10 => t.warning,
                            _ => t.accent,
                        }),
                )
                .child(icon(&COPY, 16.).color(t.muted))
                .on_press(move |s: &mut State| {
                    s.touch();
                    s.copy_field(i, "totp")
                }),
        );
    } else {
        line = line.child(t.meta("Invalid code"))
    }
    line
}

fn group(t: &Theme) -> El {
    col()
        .padding(8.)
        .gap(3.)
        .fill(t.side)
        .radius(12.)
        .border(1., t.border)
}

fn generator(s: &State, t: &Theme) -> El {
    let mut output = col().gap(4.).min_w(0.).grow(1.);
    if s.generated.is_empty() {
        output = output.child(t.meta("Generate a password"))
    } else if s.show_generated {
        output = s.generated.expose_secret(|value| {
            for chunk in value.as_bytes().chunks(24) {
                output = output.child(
                    text(String::from_utf8_lossy(chunk).into_owned())
                        .font(TextStyle::new(15., 500.).mono())
                        .color(t.ink),
                );
            }
            output
        });
    } else {
        output = output.child(t.label("••••••••••••••••"))
    }
    let mut choices = group(t).child(
        row()
            .items_center()
            .px(10.)
            .h(36.)
            .gap(6.)
            .child(t.label("Length"))
            .child(space())
            .child(t.button("minus", "−", false, |s| {
                s.length = s.length.saturating_sub(1).max(14);
                s.generate()
            }))
            .child(t.label(&format!("{} characters", s.length)))
            .child(t.button("plus", "+", false, |s| {
                s.length = (s.length + 1).min(100);
                s.generate()
            })),
    );
    for (key, label, on) in [
        ("upper", "Uppercase   A–Z", s.uppercase),
        ("digits", "Numbers   2–9", s.digits),
        ("symbols", "Symbols   ! @ #", s.symbols),
    ] {
        choices = choices.child(
            row()
                .key(key)
                .role("button")
                .label(label)
                .focusable(true)
                .items_center()
                .h(32.)
                .radius(7.)
                .px(10.)
                .hover_fill(t.hover)
                .child(t.label(label))
                .child(space())
                .child(
                    row()
                        .size(30., 18.)
                        .radius(10.)
                        .padding(3.)
                        .fill(if on { t.blue } else { t.border })
                        .child(
                            rune::el()
                                .size(12., 12.)
                                .radius(6.)
                                .absolute(if on { 15. } else { 3. }, 3.)
                                .fill(rune::Color::WHITE),
                        ),
                )
                .on_press(move |s: &mut State| {
                    s.touch();
                    match key {
                        "upper" => s.uppercase = !s.uppercase,
                        "digits" => s.digits = !s.digits,
                        _ => s.symbols = !s.symbols,
                    };
                    s.generate()
                }),
        );
    }
    let mut actions = row()
        .items_center()
        .gap(8.)
        .child(t.icon_button("generate", "Regenerate", &GENERATOR, State::generate))
        .child(t.button("regenerate", "Regenerate", false, State::generate))
        .child(space());
    if !s.generated.is_empty() {
        actions = actions.child(t.button("copy", "Copy password", true, |s| {
            s.copy(s.generated.expose_secret(str::to_owned))
        }))
    }
    col()
        .gap(12.)
        .child(t.title("Password generator"))
        .child(
            group(t)
                .child(
                    row()
                        .items_center()
                        .gap(4.)
                        .px(6.)
                        .py(8.)
                        .child(output)
                        .child(t.icon_button(
                            "show-generated",
                            if s.show_generated {
                                "Hide password"
                            } else {
                                "Show password"
                            },
                            if s.show_generated { &HIDE } else { &EYE },
                            |s| s.show_generated = !s.show_generated,
                        )),
                )
                .child(actions),
        )
        .child(choices)
        .child(t.meta("Lowercase included · ambiguous characters excluded"))
}

fn settings(s: &State, t: &Theme) -> El {
    let mut times = row()
        .items_center()
        .gap(3.)
        .fill(t.input)
        .radius(8.)
        .padding(3.);
    for n in [1, 5, 15, 30] {
        let active = s.minutes == n;
        times = times.child(
            t.button(&format!("time{n}"), &format!("{n} min"), false, move |s| {
                s.minutes = n
            })
            .grow(1.)
            .px(4.)
            .fill(if active { t.panel } else { t.input }),
        );
    }
    let mut security = group(t)
        .child(
            row()
                .items_center()
                .gap(8.)
                .px(8.)
                .h(26.)
                .child(icon(&CLOCK, 16.).color(t.muted))
                .child(t.label("Lock after inactivity")),
        )
        .child(times);
    if s.saved.is_some() || cfg!(debug_assertions) {
        if s.pin_setup {
            let style = TextStyle::new(13., 400.);
            security = security
                .child(t.meta("PIN lasts until you quit vault."))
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
                .child(
                    row()
                        .child(space())
                        .child(t.button("cancel-pin", "Cancel", false, |s| {
                            s.pin_setup = false;
                            s.disable_pin()
                        }))
                        .child(t.button("enable-pin", "Enable PIN", true, State::enable_pin)),
                );
        } else {
            security = security.child(t.option(
                "pin",
                if s.pin.is_some() {
                    "Disable PIN unlock"
                } else {
                    "Set up PIN unlock"
                },
                &LOCK,
                false,
                |s| {
                    if s.pin.is_some() {
                        s.disable_pin()
                    } else {
                        s.pin_setup = true
                    }
                },
            ));
        }
    }
    let mut sync = group(t)
        .child(t.option("sync", "Sync now", &GENERATOR, false, |s| s.sync(None)))
        .child(row().px(10.).child(t.meta(&s.sync_status())))
        .child(
            row()
                .px(10.)
                .child(t.meta("Automatic sync every 3 minutes")),
        );
    if let Some(mode) = s.native_encryption() {
        sync = sync.child(
            row()
                .px(10.)
                .child(t.meta(&format!("Bitwarden encryption: {mode}"))),
        );
    }
    let account = group(t)
        .child(
            t.option("updates", "Check for updates", &ARROW, false, |s| {
                s.updates.check(true);
                if let Some(h) = &s.main {
                    h.open();
                    h.focus()
                }
            }),
        )
        .child(t.option("logout", "Sign out", &EXIT, false, State::sign_out));
    col()
        .gap(10.)
        .child(
            row()
                .items_center()
                .child(t.title("Settings"))
                .child(space())
                .child(t.meta(concat!("v", env!("CARGO_PKG_VERSION")))),
        )
        .child(security)
        .child(
            group(t)
                .child(
                    t.option("favicons", "Website icons", &GRID, s.icons.enabled, |s| {
                        s.icons.toggle(&s.items, s.eu)
                    }),
                )
                .child(
                    row()
                        .px(10.)
                        .child(t.meta("Shares website domains with Bitwarden’s icon service.")),
                ),
        )
        .child(sync)
        .child(account)
}

pub fn view(s: &State, t: &Theme, page: i32, popup: bool) -> El {
    let mut content = if page == 1 {
        generator(s, t)
    } else {
        settings(s, t)
    };
    if !popup {
        content = content.child(
            row().child(t.button("return", "‹  Back to vault", false, |s| {
                s.page = 0;
                s.generated.clear_and_hide()
            })),
        )
    }
    let pane = col()
        .grow(1.)
        .min_h(0.)
        .padding(if popup { 14. } else { 24. })
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if popup {
        pane.child(content)
    } else {
        pane.child(row().center().child(content.w(400.)))
    }
}
