//! Save slots, settings, device key, crash log and boot counter. All files live in the app's private folder.
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::PathBuf};
use ytsim_core::{save, State};

pub const SLOTS: usize = 3;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings { pub dev_hash: String, pub theme: usize, pub tip_seen: bool, pub accent: usize, pub amoled: bool, pub anim: bool, pub full_nums: bool, pub autosave: usize, pub auto_update: bool, pub last_slot: usize }
impl Default for Settings { fn default() -> Self { Settings { dev_hash: String::new(), theme: 0, tip_seen: false, accent: 0, amoled: false, anim: true, full_nums: false, autosave: 1, auto_update: true, last_slot: 0 } } }
impl Settings { pub fn autosave_secs(&self) -> u64 { [10, 30, 60][self.autosave.min(2)] } }

#[derive(Clone, PartialEq)]
pub enum Status { Empty, Verified, Recovered, Damaged, Modified(String) }
#[derive(Clone)]
pub struct SlotInfo { pub status: Status, pub meta: Option<save::Meta> }

pub struct Store { pub dir: PathBuf, device: Vec<u8> }

fn sha(parts: &[&[u8]]) -> Vec<u8> { save::derive_key(&parts.concat(), 0).to_vec() }

impl Store {
    pub fn new(dir: PathBuf) -> Store {
        let _ = fs::create_dir_all(&dir);
        let kp = dir.join("device.key");
        let device = fs::read(&kp).ok().filter(|k| k.len() == 32).unwrap_or_else(|| {
            let mut b = [0u8; 32];
            if let Ok(mut f) = fs::File::open("/dev/urandom") { let _ = f.read_exact(&mut b); }
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1).to_le_bytes();
            let k = sha(&[&b, &t, dir.to_string_lossy().as_bytes()]);
            let _ = fs::write(&kp, &k); k
        });
        Store { dir, device }
    }
    fn key(&self, slot: usize) -> [u8; 32] { save::derive_key(&self.device, slot as u8) }
    fn p(&self, slot: usize, ext: &str) -> PathBuf { self.dir.join(format!("slot{slot}.{ext}")) }
    fn hw_read(&self, slot: usize) -> u64 {
        let k = self.key(slot);
        fs::read_to_string(self.p(slot, "hw")).ok().and_then(|t| { let (r, m) = t.trim().split_once(':')?; let rev: u64 = r.parse().ok()?;
            let want = save::derive_key(&k, (rev % 251) as u8).iter().take(8).map(|b| format!("{b:02x}")).collect::<String>(); if want == m { Some(rev) } else { Some(u64::MAX) } }).unwrap_or(0)
    }
    fn hw_write(&self, slot: usize, rev: u64) {
        let m = save::derive_key(&self.key(slot), (rev % 251) as u8).iter().take(8).map(|b| format!("{b:02x}")).collect::<String>();
        let _ = fs::write(self.p(slot, "hw"), format!("{rev}:{m}"));
    }

    fn try_open(&self, slot: usize, ext: &str) -> Result<(save::Meta, State), String> {
        let txt = fs::read_to_string(self.p(slot, ext)).map_err(|_| "missing".to_string())?;
        let (m, s) = save::open(&self.key(slot), &txt).map_err(|e| e.to_string())?;
        let hw = self.hw_read(slot);
        if hw == u64::MAX { return Err("the save marker was edited".into()); }
        if m.rev + 3 < hw { return Err("this is an older copy of the save".into()); }
        Ok((m, s))
    }

    /// Load a slot: the main file first, then the automatic backup. Returns (state, recovered_from_backup).
    pub fn load(&self, slot: usize) -> Result<(State, bool), String> {
        match self.try_open(slot, "sav") {
            Ok((_, s)) => Ok((s, false)),
            Err(e1) => match self.try_open(slot, "bak") {
                Ok((_, s)) => Ok((s, true)),
                Err(e2) => Err(if e1 == "missing" && e2 == "missing" { "Empty".into() } else { format!("{e1}") }),
            },
        }
    }
    pub fn info(&self, slot: usize) -> SlotInfo {
        match self.try_open(slot, "sav") {
            Ok((m, _)) => SlotInfo { status: Status::Verified, meta: Some(m) },
            Err(e) => match self.try_open(slot, "bak") {
                Ok((m, _)) => SlotInfo { status: Status::Recovered, meta: Some(m) },
                Err(_) if e == "missing" => SlotInfo { status: if self.p(slot, "bak").exists() { Status::Damaged } else { Status::Empty }, meta: None },
                Err(e) => SlotInfo { status: if e.contains("modified") || e.contains("older") || e.contains("impossible") { Status::Modified(e) } else { Status::Damaged },
                    meta: fs::read_to_string(self.p(slot, "sav")).ok().and_then(|t| save::peek(&t)) },
            },
        }
    }
    /// Write atomically: temp file, rotate current to .bak, rename. Refuses states that fail validation.
    pub fn save(&self, slot: usize, st: &mut State, now: u64) -> Result<(), String> {
        if slot == 0 || slot > SLOTS { return Err("no slot".into()); }
        save::validate(st).map_err(|e| format!("not saved ({e})"))?;
        st.rev += 1; st.last_real = now;
        let nonce = save::derive_key(&now.to_le_bytes(), (st.rev % 251) as u8).iter().take(8).map(|b| format!("{b:02x}")).collect::<String>();
        let txt = save::seal(&self.key(slot), slot as u8, now, &nonce, st);
        let tmp = self.p(slot, "tmp");
        fs::write(&tmp, &txt).map_err(|e| e.to_string())?;
        // only rotate the current file into the backup if it is itself valid, so a damaged file can never replace a good backup
        if self.p(slot, "sav").exists() && self.try_open(slot, "sav").is_ok() { let _ = fs::copy(self.p(slot, "sav"), self.p(slot, "bak")); }
        fs::rename(&tmp, self.p(slot, "sav")).map_err(|e| e.to_string())?;
        self.hw_write(slot, st.rev); Ok(())
    }
    pub fn delete(&self, slot: usize) { for e in ["sav", "bak", "tmp", "hw"] { let _ = fs::remove_file(self.p(slot, e)); } }

    pub fn settings(&self) -> Settings { fs::read_to_string(self.dir.join("settings.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
    pub fn save_settings(&self, s: &Settings) { let _ = fs::write(self.dir.join("settings.json"), serde_json::to_string(s).unwrap_or_default()); }

    pub fn crash_log(&self) -> String { fs::read_to_string(self.dir.join("crash.log")).unwrap_or_default() }
    pub fn clear_crash_log(&self) { let _ = fs::remove_file(self.dir.join("crash.log")); }
    /// Increment the boot counter and return its previous value (consecutive starts that never reached the "healthy" mark).
    pub fn boot(&self) -> u32 { let p = self.dir.join("boot.cnt"); let n = fs::read_to_string(&p).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0); let _ = fs::write(&p, (n + 1).to_string()); n }
    pub fn healthy(&self) { let _ = fs::write(self.dir.join("boot.cnt"), "0"); }
}

pub fn install_panic_hook(dir: PathBuf) {
    std::panic::set_hook(Box::new(move |info| {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let line = format!("[{t}] {info}\n");
        let p = dir.join("crash.log");
        let mut old = fs::read_to_string(&p).unwrap_or_default();
        if old.len() > 16_000 { old = old[old.len() - 8_000..].to_string(); }
        let _ = fs::write(&p, old + &line);
    }));
}
