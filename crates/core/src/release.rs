//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where releases come from.
pub const REPO: &str = "Kennji-pm/Velvet";
/// The newest release, as GitHub tells it.
pub const LATEST_API: &str = "https://api.github.com/repos/Kennji-pm/Velvet/releases/latest";
/// The file of a release that is the program, for this processor. Older copies know the first name only.
const FILE: &str = if cfg!(target_arch = "aarch64") { "velvet-arm64.exe" } else { "velvet.exe" };
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;
/// The installer may carry a little more than the program alone.
pub const LARGEST_SETUP: u64 = 128 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);
impl Version {
    /// `0.2.0`, also with a `v` in front. A beta has more after that and is not for everybody, so it is none.
    pub fn parse(s: &str) -> Option<Version> {
        let mut n = s.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

/// One file of a release, with what is needed to check it before it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub url: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
}

/// The name of the installer for this processor, if the release carries one.
pub fn setup_name(v: Version) -> String {
    if cfg!(target_arch = "aarch64") {
        format!("Velvet-Setup-arm64-{v}.exe")
    } else {
        format!("Velvet-Setup-{v}.exe")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: Vec<Note>,
    /// Where the program can be fetched.
    pub url: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
    /// The per-user installer, when the release has one that can be checked.
    pub setup: Option<Asset>,
    pub page: String,
}

fn text(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

/// A file that comes from a release of this repository and whose size and SHA-256 are known.
fn asset(a: &Value, largest: u64) -> Option<Asset> {
    let name = text(a, "name");
    let url = text(a, "browser_download_url");
    let sum = text(a, "digest").to_lowercase();
    let sum = sum.strip_prefix("sha256:")?;
    let size = a.get("size")?.as_u64()?;
    let from = format!("https://github.com/{REPO}/releases/download/");
    let ours = url.strip_prefix(&from).is_some_and(|rest| rest.ends_with(&format!("/{name}")) && !rest.contains(".."));
    let whole = sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=largest).contains(&size);
    (ours && whole).then(|| Asset { url, size, sum: sum.into() })
}

/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the program is none.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    if ["draft", "prerelease"].iter().any(|k| v.get(k).and_then(Value::as_bool).unwrap_or(false)) {
        return None;
    }
    let version = Version::parse(&text(&v, "tag_name"))?;
    let assets = v.get("assets")?.as_array()?;
    let binary = assets.iter().find(|a| text(a, "name") == FILE).and_then(|a| asset(a, LARGEST))?;
    let setup = assets.iter().find(|a| text(a, "name") == setup_name(version)).and_then(|a| asset(a, LARGEST_SETUP));
    let page = text(&v, "html_url");
    let ours = page.starts_with(&format!("https://github.com/{REPO}/releases/"));
    ours.then(|| Release { version, notes: notes(&text(&v, "body")), url: binary.url, size: binary.size, sum: binary.sum, setup, page })
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            *t = format!("{t} {}", plain(l));
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v.truncate(60);
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some((b, c)) = rest[a..].find("](").and_then(|b| Some((a + b, a + b + rest[a + b..].find(')')?))) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => Some(News::Failed(f)),
            _ => was.filter(|w| *w < own).map(|_| News::Updated),
        }
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: Version) -> bool {
        let new = Version::parse(&self.told).is_none_or(|t| t < v);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v0.3.0", "draft": false, "prerelease": false, "html_url": "https://github.com/Kennji-pm/Velvet/releases/tag/v0.3.0",
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": FILE, "size": 3000000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": "https://api.github.com/repos/Kennji-pm/Velvet/releases/assets/1",
                "browser_download_url": "https://github.com/Kennji-pm/Velvet/releases/download/v0.3.0/velvet.exe",
            }],
        });
        change(&mut v);
        read(&v.to_string())
    }

    /// The program for the other kind of processor.
    const OTHER: &str = if cfg!(target_arch = "aarch64") { "velvet.exe" } else { "velvet-arm64.exe" };

    #[test]
    fn versions() {
        let v = |s| Version::parse(s);
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size), (Version(0, 3, 0), 3_000_000));
        assert!(r.sum.starts_with("ba7816bf"));
        assert_eq!(r.setup, None);
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }
    #[test]
    fn updates_come_from_this_repository() {
        assert_eq!(REPO, "Kennji-pm/Velvet");
        assert_eq!(LATEST_API, format!("https://api.github.com/repos/{REPO}/releases/latest"));
    }
    fn add_setup(v: &mut Value, change: impl FnOnce(&mut Value)) {
        let name = setup_name(Version(0, 3, 0));
        let mut a = serde_json::json!({
            "name": name,
            "size": 4_500_000,
            "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
            "browser_download_url": format!("https://github.com/{REPO}/releases/download/v0.3.0/{name}"),
        });
        change(&mut a);
        v["assets"].as_array_mut().unwrap().push(a);
    }
    #[test]
    fn a_release_may_carry_an_installer() {
        let r = answer(|v| add_setup(v, |_| {})).unwrap();
        let setup = r.setup.unwrap();
        let name = setup_name(Version(0, 3, 0));
        assert_eq!(setup.size, 4_500_000);
        assert_eq!(setup.sum, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(setup.url, format!("https://github.com/{REPO}/releases/download/v0.3.0/{name}"));
    }
    /// A broken or foreign installer is left out, while the program itself can still be offered.
    #[test]
    fn an_installer_that_cannot_be_checked_is_left_out() {
        let r = answer(|v| add_setup(v, |a| a["digest"] = Value::Null.into())).unwrap();
        assert_eq!(r.setup, None);
        let r = answer(|v| add_setup(v, |a| a["size"] = (LARGEST_SETUP + 1).into())).unwrap();
        assert_eq!(r.setup, None);
        let r = answer(|v| add_setup(v, |a| a["browser_download_url"] = "https://github.com/elsewhere/Velvet/releases/download/v0.3.0/Velvet-Setup-0.3.0.exe".into())).unwrap();
        assert_eq!(r.setup, None);
    }
    #[test]
    fn each_processor_gets_its_own_file() {
        let r = answer(|v| {
            let mut other = v["assets"][0].clone();
            (other["name"], other["size"]) = (OTHER.into(), 1.into());
            v["assets"].as_array_mut().unwrap().insert(0, other);
        });
        assert_eq!(r.unwrap().size, 3_000_000);
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = OTHER.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "https://github.com/Kennji-pm/Velvet-shell/releases/download/v0.3.0/velvet.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/Kennji-pm/Velvet/releases/download/v0.3.0/velvet.exe".into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn told_once() {
        let mut m = Memory::default();
        assert!(m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 3, 0)) && !m.tell(Version(0, 2, 9)) && m.tell(Version(0, 3, 1)));
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        assert_eq!(m.begin(Version(0, 3, 0)), Some(News::Updated));
        assert_eq!(m.begin(Version(0, 3, 0)), None);
        // Back to an old one by hand.
        assert_eq!(m.begin(Version(0, 2, 0)), None);
        m.failed = "0.3.1".into();
        assert_eq!(m.begin(Version(0, 2, 0)), Some(News::Failed("0.3.1".into())));
        assert_eq!(m.begin(Version(0, 2, 0)), None);
    }
}
