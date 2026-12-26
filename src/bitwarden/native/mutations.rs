//! Native personal-vault writes via the official SDK. Every existing-item write
//! is fenced by current authenticated account material and the observed revision.
use super::*;
use bitwarden_api_api::models::{CipherDetailsResponseModel, FolderResponseModel};
use bitwarden_vault::{
    CipherCreateRequest, CipherEditRequest, CipherId, CipherViewType, FolderAddEditRequest,
    FolderId, LoginUriView,
};

const UNSUPPORTED: &str = "This item contains unsupported data. Edit it in Bitwarden.";
const STALE: &str = "Item changed elsewhere. Sync before trying again.";
const WRITE: &str = "Change unconfirmed. Sync before retrying.";

/// Fail closed on non-null unknown response fields. Known aliases may change
/// casing, but encrypted values and nested data must round-trip exactly.
fn known_wire(raw: &Value, canonical: &Value) -> bool {
    match (raw, canonical) {
        (Value::Object(raw), Value::Object(canonical)) => raw.iter().all(|(key, value)| {
            if value.is_null() {
                return true;
            }
            let alias = key
                .chars()
                .next()
                .map(|first| format!("{}{}", first.to_ascii_lowercase(), &key[first.len_utf8()..]))
                .unwrap_or_default();
            let alias = if key == "R#type" { "type" } else { &alias };
            canonical
                .get(key)
                .or_else(|| canonical.get(alias))
                .is_some_and(|known| known_wire(value, known))
        }),
        (Value::Array(raw), Value::Array(canonical)) => {
            raw.len() == canonical.len() && raw.iter().zip(canonical).all(|(a, b)| known_wire(a, b))
        }
        _ => raw == canonical,
    }
}
// Legacy "data" may be a duplicate encrypted CipherData JSON object. Do not
// replace unknown fields that only exist in that duplicate. The current SDK
// recognizes V2's sealed envelope and validates its version and authentication.
fn preserved_data(raw: &Value, model: &CipherDetailsResponseModel) -> bool {
    let Some(data) = model.data.as_deref().filter(|s| !s.is_empty()) else {
        return true;
    };
    let Ok(Value::Object(data)) = serde_json::from_str::<Value>(data) else {
        return false;
    };
    if data.contains_key("format_version") {
        return data.get("format_version").and_then(Value::as_u64) == Some(1)
            && data
                .keys()
                .all(|k| matches!(k.as_str(), "format_version" | "wrapped_cek" | "envelope"))
            && data.contains_key("wrapped_cek")
            && data.contains_key("envelope");
    }
    let group = match raw["type"].as_i64() {
        Some(1) => "login",
        Some(2) => "secureNote",
        Some(3) => "card",
        Some(4) => "identity",
        Some(5) => "sshKey",
        _ => return false,
    };
    data.iter().all(|(key, value)| {
        if value.is_null() {
            return true;
        }
        let find = |row: &Value| {
            row.as_object().is_some_and(|obj| {
                obj.iter()
                    .any(|(name, known)| name.eq_ignore_ascii_case(key) && value == known)
            })
        };
        find(raw) || find(&raw[group])
    })
}
fn supported_wire(raw: &Value) -> Result<CipherDetailsResponseModel> {
    let model: CipherDetailsResponseModel =
        serde_json::from_value(raw.clone()).map_err(|_| UNSUPPORTED)?;
    let canonical = serde_json::to_value(&model).map_err(|_| UNSUPPORTED)?;
    if !known_wire(raw, &canonical) || !preserved_data(raw, &model) {
        return Err(UNSUPPORTED);
    }
    if model.organization_id.is_some()
        || model
            .collection_ids
            .as_ref()
            .is_some_and(|ids| !ids.is_empty())
        || model
            .shared_folder_ids
            .as_ref()
            .is_some_and(|ids| !ids.is_empty())
        || model.reprompt.map(|v| v.as_i64()) != Some(0)
        || model.partial_data.is_some()
        || model.view_password == Some(false)
        || model.edit == Some(false)
    {
        return Err(UNSUPPORTED);
    }
    Ok(model)
}
fn personal_view(view: &CipherView) -> Result<()> {
    if view.organization_id.is_some()
        || !view.collection_ids.is_empty()
        || view.partial
        || view.reprompt != CipherRepromptType::None
        || !view.view_password
        || !view.edit
        || !(1..=5).contains(&(view.r#type as i32))
    {
        return Err(UNSUPPORTED);
    }
    Ok(())
}
fn editable_view(view: &CipherView) -> Result<()> {
    personal_view(view)?;
    // Do not rewrite items with credentials/attachments this UI cannot verify.
    // Soft-delete/restore still use their server endpoints without re-encryption.
    if view.deleted_date.is_some()
        || view.local_data.is_some()
        || view.attachments.as_ref().is_some_and(|a| !a.is_empty())
        || view
            .attachment_decryption_failures
            .as_ref()
            .is_some_and(|a| !a.is_empty())
        || view
            .login
            .as_ref()
            .and_then(|v| v.fido2_credentials.as_ref())
            .is_some_and(|v| !v.is_empty())
    {
        return Err(UNSUPPORTED);
    }
    Ok(())
}
fn folder_id(raw: &Value) -> Result<Option<FolderId>> {
    match raw.get("folderId") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(id)) if id.is_empty() => Ok(None),
        Some(Value::String(id)) => uuid::Uuid::parse_str(id)
            .map(FolderId::new)
            .map(Some)
            .map_err(|_| FORMAT),
        _ => Err(FORMAT),
    }
}
fn patch_view(mut view: CipherView, item: &Item) -> Result<CipherView> {
    editable_view(&view)?;
    if view.r#type as i32 != item.kind || item.deleted {
        return Err(UNSUPPORTED);
    }
    let (_, schema) = core::schema(item.kind).ok_or(FORMAT)?;
    if item
        .fields
        .keys()
        .any(|field| !schema.contains(field) && !matches!(field.as_str(), "name" | "notes" | "uri"))
    {
        return Err(FORMAT);
    }
    let set = |field: &str, slot: &mut Option<String>| {
        if let Some(value) = item.fields.get(field) {
            if let Some(old) = slot.as_mut() {
                old.zeroize();
            }
            *slot = (!value.expose_secret().is_empty()).then(|| value.expose_secret().to_owned());
        }
    };
    if let Some(name) = item.fields.get("name") {
        if name.expose_secret().trim().is_empty() {
            return Err("Enter a name.");
        }
        view.name.zeroize();
        view.name = name.expose_secret().to_owned();
    }
    set("notes", &mut view.notes);
    view.folder_id = folder_id(&item.raw)?;
    view.favorite = item.favorite;
    if let Some(login) = view.login.as_mut() {
        set("username", &mut login.username);
        set("password", &mut login.password);
        set("totp", &mut login.totp);
        if let Some(uri) = item.fields.get("uri") {
            let value = uri.expose_secret();
            if let Some(first) = login.uris.as_mut().and_then(|rows| rows.first_mut()) {
                if let Some(old) = first.uri.as_mut() {
                    old.zeroize();
                }
                first.uri = (!value.is_empty()).then(|| value.to_owned());
                first.uri_checksum = None;
            } else if !value.is_empty() {
                login.uris = Some(vec![LoginUriView {
                    uri: Some(value.to_owned()),
                    r#match: None,
                    uri_checksum: None,
                }]);
            }
        }
    }
    if let Some(card) = view.card.as_mut() {
        set("cardholderName", &mut card.cardholder_name);
        set("brand", &mut card.brand);
        set("number", &mut card.number);
        set("expMonth", &mut card.exp_month);
        set("expYear", &mut card.exp_year);
        set("code", &mut card.code);
    }
    if let Some(identity) = view.identity.as_mut() {
        set("title", &mut identity.title);
        set("firstName", &mut identity.first_name);
        set("middleName", &mut identity.middle_name);
        set("lastName", &mut identity.last_name);
        set("company", &mut identity.company);
        set("email", &mut identity.email);
        set("phone", &mut identity.phone);
        set("username", &mut identity.username);
        set("address1", &mut identity.address1);
        set("address2", &mut identity.address2);
        set("address3", &mut identity.address3);
        set("city", &mut identity.city);
        set("state", &mut identity.state);
        set("postalCode", &mut identity.postal_code);
        set("country", &mut identity.country);
        set("ssn", &mut identity.ssn);
        set("passportNumber", &mut identity.passport_number);
        set("licenseNumber", &mut identity.license_number);
    }
    if let Some(ssh) = view.ssh_key.as_mut() {
        let changed = [
            ("privateKey", ssh.private_key.as_str()),
            ("publicKey", ssh.public_key.as_str()),
            ("keyFingerprint", ssh.fingerprint.as_str()),
        ]
        .iter()
        .any(|(field, original)| {
            item.fields
                .get(*field)
                .is_some_and(|value| value.expose_secret() != *original)
        });
        if changed {
            return Err(
                "SSH key material changes need Bitwarden's key editor. Metadata can be edited here.",
            );
        }
    }
    Ok(view)
}
fn create_request(item: &Item) -> Result<CipherCreateRequest> {
    if !(1..=4).contains(&item.kind) {
        return Err("Create SSH keys in Bitwarden; existing key metadata can be edited here.");
    }
    let now = chrono::Utc::now().to_rfc3339();
    let view:CipherView=serde_json::from_value(json!({"name":"", "type":item.kind,"reprompt":0,"collectionIds":[],
        "favorite":false,"organizationUseTotp":false,"edit":true,"viewPassword":true,"creationDate":now,"revisionDate":now,
        "login":if item.kind==1 {json!({})} else {Value::Null},"secureNote":if item.kind==2 {json!({"type":0})} else {Value::Null},
        "card":if item.kind==3 {json!({})} else {Value::Null},"identity":if item.kind==4 {json!({})} else {Value::Null}
    })).map_err(|_|FORMAT)?;
    let view = patch_view(view, item)?;
    let kind = match item.kind {
        1 => CipherViewType::Login(view.login.ok_or(FORMAT)?),
        2 => CipherViewType::SecureNote(view.secure_note.ok_or(FORMAT)?),
        3 => CipherViewType::Card(view.card.ok_or(FORMAT)?),
        4 => CipherViewType::Identity(view.identity.ok_or(FORMAT)?),
        _ => return Err(FORMAT),
    };
    Ok(CipherCreateRequest {
        organization_id: None,
        collection_ids: vec![],
        folder_id: view.folder_id,
        name: view.name,
        notes: view.notes,
        favorite: view.favorite,
        reprompt: CipherRepromptType::None,
        r#type: kind,
        fields: vec![],
        archived_date: None,
    })
}
fn verify_reply(view: CipherView, expected: &Item) -> Result<String> {
    personal_view(&view)?;
    let id = view.id.ok_or(WRITE)?.to_string();
    let folder = view.folder_id.map(|id| id.to_string());
    let raw = json!({"id":id,"folderId":folder});
    let actual = map_view(view, expected.kind, &raw)?.ok_or(WRITE)?;
    if actual.favorite != expected.favorite
        || actual.raw["folderId"] != expected.raw["folderId"]
        || expected
            .fields
            .keys()
            .any(|field| actual.get(field) != expected.get(field))
    {
        return Err(WRITE);
    }
    Ok(id)
}
impl Account {
    pub(in crate::bitwarden) fn change_native(&self, change: &Change) -> Result<Option<String>> {
        let session = self.native.as_ref().ok_or(FORMAT)?;
        let token = session.tokens.ensure_access(&self.client, session.eu)?;
        let body = fetch_sync(&self.client, &self.api, &token)?;
        let (keys, unlock, id) = account_material(&body)?;
        if keys != &session.account_keys || unlock != &session.unlock || id != session.user_id {
            return Err(V2_STATE_CHANGED);
        }
        if let Change::FolderSave { id, revision, name } = change {
            return change_folder(session, &body, id.as_deref(), revision.as_deref(), name);
        }
        let rows = wire_field(&body, "ciphers", "Ciphers")
            .and_then(Value::as_array)
            .ok_or(SYNC_FORMAT)?;
        let raw = match change {
            Change::Save(item) => &item.raw,
            Change::Trash(raw) | Change::Restore(raw) => raw,
            Change::FolderSave { .. } => return Err(FORMAT),
        };
        let target = if raw["id"].is_null() {
            None
        } else {
            let id =
                uuid::Uuid::parse_str(raw["id"].as_str().ok_or(FORMAT)?).map_err(|_| FORMAT)?;
            let current = rows
                .iter()
                .find(|row| {
                    row["id"]
                        .as_str()
                        .and_then(|v| uuid::Uuid::parse_str(v).ok())
                        == Some(id)
                })
                .ok_or(STALE)?;
            if !core::revision(
                raw["revisionDate"].as_str().unwrap_or_default(),
                current["revisionDate"].as_str().unwrap_or_default(),
            ) {
                return Err(STALE);
            }
            Some((CipherId::new(id), supported_wire(current)?))
        };
        runtime()?.block_on(async {
            let vault = session.sdk.vault();
            let ciphers = vault.ciphers();
            let repository = session
                .sdk
                .platform()
                .state()
                .get::<Cipher>()
                .map_err(|_| WRITE)?;
            if let Change::Save(item) = change
                && let Some(folder) = folder_id(&item.raw)?
            {
                let available = body["folders"].as_array().is_some_and(|rows| {
                    rows.iter()
                        .any(|r| r["id"].as_str() == Some(folder.to_string().as_str()))
                });
                if !available {
                    return Err("Folder changed. Sync before trying again.");
                }
            }
            match (change, target) {
                (Change::Save(item), None) => {
                    let view = ciphers
                        .create(create_request(item)?)
                        .await
                        .map_err(|_| WRITE)?;
                    verify_reply(view, item).map(Some)
                }
                (Change::Save(item), Some((id, model))) => {
                    let cipher = Cipher::try_from(model).map_err(|_| UNSUPPORTED)?;
                    let view = ciphers
                        .decrypt(cipher.clone())
                        .await
                        .map_err(|_| UNSUPPORTED)?;
                    let request = CipherEditRequest::try_from(patch_view(view, item)?)
                        .map_err(|_| UNSUPPORTED)?;
                    if request.id != id {
                        return Err(UNSUPPORTED);
                    }
                    repository.set(id, cipher).await.map_err(|_| WRITE)?;
                    let updated = ciphers.edit(request).await.map_err(|_| WRITE)?;
                    let receipt = verify_reply(updated, item)?;
                    if receipt != id.to_string() {
                        return Err(WRITE);
                    }
                    Ok(Some(receipt))
                }
                (Change::Trash(_), Some((id, model))) => {
                    let cipher = Cipher::try_from(model).map_err(|_| UNSUPPORTED)?;
                    let view = ciphers
                        .decrypt(cipher.clone())
                        .await
                        .map_err(|_| UNSUPPORTED)?;
                    personal_view(&view)?;
                    if view.deleted_date.is_some() {
                        return Err(STALE);
                    }
                    repository.set(id, cipher).await.map_err(|_| WRITE)?;
                    ciphers.soft_delete(id).await.map_err(|_| WRITE)?;
                    Ok(Some(id.to_string()))
                }
                (Change::Restore(_), Some((id, model))) => {
                    let cipher = Cipher::try_from(model).map_err(|_| UNSUPPORTED)?;
                    let view = ciphers
                        .decrypt(cipher.clone())
                        .await
                        .map_err(|_| UNSUPPORTED)?;
                    personal_view(&view)?;
                    if view.deleted_date.is_none() {
                        return Err(STALE);
                    }
                    repository.set(id, cipher).await.map_err(|_| WRITE)?;
                    let restored = ciphers.restore(id).await.map_err(|_| WRITE)?;
                    personal_view(&restored)?;
                    if restored.id != Some(id) || restored.deleted_date.is_some() {
                        return Err(WRITE);
                    }
                    Ok(Some(id.to_string()))
                }
                _ => Err(FORMAT),
            }
        })
    }
}

