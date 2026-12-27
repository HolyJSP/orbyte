//! Plugins are folders with a `plugin.json` and ordinary web files. This reads and checks them, and
//! decides what a plugin's pages may load. What they may *do* is enforced in `ui/plugins.js`.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The version of the plugin interface. Goes up only when old plugins would stop working.
pub const API: u32 = 1;
/// Where the interface and overlays load plugin files from. Not a real website.
pub const BASE: &str = "http://plug.localhost";
pub const PERMISSIONS: [&str; 8] = ["scenes", "sources", "audio", "chat.read", "chat.send", "activity", "stream", "clips"];
const MOST_BYTES: u64 = 50 << 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Overlay {
    pub page: String,
    #[serde(default = "wide")]
    pub w: u32,
    #[serde(default = "tall")]
    pub h: u32,
}
fn wide() -> u32 {
    800
}
fn tall() -> u32 {
    450
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Setting {
    pub id: String,
    pub label: String,
    /// text, number, switch, choice or color
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub value: Value,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default)]
    pub note: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Action {
    pub id: String,
    pub label: String,
}

/// `plugin.json`
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(default, rename = "$schema", skip_serializing)]
    pub schema: Value,
    pub api: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub icon: String,
    /// A script that runs all the time while the plugin is on.
    #[serde(default)]
    pub main: String,
    /// A page shown in its own dock.
    #[serde(default)]
    pub panel: String,
    /// A page people can add to a scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay: Option<Overlay>,
    #[serde(default)]
    pub permissions: Vec<String>,
    /// Websites it may contact, such as "https://api.example.com".
    #[serde(default)]
    pub hosts: Vec<String>,
    #[serde(default)]
    pub settings: Vec<Setting>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

pub fn good_id(s: &str) -> bool {
    (2..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && !s.starts_with('-') && !s.ends_with('-')
}
fn good_file(s: &str) -> bool {
    !s.is_empty() && !s.contains(['\\', ':', '?', '#', '%']) && s.split('/').all(|p| !p.is_empty() && !p.starts_with('.'))
}
/// "https://name.tld", nothing after it.
fn good_host(h: &str) -> bool {
    let Some(n) = h.strip_prefix("https://").or(h.strip_prefix("wss://")) else { return false };
    n.len() < 200 && n.contains('.') && !n.starts_with(['.', '*']) && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b))
}

impl Manifest {
    /// Every message says what to change, since plugin makers read them.
    pub fn read(text: &str) -> Result<Manifest, String> {
        let m: Manifest = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("plugin.json: {e}"))?;
        let bad = |s: String| Err(format!("plugin.json: {s}"));
        if m.api == 0 || m.api > API {
            return bad(format!("\"api\" is {}, but this Orbyte knows version {API}. Update Orbyte or the plugin.", m.api));
        }
        if !good_id(&m.id) {
            return bad("\"id\" needs 2 to 40 small letters, numbers or dashes".into());
        }
        if m.name.trim().is_empty() || m.name.chars().count() > 40 {
            return bad("\"name\" needs 1 to 40 characters".into());
        }
        for (k, f) in [("main", &m.main), ("panel", &m.panel), ("overlay.page", &m.overlay.as_ref().map(|o| o.page.clone()).unwrap_or_default())] {
            if !f.is_empty() && !good_file(f) {
                return bad(format!("\"{k}\" needs to be a file inside the plugin, like \"{k}.html\""));
            }
        }
        if m.overlay.as_ref().is_some_and(|o| o.page.is_empty()) {
            return bad("\"overlay\" needs a \"page\"".into());
        }
        if !m.main.is_empty() && !m.main.ends_with(".js") {
            return bad("\"main\" needs to be a .js file".into());
        }
        if m.main.is_empty() && m.panel.is_empty() && m.overlay.is_none() {
            return bad("add at least one of \"main\", \"panel\" or \"overlay\"".into());
        }
        if let Some(p) = m.permissions.iter().find(|p| !PERMISSIONS.contains(&p.as_str())) {
            return bad(format!("there is no permission \"{p}\". Choose from {}", PERMISSIONS.join(", ")));
        }
        if let Some(h) = m.hosts.iter().find(|h| !good_host(h)) {
            return bad(format!("\"{h}\" in \"hosts\" needs to look like https://api.example.com, with nothing after the name"));
        }
        for s in &m.settings {
            if !["text", "number", "switch", "choice", "color"].contains(&s.kind.as_str()) {
                return bad(format!("setting \"{}\" has type \"{}\". Use text, number, switch, choice or color", s.id, s.kind));
            }
            if s.kind == "choice" && s.options.is_empty() {
                return bad(format!("setting \"{}\" needs \"options\"", s.id));
            }
        }
        Ok(m)
    }
}

