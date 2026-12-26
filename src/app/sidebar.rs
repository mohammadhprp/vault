use super::{
    State, icons,
    theme::Theme,
    ui::{TYPES, space},
};
use rune::{El, ScrollSpec, TextEdit, TextStyle, col, el, icon, row, text};

fn filter(s: &State, t: &Theme, index: usize) -> El {
    let active = s.page == 0 && s.folder.is_none() && s.filter == index as i32;
    let color = match index {
        6 => t.warning,
        7 => t.accent,
        _ if active => t.accent,
        _ => t.muted,
    };
    let mut line = row()
        .key(format!("filter-{index}"))
        .role("button")
        .label(TYPES[index])
        .focusable(true)
        .h(34.)
        .items_center()
        .gap(10.)
        .px(10.)
        .radius(8.)
        .fill(if active { t.selected } else { t.side })
        .hover_fill(if active { t.selected } else { t.hover })
        .child(icon(icons::TYPES[index], 17.).color(color))
        .child(
            t.label(TYPES[index])
                .grow(1.)
                .color(if active { t.accent } else { t.ink }),
        );
    if matches!(index, 0 | 6 | 7 | 8) {
        let count = s
            .items
            .iter()
            .filter(|item| item.rank("", index as i32) > 0)
            .count();
        if count > 0 {
            line = line.child(t.meta(&count.to_string()))
        }
    }
    line.on_press(move |s: &mut State| {
        s.touch();
        s.page = 0;
        s.filter = index as i32;
        s.folder = None;
        s.query = TextEdit::new("");
        s.select(None);
    })
}

pub fn view(s: &State, t: &Theme) -> El {
    let header = row()
        .h(64.)
        .px(6.)
        .items_center()
        .gap(10.)
        .child(super::ui::logo(s, 42.))
        .child(
            col()
                .gap(2.)
                .child(
                    text("Personal vault")
                        .font(TextStyle::new(14., 600.))
                        .color(t.ink),
                )
                .child(t.meta(if s.eu {
                    "bitwarden.eu"
                } else {
                    "bitwarden.com"
                })),
        );
    let mut nav = col().grow(1.).min_h(0.).gap(2.).scroll(ScrollSpec {
        stick_bottom: false,
    });
    for i in [0, 6, 7] {
        nav = nav.child(filter(s, t, i))
    }
    nav = nav.child(el().h(10.)).child(
        row()
            .key("categories")
            .role("button")
            .label("Toggle categories")
            .focusable(true)
            .h(28.)
            .items_center()
            .px(10.)
            .radius(8.)
            .hover_fill(t.hover)
            .child(t.meta("Categories"))
            .child(space())
            .child(
                icon(
                    if s.categories_hidden {
                        &icons::RIGHT
                    } else {
                        &icons::DOWN
                    },
                    14.,
                )
                .color(t.muted),
            )
            .on_press(|s: &mut State| {
                s.touch();
                s.categories_hidden = !s.categories_hidden
            }),
    );
    if !s.categories_hidden {
        for i in 1..=5 {
            nav = nav.child(filter(s, t, i))
        }
    }
    nav = nav.child(el().h(8.)).child(
        row()
            .key("folders")
            .role("button")
            .label("Toggle folders")
            .focusable(true)
            .h(28.)
            .items_center()
            .px(10.)
            .radius(8.)
            .hover_fill(t.hover)
            .child(t.meta("My folders"))
            .child(space())
            .child(
                icon(
                    if s.folders_hidden {
                        &icons::RIGHT
                    } else {
                        &icons::DOWN
                    },
                    14.,
                )
                .color(t.muted),
            )
            .on_press(|s: &mut State| {
                s.touch();
                s.folders_hidden = !s.folders_hidden
            }),
    );
    if !s.folders_hidden && s.native_mode() {
        let mut tools =
            row()
                .gap(4.)
                .px(6.)
                .child(t.button("folder-new", "+ Folder", false, |s| {
                    s.start_folder_editor(false)
                }));
        if s.folder.as_ref().is_some_and(|id| !id.is_empty()) {
            tools = tools.child(t.button("folder-rename", "Rename", false, |s| {
                s.start_folder_editor(true)
            }));
        }
        nav = nav.child(tools);
    }
    if !s.folders_hidden {
        for folder in &s.folders {
            let id = folder.id.clone();
            let active = s.page == 0 && s.folder.as_ref() == Some(&id);
            nav = nav.child(
                row()
                    .key(format!("folder-{id}"))
                    .role("button")
                    .label(folder.name().to_owned())
                    .focusable(true)
                    .h(32.)
                    .items_center()
                    .gap(10.)
                    .px(10.)
                    .radius(8.)
                    .fill(if active { t.selected } else { t.side })
                    .hover_fill(t.hover)
                    .child(icon(&icons::FOLDER, 17.).color(if id.is_empty() {
                        t.muted
                    } else {
                        t.accent
                    }))
                    .child(t.label(folder.name()).grow(1.).min_w(0.))
                    .on_press(move |s: &mut State| {
                        s.touch();
                        s.folder = Some(id.clone());
                        s.filter = 0;
                        s.page = 0;
                        s.query = TextEdit::new("");
                        s.select(None)
                    }),
            );
        }
    }
    nav = nav
        .child(el().h(10.))
        .child(el().h(1.).fill(t.border))
        .child(el().h(6.))
        .child(
            row()
                .key("tools")
                .label("Password generator")
                .role("button")
                .focusable(true)
                .h(34.)
                .gap(10.)
                .px(10.)
                .items_center()
                .radius(8.)
                .hover_fill(t.hover)
                .fill(if s.page == 1 { t.selected } else { t.side })
                .child(icon(&icons::WAND, 17.).color(t.accent))
                .child(t.label("Password generator"))
                .on_press(|s: &mut State| {
                    s.touch();
                    s.page = 1;
                    s.generate();
                    s.select(None)
                }),
        )
        .child(filter(s, t, 8));
    col()
        .w(220.)
        .h_full()
        .px(12.)
        .fill(t.side)
        .child(el().h(28.))
        .child(header)
        .child(nav)
        .child(el().h(1.).fill(t.border))
        .child(
            row()
                .h(54.)
                .items_center()
                .gap(4.)
                .child(
                    t.icon_button("settings", "Settings", &icons::SETTINGS, |s| {
                        s.page = 2;
                        s.select(None)
                    }),
                )
                .child(space())
                .child(
                    row()
                        .key("lock")
                        .role("button")
                        .label("Lock vault")
                        .focusable(true)
                        .items_center()
                        .h(30.)
                        .px(8.)
                        .gap(6.)
                        .radius(8.)
                        .hover_fill(t.hover)
                        .child(icon(&icons::LOCK, 15.).color(t.muted))
                        .child(t.label("Lock"))
                        .child(t.meta("⌘L"))
                        .on_press(State::lock),
                ),
        )
}
