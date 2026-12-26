use super::*;
use std::collections::BTreeMap;

pub struct Folder {
    pub id: String,
    pub revision: Option<String>,
    name: SecretString,
}
impl Folder {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.into(),
            revision: None,
            name: SecretString::from(name),
        }
    }
    pub fn with_revision(mut self, revision: Option<String>) -> Self {
        self.revision = revision;
        self
    }
    pub fn name(&self) -> &str {
        self.name.expose_secret()
    }
    fn decode(rows: &Value, key: &SymmetricKey) -> Result<Vec<Self>> {
        let mut folders = Vec::new();
        if !rows.is_null() {
            for row in rows.as_array().ok_or(FORMAT)? {
                let id = row["id"].as_str().filter(|v| !v.is_empty()).ok_or(FORMAT)?;
                let name = row["name"]
                    .as_str()
                    .ok_or(FORMAT)?
                    .parse::<EncString>()
                    .and_then(|v| v.decrypt_string(key))
                    .map_err(|_| CRYPTO)?;
                folders.push(Self {
                    id: id.into(),
                    revision: row["revisionDate"].as_str().map(str::to_owned),
                    name,
                });
            }
        }
        folders.sort_by_cached_key(|f| f.name().to_lowercase());
        folders.push(Self::new("", "No folder"));
        Ok(folders)
    }
}

#[test]
fn encrypted_folders_keep_nested_paths_and_ids() {
    let key = SymmetricKey::generate().unwrap();
    let encrypted = EncString::encrypt(&key, b"Work/Servers")
        .unwrap()
        .to_string();
    let folders = Folder::decode(&json!([{"id":"test","name":encrypted}]), &key).unwrap();
    assert_eq!(folders[0].name(), "Work/Servers");
    assert_eq!(folders[0].id, "test");
    assert!(folders[1].id.is_empty());
}

pub struct Item {
    pub kind: i32,
    pub favorite: bool,
    pub deleted: bool,
    pub fields: BTreeMap<String, SecretString>,
    pub raw: Value,
}
impl Item {
    pub fn matches_edit(&self, actual: &Item) -> bool {
        self.raw["id"] == actual.raw["id"]
            && self.kind == actual.kind
            && self.favorite == actual.favorite
            && self.raw["folderId"] == actual.raw["folderId"]
            && self.fields.keys().all(|k| self.get(k) == actual.get(k))
    }
    pub fn get(&self, field: &str) -> &str {
        self.fields
            .get(field)
            .map(|s| s.expose_secret())
            .unwrap_or_default()
    }
    pub fn rank(&self, query: &str, filter: i32) -> i32 {
        if self.deleted != (filter == 8) {
            return 0;
        }
        let extra = format!(
            "{} {} {} {}",
            self.get("username"),
            self.get("uri"),
            self.get("email"),
            self.get("keyFingerprint")
        );
        core::rank(
            &self.get("name").to_lowercase(),
            &extra.to_lowercase(),
            query,
            self.kind,
            filter,
            self.favorite,
            !self.get("totp").is_empty(),
        )
    }
    fn decode(raw: Value, key: &SymmetricKey) -> Result<Option<Self>> {
        let Some(kind) = number(&raw, "type").and_then(|n| i32::try_from(n).ok()) else {
            return Ok(None);
        };
        let deleted = !raw["deletedDate"].is_null();
        let prompt = number(&raw, "reprompt").unwrap_or(1);
        if !core::access(
            kind,
            prompt as i32,
            !raw["organizationId"].is_null(),
            deleted,
        ) {
            return Ok(None);
        }
        let (group, names) = core::schema(kind).ok_or(FORMAT)?;
        let own = item_key(&raw, key)?;
        let mut fields = BTreeMap::new();
        let mut add = |name: &str, value: &Value| -> Result<()> {
            if !value.is_null() {
                let enc = value
                    .as_str()
                    .ok_or(FORMAT)?
                    .parse::<EncString>()
                    .map_err(|_| CRYPTO)?;
                fields.insert(
                    name.into(),
                    enc.decrypt_string(own.as_ref().unwrap_or(key))
                        .map_err(|_| CRYPTO)?,
                );
            }
            Ok(())
        };
        for name in ["name", "notes"] {
            add(name, &raw[name])?
        }
        for name in names {
            add(&name, &raw[&group][&name])?
        }
        if kind == 1 {
            add("uri", &raw["login"]["uris"][0]["uri"])?
        }
        Ok(Some(Self {
            kind,
            favorite: raw["favorite"].as_bool().unwrap_or(false),
            deleted,
            fields,
            raw,
        }))
    }
}
fn item_key(raw: &Value, key: &SymmetricKey) -> Result<Option<SymmetricKey>> {
    if raw["key"].is_null() {
        return Ok(None);
    }
    raw["key"]
        .as_str()
        .ok_or(FORMAT)?
        .parse::<EncString>()
        .and_then(|v| v.decrypt_key(key))
        .map(Some)
        .map_err(|_| CRYPTO)
}