/// Read one plugin folder. Checks that the files it names are there.
pub fn load(dir: &Path) -> Result<Manifest, String> {
    let t = std::fs::read_to_string(dir.join("plugin.json")).map_err(|_| "There's no plugin.json in this folder".to_string())?;
    let m = Manifest::read(&t)?;
    let page = m.overlay.as_ref().map(|o| o.page.as_str()).unwrap_or("");
    for f in [m.main.as_str(), &m.panel, page].into_iter().filter(|f| !f.is_empty()) {
        if file(dir, f).is_none() {
            return Err(format!("plugin.json names {f}, but that file isn't in the folder"));
        }
    }
    Ok(m)
}

/// A file inside `dir`, following no links out of it.
pub fn file(dir: &Path, name: &str) -> Option<PathBuf> {
    if !good_file(name) {
        return None;
    }
    let (root, f) = (dir.canonicalize().ok()?, dir.join(name).canonicalize().ok()?);
    (f.starts_with(&root) && f.is_file()).then_some(f)
}

/// What a plugin's pages may load: their own files, the helper, and the websites they listed.
pub fn policy(m: &Manifest) -> String {
    let (own, hosts) = (format!("{BASE}/{}/", m.id), m.hosts.join(" "));
    format!(
        "default-src 'none'; script-src {BASE}/sdk.js {own} 'unsafe-inline'; style-src {BASE}/sdk.css {own} 'unsafe-inline'; img-src {own} data: blob: {hosts}; font-src {own} data:; media-src {own} data: blob: {hosts}; connect-src {own} {hosts}; frame-src 'none'; form-action 'none'; base-uri 'none'; sandbox allow-scripts"
    )
}

/// The page that runs `main`.
pub fn main_page(m: &Manifest) -> String {
    format!("<!doctype html><meta charset=\"utf-8\"><title>{}</title><script src=\"/sdk.js\"></script><script type=\"module\" src=\"/{}/{}\"></script>", m.id, m.id, m.main)
}

pub fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "woff2" => "font/woff2",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => "application/octet-stream",
    }
}

pub struct Reply {
    pub mime: &'static str,
    pub policy: String,
    pub body: Vec<u8>,
}
/// Answer `/id/path` from the plugins folder. `/sdk.js` and `/sdk.css` are handled by the caller.
pub fn serve(plugins: &Path, path: &str) -> Option<Reply> {
    let (id, name) = path.trim_start_matches('/').split_once('/')?;
    if !good_id(id) {
        return None;
    }
    let dir = plugins.join(id);
    let m = load(&dir).ok().filter(|m| m.id == id)?;
    let (kind, body) = if name == "__main" { (mime("x.html"), main_page(&m).into_bytes()) } else { (mime(name), std::fs::read(file(&dir, name)?).ok()?) };
    Some(Reply { mime: kind, policy: policy(&m), body })
}

