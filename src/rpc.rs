// nota para draken: le agregue un rpc de discord para que se vea lo que suena en el perfil
// sin login ni cuenta, usa una app de discord que cree y las portadas salen de youtube
// si hay que cambiar la app se cambia el client_id de abajo
use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CLIENT_ID: &str = "1577266065396867082";
const MIN_GAP_MS: u64 = 4500;
const SEEK_TOLERANCE_MS: u64 = 1500;
const HEARTBEAT_MS: u64 = 45000;
const APP_NAME: &str = "Aero";

pub struct Rpc {
    stream: Option<UnixStream>,
    connected: bool,
    last_sent_ms: u64,
    last_start_ms: u64,
    last_signature: String,
    last_beat_ms: u64,
    token: Option<String>,
    assets: Arc<Mutex<HashMap<String, String>>>,
}

impl Rpc {
    pub fn new() -> Self {
        Self {
            stream: None,
            connected: false,
            last_sent_ms: 0,
            last_start_ms: 0,
            last_signature: String::new(),
            last_beat_ms: 0,
            token: None,
            assets: Arc::new(Mutex::new(cache_load())),
        }
    }

    pub fn set_token(&mut self, token: Option<String>) {
        self.token = token;
    }

    pub fn connect(&mut self) -> bool {
        if self.connected {
            return true;
        }
        let mut paths = vec!["/tmp/discord-ipc-0".to_string()];
        if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
            paths.push(format!("{}/discord-ipc-0", xdg));
        }
        if let Ok(tmp) = std::env::var("TMPDIR") {
            paths.push(format!("{}/discord-ipc-0", tmp));
        }
        for path in &paths {
            match UnixStream::connect(path) {
                Ok(s) => {
                    if self.handshake(s) {
                        return true;
                    }
                }
                Err(_) => {}
            }
        }
        false
    }

    fn handshake(&mut self, mut s: UnixStream) -> bool {
        s.set_read_timeout(Some(Duration::from_secs(2))).ok();
        s.set_write_timeout(Some(Duration::from_secs(2))).ok();
        let payload = format!(r#"{{"v":1,"client_id":"{}"}}"#, CLIENT_ID);
        match write_frame(&mut s, 0, &payload) {
            Ok(_) => {
                let mut resp = [0u8; 4096];
                let _ = s.read(&mut resp);
                self.stream = Some(s);
                self.connected = true;
                true
            }
            Err(_) => false,
        }
    }

    pub fn set_song(
        &mut self,
        title: &str,
        artist: &str,
        album: &str,
        cover_url: Option<&str>,
        position_ms: u64,
        duration_ms: u64,
        playing: bool,
    ) {
        if !self.connect() {
            return;
        }
        let now = now_ms();
        let now_s = now / 1000;
        let signature = format!("{}|{}|{}|{}|{}", title, artist, album, playing, duration_ms);
        let song_changed = signature != self.last_signature;
        let start = if playing {
            now_s.saturating_sub(position_ms / 1000)
        } else {
            0
        };
        let seeked = playing
            && self.last_start_ms > 0
            && (start as i64 - self.last_start_ms as i64).unsigned_abs() > SEEK_TOLERANCE_MS / 1000;
        let heartbeat = now.saturating_sub(self.last_beat_ms) >= HEARTBEAT_MS;
        let rate_limited = now.saturating_sub(self.last_sent_ms) < MIN_GAP_MS;

        if rate_limited && !song_changed && !seeked && !heartbeat {
            return;
        }
        if !song_changed
            && !seeked
            && !heartbeat
            && now.saturating_sub(self.last_sent_ms) < MIN_GAP_MS
        {
            return;
        }

        let (start_ts, end_ts) = if playing {
            (Some(start), Some(start + duration_ms / 1000))
        } else {
            (None, None)
        };

        let mut assets = serde_json::Map::new();
        match cover_url {
            Some(url) => {
                let cached = self.assets.lock().unwrap().get(url).cloned();
                match cached {
                    Some(path) => {
                        assets.insert("large_image".into(), serde_json::Value::String(path));
                    }
                    None => {
                        if let Some(token) = self.token.clone() {
                            let url2 = url.to_string();
                            let assets_map = Arc::clone(&self.assets);
                            std::thread::spawn(move || {
                                if let Some(path) = resolve_asset(&url2, &token) {
                                    let mut map = assets_map.lock().unwrap();
                                    map.insert(url2, path);
                                    cache_save(&map);
                                }
                            });
                        }
                        assets.insert(
                            "large_image".into(),
                            serde_json::Value::String(url.to_string()),
                        );
                    }
                }
                assets.insert(
                    "large_text".into(),
                    serde_json::Value::String(album.to_string()),
                );
            }
            None => {}
        }

        let mut activity = serde_json::Map::new();
        activity.insert("type".into(), serde_json::json!(2));
        activity.insert("name".into(), serde_json::Value::String(APP_NAME.into()));
        activity.insert(
            "details".into(),
            serde_json::Value::String(title.to_string()),
        );
        activity.insert(
            "state".into(),
            serde_json::Value::String(artist.to_string()),
        );
        let mut ts = serde_json::Map::new();
        if let Some(s) = start_ts {
            ts.insert("start".into(), serde_json::json!(s));
        }
        if let Some(e) = end_ts {
            ts.insert("end".into(), serde_json::json!(e));
        }
        if !ts.is_empty() {
            activity.insert("timestamps".into(), serde_json::Value::Object(ts));
        }
        if !assets.is_empty() {
            activity.insert("assets".into(), serde_json::Value::Object(assets));
        }
        activity.insert(
            "buttons".into(),
            serde_json::json!([{"label": "Listen now", "url": "https://music.youtube.com/"}]),
        );

        let payload = serde_json::json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": serde_json::Value::Object(activity),
            },
            "nonce": now.to_string(),
        });
        let activity = payload.to_string();
        let s = match self.stream.as_mut() {
            Some(s) => s,
            None => return,
        };
        if write_frame(s, 1, &activity).is_err() {
            self.connected = false;
            self.stream = None;
            return;
        }
        self.last_sent_ms = now;
        self.last_signature = signature;
        if playing {
            self.last_start_ms = start;
        }
        if heartbeat {
            self.last_beat_ms = now;
        }
    }

    pub fn clear(&mut self) {
        if !self.connected {
            return;
        }
        let cmd = format!(
            r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{}}},"nonce":"{}"}}"#,
            std::process::id(),
            now_ms()
        );
        let s = match self.stream.as_mut() {
            Some(s) => s,
            None => return,
        };
        let _ = write_frame(s, 1, &cmd);
        self.last_signature.clear();
    }
}

