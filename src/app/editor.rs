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
    fields: Vec<(String, SecretInput)>,
}
impl State {
    pub fn edit(&mut self, kind: i32, index: Option<usize>) {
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
            raw: item.map_or(json!({}), |it| it.raw.clone()),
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
pub fn view(e: &Editor, t: &Theme) -> El {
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
        if key == "password" {
            list = list.child(
                t.button("generate", "Generate new password", false, move |s| {
                    s.generate();
                    if let Some(editor) = &mut s.editor {
                        editor.fields[i].1 = s
                            .generated
                            .expose_secret(|v| SecretInput::new(v.to_owned()));
                    }
                }),
            );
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
