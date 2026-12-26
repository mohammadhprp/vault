use super::{State, theme::Theme, ui::space};
use crate::bitwarden::Change;
use openwarden::SecretString;
use rune::{El, TextEdit, TextStyle, col, row, text_input};

pub struct FolderEditor {
    id: Option<String>,
    revision: Option<String>,
    name: TextEdit,
}
impl State {
    pub fn start_folder_editor(&mut self, rename: bool) {
        if self.busy() || !self.native_mode() {
            return;
        }
        let folder = if rename {
            self.folder.as_ref().and_then(|id| {
                self.folders
                    .iter()
                    .find(|f| f.id == *id && !f.id.is_empty())
            })
        } else {
            None
        };
        if rename && folder.is_none() {
            return;
        }
        self.editor = None;
        self.folder_editor = Some(FolderEditor {
            id: folder.map(|f| f.id.clone()),
            revision: folder.and_then(|f| f.revision.clone()),
            name: TextEdit::new(folder.map_or("", |f| f.name())),
        });
        self.message = "";
    }
    pub fn save_folder(&mut self) {
        if self.busy() {
            return;
        }
        let Some(editor) = self.folder_editor.as_ref() else {
            return;
        };
        let name = editor.name.text.trim();
        if name.is_empty() {
            self.message = "Enter a folder name.";
            return;
        }
        self.sync(Some(Change::FolderSave {
            id: editor.id.clone(),
            revision: editor.revision.clone(),
            name: SecretString::from(name),
        }));
    }
}
pub fn view(editor: &FolderEditor, t: &Theme, s: &State) -> El {
    col().grow(1.).center().child(
        col()
            .w(390.)
            .padding(22.)
            .gap(14.)
            .radius(12.)
            .fill(t.panel)
            .border(1., t.border)
            .child(t.title(if editor.id.is_some() {
                "Rename folder"
            } else {
                "New folder"
            }))
            .child(
                t.field(
                    text_input(&editor.name, TextStyle::new(13., 400.))
                        .key("folder-name")
                        .label("Name")
                        .placeholder("Folder name", t.muted)
                        .on_edit(|s: &mut State| &mut s.folder_editor.as_mut().unwrap().name),
                ),
            )
            .child(
                row()
                    .gap(8.)
                    .child(space())
                    .child(t.button("folder-cancel", "Cancel", false, |s| s.folder_editor = None))
                    .child(t.button(
                        "folder-save",
                        if s.busy() { "Saving…" } else { "Save" },
                        true,
                        State::save_folder,
                    )),
            ),
    )
}
