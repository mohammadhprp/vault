use super::{State, icons, theme::Theme, ui::space};
use crate::{
    bitwarden::{Change, Item},
    core,
};
use openwarden::SecretString;
use rune::{El, ScrollSpec, SecretInput, TextStyle, col, row, secret_input};
use serde_json::{Value, json};

pub struct Editor {
    kind: i32,
    raw: Value,
    favorite: bool,
    choosing_folder: bool,
    fields: Vec<(String, SecretInput)>,
}
impl State {
    pub fn edit(&mut self, kind: i32, index: Option<usize>) {
        self.edit_in_folder(kind, index, self.folder.clone());
    }
    pub fn edit_in_folder(&mut self, kind: i32, index: Option<usize>, folder: Option<String>) {
        if self.cached {
            self.message = "Sync before editing.";
            return;
        }
        if self.busy()
            || (self.account.is_none() && !(cfg!(debug_assertions) && !self.items.is_empty()))
        {
            return;
        }
        let Some((_, names)) = core::schema(kind) else {
            return;
        };
        let item = index.and_then(|i| self.items.get(i));
        let mut keys = vec!["name".to_string()];
        keys.extend(names);
        if kind == 1 {
            keys.push("uri".into())
        }
        keys.push("notes".into());
        self.message = "";
        self.editor = Some(Editor {
            kind,
            raw: item.map_or_else(
                || json!({"folderId":folder.as_deref().filter(|id|!id.is_empty())}),
                |it| it.raw.clone(),
            ),
            choosing_folder: false,
            favorite: item.is_some_and(|it| it.favorite),
            fields: keys
                .into_iter()
                .map(|name| {
                    let mut value =
                        SecretInput::new(item.map_or("", |it| it.get(&name)).to_owned());
                    if matches!(name.as_str(), "privateKey" | "notes") {
                        value = value.multiline()
                    }
                    if !core::sensitive(&name) || name == "notes" {
                        value.set_visibility(rune::SecretVisibility::Revealed);
                    }
                    (name, value)
                })
                .collect(),
        });
    }
    pub fn save(&mut self) {
        let Some(e) = &self.editor else { return };
        if e.fields[0].1.expose_secret(|value| value.trim().is_empty()) {
            self.message = "Enter a name.";
            return;
        }
        let fields = e
            .fields
            .iter()
            .map(|(k, v)| (k.clone(), v.expose_secret(|s| SecretString::from(s))))
            .collect();
        let item = Item {
            kind: e.kind,
            raw: e.raw.clone(),
            favorite: e.favorite,
            deleted: false,
            fields,
        };
        self.sync(Some(Change::Save(item)));
    }
}
pub fn title(key: &str) -> String {
    match key {
        "name" => "Item name".into(),
        "uri" => "Website".into(),
        "totp" => "Verification code".into(),
        "keyFingerprint" => "Fingerprint".into(),
        "ssn" => "Social Security number".into(),
        "code" => "Security code".into(),
        "expMonth" => "Expiry month".into(),
        "expYear" => "Expiry year".into(),
        _ => {
            let mut result = String::new();
            for (i, c) in key.chars().enumerate() {
                if i == 0 {
                    result.extend(c.to_uppercase())
                } else {
                    if c.is_ascii_uppercase() {
                        result.push(' ')
                    }
                    result.push(c.to_ascii_lowercase())
                }
            }
            result
        }
    }
}

fn folder(e: &Editor, t: &Theme, s: &State) -> El {
    let id = e.raw["folderId"].as_str().unwrap_or_default();
    let mut group = col().gap(2.).radius(8.).fill(t.side);
    group = group.child(
        row()
            .key("choose-folder")
            .role("button")
            .label("Choose folder")
            .focusable(true)
            .items_center()
            .min_h(34.)
            .px(10.)
            .gap(8.)
            .radius(8.)
            .hover_fill(t.hover)
            .child(rune::icon(&icons::FOLDER, 16.).color(t.accent))
            .child(t.meta("Folder"))
            .child(space())
            .child(t.label(s.folder_name(id)).min_w(0.))
            .child(rune::icon(&icons::DOWN, 14.).color(t.muted))
            .on_press(|s: &mut State| {
                s.touch();
                if let Some(e) = &mut s.editor {
                    e.choosing_folder = !e.choosing_folder
                }
            }),
    );
    if e.choosing_folder {
        for f in &s.folders {
            let target = f.id.clone();
            group = group.child(t.option(
                &format!("assign-{target}"),
                f.name(),
                &icons::FOLDER,
                target == id,
                move |s| {
                    if let Some(e) = &mut s.editor {
                        e.raw["folderId"] = if target.is_empty() {
                            Value::Null
                        } else {
                            json!(target)
                        };
                        e.choosing_folder = false
                    }
                },
            ))
        }
    }
    group
}

