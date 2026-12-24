use super::{State, theme::Theme};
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
        if self.busy() || self.account.is_none() {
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
    fn save(&mut self) {
        let Some(e) = &self.editor else { return };
        if e.fields[0].1.is_empty() {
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
pub fn view(e: &Editor, t: &Theme, s: &State) -> El {
    let mut list = col()
        .key("edit-fields")
        .grow(1.)
        .min_h(0.)
        .gap(8.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    for (i, (key, value)) in e.fields.iter().enumerate() {
        let mut input = secret_input(value, TextStyle::new(13., 400.))
            .key(format!("field-{i}"))
            .label(key.clone())
            .on_secret_edit_opt(move |s: &mut State| {
                Some(&mut s.editor.as_mut()?.fields.get_mut(i)?.1)
            });
        if !core::sensitive(key) {
            input = input.placeholder("Enter value", t.muted)
        }
        let height = if matches!(key.as_str(), "privateKey" | "notes") {
            96.
        } else {
            32.
        };
        let control = if height > 32. {
            t.input_box(input).h(height).py(8.)
        } else {
            t.field(input)
        };
        list = list.child(t.meta(key)).child(control);
        if key == "name" {
            let id = e.raw["folderId"].as_str().unwrap_or_default();
            list = list.child(t.meta("Folder")).child(t.button(
                "choose-folder",
                &format!("{}  ▾", s.folder_name(id)),
                false,
                |s| {
                    if let Some(e) = &mut s.editor {
                        e.choosing_folder = !e.choosing_folder
                    }
                },
            ));
            if e.choosing_folder {
                for f in &s.folders {
                    let target = f.id.clone();
                    list = list.child(t.option(
                        &format!("assign-{target}"),
                        f.name(),
                        &super::icons::FOLDER,
                        target == id,
                        move |s| {
                            if let Some(e) = &mut s.editor {
                                e.raw["folderId"] = if target.is_empty() {
                                    Value::Null
                                } else {
                                    json!(target)
                                };
                                e.choosing_folder = false;
                            }
                        },
                    ));
                }
            }
        }
        if key == "password" {
            list = list.child(t.option(
                "generate",
                "Generate new password",
                &super::icons::WAND,
                false,
                move |s| {
                    s.generate();
                    if let Some(editor) = &mut s.editor {
                        editor.fields[i].1 = s
                            .generated
                            .expose_secret(|v| SecretInput::new(v.to_owned()));
                    }
                },
            ));
        }
    }
    col()
        .grow(1.)
        .h_full()
        .padding(20.)
        .gap(12.)
        .child(t.title(if e.raw["id"].is_null() {
            "New item"
        } else {
            "Edit item"
        }))
        .child(list)
        .child(
            row()
                .gap(8.)
                .child(t.button(
                    "favorite",
                    if e.favorite {
                        "★ Favorite"
                    } else {
                        "☆ Favorite"
                    },
                    false,
                    |s| {
                        if let Some(e) = &mut s.editor {
                            e.favorite = !e.favorite
                        }
                    },
                ))
                .child(t.button("cancel", "Cancel", false, |s| s.editor = None))
                .child(t.button("save", "Save", true, State::save)),
        )
}