pub enum Change {
    Save(Item),
    Trash(Value),
    Restore(Value),
    FolderSave {
        id: Option<String>,
        revision: Option<String>,
        name: SecretString,
    },
}

fn save_payload(item: &Item, key: &SymmetricKey) -> Result<Value> {
    let mut payload = item.raw.clone();
    // Sync includes a legacy serialized copy. Bitwarden prioritizes it
    // over the structured fields, silently discarding edits.
    let obj = payload.as_object_mut().ok_or(FORMAT)?;
    obj.remove("data");
    obj.remove("partialData");
    if payload["attachments"].is_array() {
        payload.as_object_mut().unwrap().remove("attachments");
    }
    let creating = payload["id"].is_null();
    let (group, names) = core::schema(item.kind).ok_or(FORMAT)?;
    let own = if creating {
        let new_key = SymmetricKey::generate().map_err(|_| CRYPTO)?;
        payload["key"] = json!(
            EncString::encrypt(key, new_key.to_bytes().as_ref())
                .map_err(|_| CRYPTO)?
                .to_string()
        );
        Some(new_key)
    } else {
        item_key(&payload, key)?
    };
    let encrypt = |s: &str| -> Result<Value> {
        if s.is_empty() {
            return Ok(Value::Null);
        }
        Ok(json!(
            EncString::encrypt(own.as_ref().unwrap_or(key), s.as_bytes())
                .map_err(|_| CRYPTO)?
                .to_string()
        ))
    };
    payload["type"] = json!(item.kind);
    payload["favorite"] = json!(item.favorite);
    payload["reprompt"] = json!(0);
    payload["lastKnownRevisionDate"] = payload["revisionDate"].clone();
    if item.kind == 2 {
        payload["secureNote"]["type"] = json!(0)
    }
    if payload[&group].is_null() {
        payload[&group] = json!({})
    }
    for (field, value) in &item.fields {
        let encrypted = encrypt(value.expose_secret())?;
        match field.as_str() {
            "name" | "notes" => payload[field] = encrypted,
            "uri" if item.kind == 1 => {
                if payload["login"]["uris"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty())
                {
                    payload["login"]["uris"][0]["uri"] = encrypted;
                    payload["login"]["uris"][0]["uriChecksum"] = Value::Null;
                } else if !encrypted.is_null() {
                    payload["login"]["uris"] = json!([{"uri":encrypted}])
                }
            }
            _ if names.contains(field) => payload[&group][field] = encrypted,
            _ => return Err(FORMAT),
        }
    }
    Ok(payload)
}
impl Account {
    pub fn change(&self, change: &Change) -> Result<Option<String>> {
        if self.native.is_some() {
            return self.change_native(change);
        }
        use reqwest::Method;
        let key = self.key.as_ref().ok_or(native::READ_ONLY)?;
        let raw = match change {
            Change::Save(item) => &item.raw,
            Change::Trash(raw) | Change::Restore(raw) => raw,
            Change::FolderSave { .. } => {
                return Err("Folder management uses the native SDK sign-in.");
            }
        };
        let mut path = "/ciphers".to_string();
        let creating = raw["id"].is_null();
        if !creating {
            let id =
                uuid::Uuid::parse_str(raw["id"].as_str().ok_or(FORMAT)?).map_err(|_| FORMAT)?;
            path.push_str(&format!("/{id}"));
            let current: Value = self
                .request(Method::GET, &path)
                .send()
                .and_then(|r| r.error_for_status())
                .map_err(|_| "Refresh the item before changing it.")?
                .json()
                .map_err(|_| FORMAT)?;
            if !core::revision(
                raw["revisionDate"].as_str().unwrap_or_default(),
                current["revisionDate"].as_str().unwrap_or_default(),
            ) || current["id"] != raw["id"]
                || current["organizationId"] != Value::Null
                || current["reprompt"] != 0
            {
                return Err("The item has changed. Sync before editing again.");
            }
        }
        let req = match change {
            Change::Save(item) => {
                let payload = save_payload(item, key)?;
                self.request(if creating { Method::POST } else { Method::PUT }, &path)
                    .json(&payload)
            }
            Change::Trash(_) => self.request(Method::PUT, &format!("{path}/delete")),
            Change::Restore(_) => self.request(Method::PUT, &format!("{path}/restore")),
            Change::FolderSave { .. } => {
                return Err("Folder management uses the native SDK sign-in.");
            }
        };
        req.send()
            .and_then(|r| r.error_for_status())
            .map_err(|_| "Change unconfirmed. Sync before retrying.")?;
        Ok(None)
    }
    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.api))
            .bearer_auth(self.token.expose_secret())
    }
    pub fn sync(self: std::sync::Arc<Self>) -> Result<Response> {
        if self.native.is_some() {
            return self.sync_native();
        }
        let response = self
            .request(reqwest::Method::GET, "/sync?excludeDomains=true")
            .send()
            .map_err(|_| NETWORK)?;
        if !response.status().is_success() {
            return Err("Sync failed. Sign in again.");
        }
        let mut body: Value = response.json().map_err(|_| FORMAT)?;
        let snapshot = std::sync::Arc::new(
            json!({"ciphers":body["ciphers"].take(),"folders":body["folders"].take()}),
        );
        self.decode(snapshot, false)
    }
    pub(super) fn decode(
        self: std::sync::Arc<Self>,
        snapshot: std::sync::Arc<Value>,
        cached: bool,
    ) -> Result<Response> {
        let key = self.key.as_ref().ok_or(native::READ_ONLY)?;
        let mut items = Vec::new();
        for row in snapshot["ciphers"].as_array().ok_or(FORMAT)? {
            if let Some(item) = Item::decode(row.clone(), key)? {
                items.push(item)
            }
        }
        let folders = Folder::decode(&snapshot["folders"], key)?;
        Ok(Response::Loaded(self, items, folders, snapshot, cached))
    }
}