fn field(t: &Theme, i: usize, key: &str, value: &SecretInput) -> El {
    let multiline = matches!(key, "notes" | "privateKey");
    let label = if key == "totp" {
        "Authenticator key".into()
    } else {
        title(key)
    };
    let hint = match key {
        "name" => "Required",
        "uri" => "https://example.com",
        "totp" => "Setup key or otpauth:// link",
        "notes" => "Add a note…",
        "username" => "Email or username",
        _ => "",
    };
    let input = secret_input(value, TextStyle::new(13., 400.))
        .on_key_preview(move |s: &mut State, event, _| {
            if event.key != rune::Key::Command('c') {
                return false;
            }
            let Some((_, v)) = s.editor.as_ref().and_then(|e| e.fields.get(i)) else {
                return false;
            };
            if !v.is_revealed() || !v.has_selection() {
                return false;
            }
            let (a, b) = v.selection_range();
            if let Some(text) = v.expose_secret(|v| v.get(a..b).map(str::to_owned)) {
                s.copy(text)
            }
            true
        })
        .key(format!("field-{i}"))
        .label(label.clone())
        .placeholder(hint, t.muted)
        .on_secret_edit_opt(move |s: &mut State| {
            Some(&mut s.editor.as_mut()?.fields.get_mut(i)?.1)
        });
    let height = if multiline { 92. } else { 34. };
    let input = if multiline {
        input.py(8.).wrap_anywhere()
    } else {
        input.single_line().align_y(rune::Align::Center)
    };
    let mut line = row()
        .items_center()
        .min_h(height)
        .radius(8.)
        .fill(t.input)
        .border(1., t.border)
        .child(
            (if multiline { input } else { input.h(height) })
                .px(10.)
                .min_h(height)
                .min_w(0.)
                .grow(1.)
                .color(t.ink),
        );
    if key == "password" {
        line = line.child(t.icon_button(
            "generate",
            "Generate a new password",
            &icons::WAND,
            move |s| {
                s.generate();
                if let Some(e) = &mut s.editor {
                    e.fields[i].1 = s
                        .generated
                        .expose_secret(|v| SecretInput::new(v.to_owned()))
                }
                s.generated.clear_and_hide();
            },
        ));
    }
    if core::sensitive(key) && key != "notes" {
        let shown = value.is_revealed();
        line = line.child(t.icon_button(
            &format!("show-{i}"),
            &format!("{} {label}", if shown { "Hide" } else { "Show" }),
            if shown { &icons::HIDE } else { &icons::EYE },
            move |s| {
                if let Some(e) = &mut s.editor {
                    use rune::SecretVisibility::*;
                    e.fields[i]
                        .1
                        .set_visibility(if shown { Hidden } else { Revealed });
                }
            },
        ));
    }
    col()
        .gap(5.)
        .min_h(height + 21.)
        .child(t.meta(&label))
        .child(line)
}

pub fn view(e: &Editor, t: &Theme, s: &State) -> El {
    let kind = match e.kind {
        1 => "login",
        2 => "secure note",
        3 => "card",
        4 => "identity",
        _ => "SSH key",
    };
    let verb = if e.raw["id"].is_null() { "New" } else { "Edit" };
    let header = row()
        .items_center()
        .min_h(50.)
        .gap(10.)
        .px(16.)
        .child(rune::icon(icons::TYPES[e.kind as usize], 19.).color(t.accent))
        .child(t.title(&format!("{verb} {kind}")))
        .child(space())
        .child(
            row()
                .key("favorite")
                .role("button")
                .label("Favorite")
                .focusable(true)
                .gap(5.)
                .items_center()
                .h(30.)
                .px(8.)
                .radius(8.)
                .hover_fill(t.hover)
                .child(rune::icon(&icons::STAR, 17.).color(if e.favorite {
                    t.warning
                } else {
                    t.muted
                }))
                .child(t.meta(if e.favorite { "Favorited" } else { "Favorite" }))
                .on_press(|s: &mut State| {
                    s.touch();
                    if let Some(e) = &mut s.editor {
                        e.favorite = !e.favorite
                    }
                }),
        );
    let mut list = col()
        .key("edit-fields")
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let mut fields = col().padding(16.).gap(12.);
    for (i, (key, value)) in e.fields.iter().enumerate() {
        fields = fields.child(field(t, i, key, value));
        if key == "name" {
            fields = fields.child(folder(e, t, s))
        }
    }
    list = list.child(fields);
    let mut footer = row()
        .items_center()
        .min_h(54.)
        .px(16.)
        .gap(8.)
        .fill(t.side)
        .child(space());
    if s.busy() {
        footer = footer.child(t.meta("Saving…"))
    } else {
        footer = footer
            .child(t.button("cancel", "Cancel", false, |s| {
                s.editor = None;
                s.popup.editing = false;
                s.message = ""
            }))
            .child(t.button("save", "Save", true, State::save).px(20.));
    }
    let form = col()
        .key("item-editor")
        .grow(1.)
        .min_h(0.)
        .min_w(0.)
        .child(header)
        .child(list)
        .child(footer);
    if s.popup.editing {
        form
    } else {
        row()
            .grow(1.)
            .min_w(0.)
            .center()
            .child(form.max_w(580.).h_full())
    }
}
