//! In-app updater. Same flow as the old Capacitor app (feed JSON, dialog, banner) plus
//! checksum check, retries, download size, and a separate feed branch for the Rust build.
use crate::bridge;

pub const FEED: &str = "https://raw.githubusercontent.com/Fluffytigerclaw/youtube-sim-updates/rust/";

#[derive(Clone, Default)]
pub struct Info { pub code: i32, pub name: String, pub url: String, pub sha: String, pub notes: String, pub log: String }

#[derive(Clone, Copy, PartialEq)]
pub enum Phase { Idle, Checking, Available, Downloading, Ready }

pub struct Updater {
    pub phase: Phase, pub info: Option<Info>, pub dismissed: i32, pub manual: bool,
    pub msg: String, pub frac: f32, pub dialog: bool, pub show_log: bool, pub last_check: u64, pub installing: bool,
}
impl Updater {
    pub fn new() -> Self { Updater { phase: Phase::Idle, info: None, dismissed: 0, manual: false, msg: String::new(), frac: 0., dialog: false, show_log: false, last_check: 0, installing: false } }

    pub fn check(&mut self, manual: bool, now: u64) {
        if !bridge::available() { if manual { self.msg = "Updates are only available in the Android app".into(); } return; }
        if matches!(self.phase, Phase::Checking | Phase::Downloading) { return; }
        self.manual = manual; self.last_check = now; self.phase = Phase::Checking;
        if manual { self.msg = "Checking for updates...".into(); }
        bridge::fetch_start(&format!("{FEED}latest.json?t={now}"));
    }

    /// Call every ~400 ms. Returns true when the UI needs a refresh.
    pub fn poll(&mut self, live: bool) -> bool {
        match self.phase {
            Phase::Checking => {
                let Some(body) = bridge::fetched() else { return false };
                self.phase = Phase::Idle;
                if body == "ERR" { if self.manual { self.msg = "Could not check for updates".into(); } return true; }
                match parse(&body) {
                    Some(i) if i.code > bridge::version_code() => {
                        let show = self.manual || (i.code > self.dismissed && !live);
                        self.msg.clear(); self.dialog = show; self.info = Some(i); self.phase = Phase::Available;
                    }
                    Some(_) => { self.info = None; if self.manual { self.msg = "You have the latest version".into(); } }
                    None => { if self.manual { self.msg = "The update feed looks broken".into(); } }
                }
                true
            }
            Phase::Downloading => {
                let p = bridge::progress();
                match p {
                    -2 => { self.phase = Phase::Available; self.msg = format!("Update failed: {}. Tap Retry.", bridge::error()); }
                    101 => { self.phase = Phase::Ready; self.frac = 1.; self.msg = "Almost done. Tap Install on the next screen.".into(); self.installing = true; bridge::install(); }
                    100 => { self.msg = "Checking the download...".into(); self.frac = 1.; }
                    p if p >= 0 => {
                        let (d, t) = bridge::done_total(); self.frac = p as f32 / 100.;
                        self.msg = format!("Downloading {p}%  ({:.1} of {:.1} MB)", d as f64 / 1e6, t as f64 / 1e6);
                    }
                    _ => {}
                }
                true
            }
            _ => false,
        }
    }

    pub fn start(&mut self) {
        let Some(i) = self.info.clone() else { return };
        if self.phase == Phase::Ready { bridge::install(); return; }
        if !bridge::can_install() {
            self.msg = "Turn on Allow from this source for YouTube Sim, then come back and tap Update again.".into();
            bridge::open_settings(); return;
        }
        self.phase = Phase::Downloading; self.frac = 0.; self.msg = "Starting download...".into();
        bridge::download_start(&i.url, &i.sha);
    }
    pub fn later(&mut self) { if let Some(i) = &self.info { self.dismissed = i.code; } self.dialog = false; self.msg.clear(); }
    pub fn banner(&self) -> bool { self.info.is_some() && !self.dialog }
    pub fn busy(&self) -> bool { self.phase == Phase::Downloading }
    pub fn button(&self) -> &'static str { match self.phase { Phase::Ready => "Install", Phase::Downloading => "Downloading...", _ => if self.msg.starts_with("Update failed") { "Retry" } else { "Update" } } }
}

fn parse(body: &str) -> Option<Info> {
    let j: serde_json::Value = serde_json::from_str(body).ok()?;
    let mut log = String::new();
    let entries: Vec<&serde_json::Value> = match &j["changelog"] { serde_json::Value::Array(a) => a.iter().collect(), o @ serde_json::Value::Object(_) => vec![o], _ => vec![] };
    for e in entries {
        log += &format!("{} - {} ({})\n", e["v"].as_str().unwrap_or(""), e["t"].as_str().unwrap_or(""), e["d"].as_str().unwrap_or(""));
        for it in e["items"].as_array().into_iter().flatten() { log += &format!("  • {}\n", it.as_str().unwrap_or("")); }
        log += "\n";
    }
    Some(Info {
        code: j["versionCode"].as_i64()? as i32, name: j["versionName"].as_str().unwrap_or("").into(),
        url: j["url"].as_str()?.into(), sha: j["sha256"].as_str().unwrap_or("").into(),
        notes: j["notes"].as_str().unwrap_or("").trim().into(), log,
    })
}