/// Every plugin folder: its manifest or what's wrong with it, and when it last changed.
pub fn list(plugins: &Path) -> Vec<(String, Result<Manifest, String>, u64)> {
    let mut v: Vec<_> = std::fs::read_dir(plugins)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|d| d.path().is_dir())
        .map(|d| {
            let name = d.file_name().to_string_lossy().to_string();
            let m = load(&d.path()).and_then(|m| if m.id == name { Ok(m) } else { Err(format!("Rename this folder to \"{}\", to match the id in plugin.json", m.id)) });
            let mut newest = 0;
            let _ = walk(&d.path(), 0, &mut |p| {
                let t = std::fs::metadata(p)?.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
                newest = newest.max(t);
                Ok(())
            });
            (name, m, newest)
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}
fn walk(d: &Path, deep: u32, f: &mut dyn FnMut(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    if deep > 6 {
        return Ok(());
    }
    for e in std::fs::read_dir(d)? {
        let p = e?.path();
        if std::fs::symlink_metadata(&p)?.is_symlink() {
            return Err(std::io::Error::other("link"));
        }
        if p.is_dir() { walk(&p, deep + 1, f)? } else { f(&p)? }
    }
    Ok(())
}

/// Move a freshly unpacked plugin into place. `from` holds plugin.json, directly or one folder down.
pub fn install(from: &Path, plugins: &Path) -> Result<Manifest, String> {
    let root = if from.join("plugin.json").is_file() { from.to_path_buf() } else { std::fs::read_dir(from).ok().into_iter().flatten().flatten().map(|d| d.path()).find(|p| p.join("plugin.json").is_file()).ok_or("There's no plugin.json in that file")? };
    let mut size = 0;
    walk(&root, 0, &mut |p| {
        size += std::fs::metadata(p)?.len();
        Ok(())
    })
    .map_err(|_| "That plugin has links in it, which aren't allowed")?;
    if size > MOST_BYTES {
        return Err("That plugin is over 50 MB".into());
    }
    let m = load(&root)?;
    let to = plugins.join(&m.id);
    let old = plugins.join(format!("{}.old", m.id));
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(plugins).map_err(|e| e.to_string())?;
    if to.exists() {
        std::fs::rename(&to, &old).map_err(|e| format!("Couldn't replace the old version: {e}"))?;
    }
    if let Err(e) = std::fs::rename(&root, &to) {
        let _ = std::fs::rename(&old, &to);
        return Err(format!("Couldn't add it: {e}"));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(m)
}

/// Turns a name into an id: "Death Counter!" becomes "death-counter".
pub fn id_for(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let s: String = s.chars().take(40).collect();
    let s = s.trim_matches('-').to_string();
    if s.len() < 2 { "my-plugin".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orbyte-plug-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    const GOOD: &str = r#"{"api":1,"id":"my-one","name":"My one","version":"1.0.0","panel":"panel.html","main":"main.js","permissions":["scenes"],"hosts":["https://api.example.com"]}"#;

    #[test]
    fn explains_mistakes() {
        assert!(Manifest::read(GOOD).is_ok());
        for (from, to, say) in [("\"api\":1", "\"api\":9", "Update Orbyte"), ("my-one", "My One", "small letters"), ("[\"scenes\"]", "[\"files\"]", "no permission \"files\""), ("https://api.example.com", "https://*", "https://api.example.com"), ("https://api.example.com", "https://a.b; script-src *", "nothing after the name"), ("main.js", "../main.js", "inside the plugin"), ("\"version\"", "\"verson\"", "verson")] {
            let e = Manifest::read(&GOOD.replace(from, to)).unwrap_err();
            assert!(e.contains(say), "{e}");
        }
        assert_eq!((id_for("Death Counter!"), id_for("é")), ("death-counter".into(), "my-plugin".into()));
    }
    #[test]
    fn serves_only_its_own_files() {
        let d = dir("serve");
        let p = d.join("my-one");
        std::fs::create_dir_all(p.join("img")).unwrap();
        std::fs::write(d.join("secret.txt"), "no").unwrap();
        std::fs::write(p.join("plugin.json"), GOOD).unwrap();
        assert!(load(&p).unwrap_err().contains("main.js"));
        for f in ["panel.html", "main.js", "img/a.png"] {
            std::fs::write(p.join(f), f).unwrap();
        }
        let r = serve(&d, "/my-one/img/a.png").unwrap();
        assert_eq!((r.mime, &r.body[..]), ("image/png", &b"img/a.png"[..]));
        assert!(r.policy.contains("connect-src http://plug.localhost/my-one/ https://api.example.com;") && r.policy.ends_with("sandbox allow-scripts"));
        assert!(String::from_utf8(serve(&d, "/my-one/__main").unwrap().body).unwrap().contains("/my-one/main.js"));
        for bad in ["/my-one/../secret.txt", "/my-one/..\\secret.txt", "/my-one/%2e%2e/secret.txt", "/../secret.txt", "/my-one/", "/nope/x", "/my-one/C:/x", "/my-one/.git"] {
            assert!(serve(&d, bad).is_none(), "{bad}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(d.join("secret.txt"), p.join("link.txt")).unwrap();
            assert!(serve(&d, "/my-one/link.txt").is_none());
        }
        assert_eq!(list(&d).len(), 1);
    }
    #[test]
    fn installs_and_replaces() {
        let (a, d) = (dir("from"), dir("to"));
        for v in ["1.0.0", "1.1.0"] {
            let z = a.join("zip").join("inner");
            std::fs::create_dir_all(&z).unwrap();
            std::fs::write(z.join("plugin.json"), GOOD.replace("1.0.0", v)).unwrap();
            std::fs::write(z.join("panel.html"), "").unwrap();
            std::fs::write(z.join("main.js"), "").unwrap();
            assert_eq!(install(&a.join("zip"), &d).unwrap().version, v);
        }
        assert_eq!(list(&d).len(), 1);
        assert!(install(&a, &d).is_err());
    }
}