#[test]
fn edits_override_old_sync_data() {
    let key = SymmetricKey::generate().unwrap();
    let enc = EncString::encrypt(&key, b"original").unwrap().to_string();
    for kind in [1, 5] {
        let raw = json!({"id":"fixture","type":kind,"name":enc,"data":"stale","reprompt":0,"unknown":42,"login":{"username":enc,"uris":[{"uri":enc},{"uri":enc}]},"sshKey":{"privateKey":enc}});
        let mut item = Item::decode(raw.clone(), &key).unwrap().unwrap();
        item.fields
            .insert("name".into(), SecretString::from("updated"));
        if kind == 1 {
            item.fields
                .insert("username".into(), SecretString::from("renamed"));
        }
        assert!(!item.matches_edit(&Item::decode(raw, &key).unwrap().unwrap()));
        let body = save_payload(&item, &key).unwrap();
        assert!(body.get("data").is_none());
        assert_eq!(body["unknown"], 42);
        assert_eq!(body["login"]["uris"][1]["uri"], enc);
        assert!(item.matches_edit(&Item::decode(body, &key).unwrap().unwrap()));
    }
}

#[test]
fn personal_ssh_roundtrip() {
    let key = SymmetricKey::generate().unwrap();
    let encrypted = EncString::encrypt(&key, b"synthetic").unwrap().to_string();
    let mut raw = json!({"name":encrypted,"type":5,"reprompt":0,"sshKey":{"privateKey":encrypted}});
    let item = Item::decode(raw.clone(), &key).unwrap().unwrap();
    assert_eq!(item.get("privateKey"), "synthetic");
    assert!(item.rank("", 5) > 0);
    assert_eq!(item.rank("", 1), 0);
    raw["reprompt"] = json!(1);
    assert!(Item::decode(raw, &key).unwrap().is_none());
}