fn change_folder(
    session: &Session,
    body: &Value,
    id: Option<&str>,
    revision: Option<&str>,
    name: &SecretString,
) -> Result<Option<String>> {
    if name.expose_secret().trim().is_empty() || name.expose_secret().chars().count() > 255 {
        return Err("Enter a valid folder name.");
    }
    let request = FolderAddEditRequest {
        name: name.expose_secret().to_owned(),
    };
    let current = if let Some(id) = id {
        let id = uuid::Uuid::parse_str(id)
            .map(FolderId::new)
            .map_err(|_| FORMAT)?;
        let raw = body["folders"]
            .as_array()
            .and_then(|rows| {
                rows.iter()
                    .find(|row| row["id"].as_str() == Some(id.to_string().as_str()))
            })
            .ok_or(STALE)?;
        if !core::revision(
            revision.unwrap_or_default(),
            raw["revisionDate"].as_str().unwrap_or_default(),
        ) {
            return Err(STALE);
        }
        let model: FolderResponseModel =
            serde_json::from_value(raw.clone()).map_err(|_| UNSUPPORTED)?;
        if !known_wire(raw, &serde_json::to_value(&model).map_err(|_| UNSUPPORTED)?) {
            return Err(UNSUPPORTED);
        }
        Some((id, SdkFolder::try_from(model).map_err(|_| UNSUPPORTED)?))
    } else {
        None
    };
    runtime()?.block_on(async {
        let folders = session.sdk.vault().folders();
        let reply = if let Some((id, folder)) = current {
            #[allow(deprecated)]
            folders.decrypt(folder.clone()).map_err(|_| UNSUPPORTED)?;
            session
                .sdk
                .platform()
                .state()
                .get::<SdkFolder>()
                .map_err(|_| WRITE)?
                .set(id, folder)
                .await
                .map_err(|_| WRITE)?;
            let reply = folders.edit(id, request).await.map_err(|_| WRITE)?;
            if reply.id != Some(id) {
                return Err(WRITE);
            }
            reply
        } else {
            folders.create(request).await.map_err(|_| WRITE)?
        };
        if reply.name != name.expose_secret() {
            return Err(WRITE);
        }
        Ok(Some(reply.id.ok_or(WRITE)?.to_string()))
    })
}

