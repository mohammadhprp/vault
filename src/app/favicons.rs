use crate::bitwarden::Item;
use rune::{Pixels, TrayIcon};
use std::{
    collections::{BTreeSet, HashMap},
    io::Read,
    sync::mpsc,
    time::Duration,
};

#[derive(Default)]
pub struct Cache {
    pub enabled: bool,
    images: HashMap<String, Pixels>,
    // Avoid re-requesting a failed icon every automatic sync in the same session.
    attempted: BTreeSet<String>,
    pending: Option<mpsc::Receiver<(String, TrayIcon)>>,
    lifetime: Option<std::sync::Arc<()>>,
}
fn host(item: &Item) -> Option<String> {
    if item.kind != 1 || item.deleted {
        return None;
    }
    let url = url::Url::parse(item.get("uri")).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let domain = url.domain()?;
    if !domain.contains('.')
        || [
            ".local",
            ".internal",
            ".localhost",
            ".invalid",
            ".test",
            ".example",
            ".lan",
            ".onion",
        ]
        .iter()
        .any(|suffix| domain.ends_with(suffix))
        || !domain
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.'))
    {
        return None;
    }
    Some(domain.to_owned())
}
impl Cache {
    pub fn clear(&mut self) {
        self.lifetime = None;
        self.images.clear();
        self.attempted.clear();
        self.pending = None
    }
    pub fn get(&self, item: &Item) -> Option<&Pixels> {
        if !self.enabled {
            return None;
        }
        self.images.get(&host(item)?)
    }
    pub fn toggle(&mut self, items: &[Item], eu: bool) {
        self.enabled = !self.enabled;
        if self.enabled {
            self.load(items, eu)
        } else {
            self.clear()
        }
    }
    pub fn load(&mut self, items: &[Item], eu: bool) {
        if !self.enabled || self.pending.is_some() {
            return;
        }
        let domains: BTreeSet<_> = items
            .iter()
            .filter_map(host)
            .filter(|d| !self.images.contains_key(d) && !self.attempted.contains(d))
            .collect();
        if domains.is_empty() {
            return;
        }
        self.attempted.extend(domains.iter().cloned());
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let lifetime = std::sync::Arc::new(());
        let active = std::sync::Arc::downgrade(&lifetime);
        self.lifetime = Some(lifetime);
        std::thread::spawn(move || {
            let Ok(client) = reqwest::blocking::Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(5))
                .build()
            else {
                return;
            };
            let server = if eu {
                "icons.bitwarden.eu"
            } else {
                "icons.bitwarden.net"
            };
            for name in domains {
                if active.upgrade().is_none() {
                    break;
                }
                let Ok(response) = client
                    .get(format!("https://{server}/{name}/icon.png"))
                    .send()
                else {
                    continue;
                };
                if !response.status().is_success() {
                    continue;
                }
                let mut bytes = Vec::new();
                if response.take(131073).read_to_end(&mut bytes).is_err()
                    || bytes.len() > 131072
                    || bytes.len() < 24
                {
                    continue;
                }
                if [16, 20]
                    .iter()
                    .any(|&i| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap()) > 256)
                {
                    continue;
                }
                if let Ok(pic) = TrayIcon::from_png_resized(&bytes, 96)
                    && tx.send((name, pic)).is_err()
                {
                    break;
                }
            }
        });
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(rx) = &self.pending {
            loop {
                match rx.try_recv() {
                    Ok((name, pic)) => {
                        self.images
                            .insert(name, Pixels::from_rgba(pic.width, pic.height, pic.rgba));
                        changed = true;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.pending = None;
                        self.lifetime = None;
                        break;
                    }
                }
            }
        }
        changed
    }
}

#[test]
fn disconnected_icon_job_does_not_invalidate_or_remain_pending() {
    let (send, receive) = mpsc::channel();
    let mut cache = Cache::default();
    cache.pending = Some(receive);
    drop(send);
    assert!(!cache.poll());
    assert!(cache.pending.is_none());
    cache.attempted.insert("example.invalid".into());
    cache.clear();
    assert!(cache.attempted.is_empty());
}