pub fn youtube_id(filename: &str) -> Option<String> {
    let parts: Vec<&str> = filename.split('.').collect();
    if parts.len() >= 3 {
        let id = parts[parts.len() - 2];
        if id.len() == 11
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Some(id.to_string());
        }
    }
    None
}

pub fn cover_url_for(filename: &str) -> Option<String> {
    youtube_id(filename).map(|id| format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id))
}

fn write_frame(s: &mut UnixStream, opcode: u32, payload: &str) -> std::io::Result<()> {
    let mut buf = Vec::with_capacity(8 + payload.len());
    buf.extend_from_slice(&opcode.to_le_bytes());
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(payload.as_bytes());
    s.write_all(&buf)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn cache_path() -> std::path::PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("aero-player").join("rpc_assets.json")
}

fn cache_load() -> HashMap<String, String> {
    let p = cache_path();
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&txt) {
            return map;
        }
    }
    HashMap::new()
}

fn cache_save(map: &HashMap<String, String>) {
    let p = cache_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(txt) = serde_json::to_string(map) {
        let _ = std::fs::write(&p, txt);
    }
}

fn resolve_asset(url: &str, token: &str) -> Option<String> {
    let clean = url.split('?').next().unwrap_or(url);
    let body = format!(r#"{{"urls":["{}"]}}"#, clean);
    let out = Command::new("curl")
        .args([
            "-s",
            "-m",
            "8",
            "-X",
            "POST",
            &format!(
                "https://discord.com/api/v9/applications/{}/external-assets",
                CLIENT_ID
            ),
            "-H",
            &format!("Authorization: Bearer {}", token),
            "-H",
            "Content-Type: application/json",
            "-d",
            &body,
        ])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let path = json
        .as_array()?
        .first()?
        .get("external_asset_path")?
        .as_str()?;
    Some(format!("mp:{}", path))
}