#[cfg(test)]
pub(super) fn verify_mock_writes(
    email: &str,
    password: &str,
    kdf: SdkKdf,
    mut body: Value,
    v2: bool,
) {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        sync::atomic::{AtomicBool, Ordering},
    };
    body["ciphers"] = json!([]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let mut wire = body.clone();
    let done = Arc::new(AtomicBool::new(false));
    let stop = done.clone();
    let server = std::thread::spawn(move || {
        let mut count = 0;
        while !stop.load(Ordering::SeqCst) {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            // Darwin may inherit nonblocking mode from the listener. HTTP
            // clients may also open an idle speculative connection.
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => continue,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Ok(_) => {}
                Err(e) => panic!("loopback test transport: {e}"),
            }
            let req: Vec<_> = line.split_whitespace().map(str::to_owned).collect();
            let (mut len, mut auth) = (0, false);
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(v) = lower.strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                if lower.trim() == "authorization: bearer synthetic-access" {
                    auth = true;
                }
            }
            assert!(auth, "missing synthetic bearer");
            let mut bytes = vec![0; len];
            reader.read_exact(&mut bytes).unwrap();
            drop(reader);
            let (method, path) = (&req[0], &req[1]);
            let payload: Value = if bytes.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&bytes).unwrap()
            };
            let mut status = "200 OK";
            let response = if method == "GET" && path.starts_with("/sync?") {
                wire.clone()
            } else {
                count += 1;
                assert!(!String::from_utf8_lossy(&bytes).contains("synthetic private"));
                let rev = format!("2026-01-01T00:00:{:02}Z", count);
                if path == "/ciphers"
                    || (path.starts_with("/ciphers/")
                        && !path.ends_with("/delete")
                        && !path.ends_with("/restore"))
                {
                    let mut row = payload.clone();
                    for key in [
                        "encryptedFor",
                        "encryptedByKeyId",
                        "lastKnownRevisionDate",
                        "attachments2",
                    ] {
                        row.as_object_mut().unwrap().remove(key);
                    }
                    let id = if method == "POST" {
                        uuid::Uuid::new_v4().to_string()
                    } else {
                        path.rsplit('/').next().unwrap().to_owned()
                    };
                    row["id"] = json!(id);
                    row["revisionDate"] = json!(rev);
                    row["creationDate"] = json!("2026-01-01T00:00:00Z");
                    row["object"] = json!("cipher");
                    row["edit"] = json!(true);
                    row["viewPassword"] = json!(true);
                    row["collectionIds"] = json!([]);
                    row["organizationUseTotp"] = json!(false);
                    assert_eq!(row["data"].as_str().is_some(), v2);
                    let model: CipherDetailsResponseModel = serde_json::from_value(row).unwrap();
                    let row = serde_json::to_value(model).unwrap();
                    let rows = wire["ciphers"].as_array_mut().unwrap();
                    if method == "POST" {
                        rows.push(row.clone());
                    } else {
                        let old = rows.iter_mut().find(|r| r["id"] == id).unwrap();
                        assert!(payload["lastKnownRevisionDate"].is_string());
                        *old = row.clone();
                    }
                    row
                } else if path.ends_with("/delete") || path.ends_with("/restore") {
                    let id = path.split('/').nth(2).unwrap();
                    let row = wire["ciphers"]
                        .as_array_mut()
                        .unwrap()
                        .iter_mut()
                        .find(|r| r["id"] == id)
                        .unwrap();
                    let deleting = path.ends_with("/delete");
                    row["deletedDate"] = if deleting { json!(rev) } else { Value::Null };
                    row["revisionDate"] = json!(rev);
                    if deleting {
                        status = "204 No Content";
                        Value::Null
                    } else {
                        row.clone()
                    }
                } else if path == "/folders" || path.starts_with("/folders/") {
                    let id = if method == "POST" {
                        uuid::Uuid::new_v4().to_string()
                    } else {
                        path.rsplit('/').next().unwrap().to_owned()
                    };
                    let row = json!({"id":id,"revisionDate":rev,"name":payload["name"],"object":"folder"});
                    let rows = wire["folders"].as_array_mut().unwrap();
                    if method == "POST" {
                        rows.push(row.clone())
                    } else {
                        *rows.iter_mut().find(|r| r["id"] == id).unwrap() = row.clone();
                    }
                    row
                } else {
                    status = "404 Not Found";
                    Value::Null
                }
            };
            let bytes = if status.starts_with("204") {
                vec![]
            } else {
                serde_json::to_vec(&response).unwrap()
            };
            write!(stream,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();
            stream.write_all(&bytes).unwrap();
        }
        count
    });
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (sdk, tokens) = sdk_client(Some(ClientSettings {
            api_url: url.clone(),
            identity_url: url.clone(),
            ..Default::default()
        }))
        .unwrap();
        let sign = SignIn {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .no_proxy()
                .build()
                .unwrap(),
            email: email.into(),
            eu: false,
            native: Pending {
                password: SecretString::from(password),
                kdf,
                sdk,
                tokens,
            },
            hash: SecretString::from("synthetic"),
            id: "fixture".into(),
        };
        let Response::Loaded(account, _, _, _, _) = sign
            .native
            .finish_body(&sign, url, SecretString::from("synthetic-access"), body)
            .unwrap()
        else {
            panic!("fixture login")
        };
        let folder = account
            .change(&Change::FolderSave {
                id: None,
                revision: None,
                name: SecretString::from("synthetic private folder"),
            })
            .unwrap()
            .unwrap();
        let mut item = Item {
            kind: 1,
            favorite: false,
            deleted: false,
            raw: json!({"folderId":folder}),
            fields: Default::default(),
        };
        for (key, value) in [
            ("name", "synthetic private name"),
            ("username", "synthetic private user"),
            ("password", "synthetic private password"),
            ("uri", "https://example.invalid"),
        ] {
            item.fields.insert(key.into(), SecretString::from(value));
        }
        let id = account.change(&Change::Save(item)).unwrap().unwrap();
        let get = || {
            let Response::Loaded(_, mut items, folders, _, _) = account.clone().sync().unwrap()
            else {
                panic!("sync fixture")
            };
            (items.pop().unwrap(), folders)
        };
        let (mut item, folders) = get();
        assert_eq!(item.raw["id"], id);
        let f = folders.iter().find(|f| f.id == folder).unwrap();
        account
            .change(&Change::FolderSave {
                id: Some(folder),
                revision: f.revision.clone(),
                name: SecretString::from("synthetic private renamed"),
            })
            .unwrap();
        let mut stale = item.raw.clone();
        stale["revisionDate"] = json!("2000-01-01T00:00:00Z");
        assert_eq!(account.change(&Change::Trash(stale)), Err(STALE));
        item.favorite = true;
        item.fields.insert(
            "password".into(),
            SecretString::from("synthetic private new password"),
        );
        assert_eq!(
            account.change(&Change::Save(item)).unwrap(),
            Some(id.clone())
        );
        let (item, _) = get();
        assert!(item.favorite);
        assert_eq!(item.get("password"), "synthetic private new password");
        account.change(&Change::Trash(item.raw)).unwrap();
        let (item, _) = get();
        assert!(item.deleted);
        account.change(&Change::Restore(item.raw)).unwrap();
        let (item, _) = get();
        assert!(!item.deleted);
    }));
    done.store(true, Ordering::SeqCst);
    let count = server.join().unwrap();
    result.unwrap();
    assert_eq!(count, 6);
}

#[test]
fn unsupported_wire_is_refused() {
    let supported = json!({"type":1,"reprompt":0,"edit":true,"viewPassword":true,"login":{"username":"2.synthetic"}});
    assert!(supported_wire(&supported).is_ok());
    let mut row = supported.clone();
    row["futureCipherField"] = json!("unsupported");
    assert!(supported_wire(&row).is_err());
    let mut row = supported.clone();
    row["data"] = json!(r#"{"future":"unsupported"}"#);
    assert!(supported_wire(&row).is_err());
    let mut row = supported;
    row["data"] = json!(r#"{"Username":"2.synthetic"}"#);
    assert!(supported_wire(&row).is_ok());
}
