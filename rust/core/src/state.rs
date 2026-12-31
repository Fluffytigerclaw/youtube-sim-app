use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Fmt { Short, Vlog, Tutorial, Gaming, Podcast, Documentary, Review, Compilation }
impl Default for Fmt { fn default() -> Self { Fmt::Vlog } }
impl Fmt {
    pub fn idx(self) -> usize { self as usize }
    pub fn is_short(self) -> bool { self == Fmt::Short }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Video {
    pub id: u32, pub t: u32, pub title: String, pub topic: usize, pub len: f64, pub q: f64, pub ctr: f64,
    pub viral: bool, pub ads: bool, pub cd: u32, pub sc: bool, pub vb: u32,
    pub p: Option<f64>, pub views: u64, pub likes: f64, pub acc: f64, pub imp: f64,
    pub tsub: f64, pub tbr: f64, pub tsr: f64, pub hr: f64, pub sg: f64, pub sl: f64, pub rv: f64,
    pub fmt: Fmt,
    #[serde(default)] pub flag: bool, #[serde(default)] pub live: bool, #[serde(default)] pub pk: u32, #[serde(default)] pub es: bool, #[serde(default)] pub lp: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ev { pub id: u32, pub k: u8, pub x: String, pub g: f64, pub t: u32, pub s: u8, #[serde(default)] pub id2: String, #[serde(default)] pub ch: Vec<String> } // k: 0 collab, 1 sponsor, 2 drama. s: 0 pending, 1 yes, 2 no

/// Money realism: held ad payouts and policy strikes
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Realism { pub pay: bool, pub pend: f64, pub paid: f64, pub last: f64, pub strikes: Vec<u32>, pub pause: u32, pub pv: Vec<u32>, pub st: bool, pub tot: u32 }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Post { pub t: u32, pub x: String, pub l: u32 }
fn yes() -> bool { true }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Reply { pub x: String, pub you: bool, pub liked: bool }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Comment { pub id: u32, pub v: u32, pub u: String, pub x: String, pub lc: u32, pub t: u32, pub r: bool, pub lk: bool, pub sp: f64, pub rep: Vec<Reply> }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Team { pub ed: bool, pub ta: bool, pub cm: bool, pub ag: bool }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub subs: u64, pub views: u64, pub hours: f64, pub hrs_l: f64, pub cash: f64, pub t: u32,
    pub vids: Vec<Video>, #[serde(deserialize_with = "de_levels")] pub up: [u32; 6], pub mon: bool, pub applied_at: u32, pub eligible: bool,
    pub ms: usize, pub mom: f64, pub sf: f64, pub lf: f64, pub hist: Vec<u64>,
    pub ch: String, pub team: Team, pub qb: f64, pub effort: usize,
    pub notes: Vec<(u32, String)>, pub rng: Rng, pub next_id: u32,
    #[serde(default)] pub trend: Option<(usize, u32)>,      // (topic, until)
    #[serde(default)] pub alg: Option<(f64, u32)>,          // (multiplier, until)
    #[serde(default)] pub rb: u32,                          // views bonus until (daily goals / login)
    #[serde(default)] pub honors: Vec<String>,
    #[serde(default)] pub goal_day: u32, #[serde(default)] pub goal_up0: usize, #[serde(default)] pub goal_s0: u64, #[serde(default)] pub goal_v0: u64,
    #[serde(default)] pub goal_done: bool,
    #[serde(default)] pub login_day: u64, #[serde(default)] pub streak: u32,
    #[serde(default)] pub rivals: Vec<(String, f64, f64)>,  // name, subs, growth
    #[serde(default)] pub last_real: u64,                   // unix secs at last save
    #[serde(default)] pub rate: usize,                      // time scale index
    #[serde(default)] pub total_earned: f64,
    #[serde(default)] pub opts: crate::extra::Opts,
    #[serde(default)] pub skl: crate::extra::Skills,
    #[serde(default)] pub decor: [bool; 10],
    #[serde(default)] pub season: crate::extra::SeasonState,
    #[serde(default)] pub race: Option<crate::extra::Race>,
    #[serde(default)] pub race_w: u32, #[serde(default)] pub race_n: u32, #[serde(default)] pub pp: u32,
    #[serde(default)] pub live: Option<crate::extra::Live>,
    #[serde(default)] pub last_live: Option<u32>,
    #[serde(default)] pub supers: f64,
    #[serde(default)] pub handle: String, #[serde(default)] pub desc: String, #[serde(default)] pub banner: usize, #[serde(default)] pub seen_t: u32,
    #[serde(default)] pub ev: Vec<Ev>, #[serde(default)] pub eid: u32,
    #[serde(default)] pub tut_done: u8, #[serde(default)] pub tut_on: bool, #[serde(default)] pub tut_ch: u8,
    #[serde(default)] pub cheats: u32, #[serde(default)] pub god: f64, #[serde(default)] pub inf: bool,
    #[serde(default)] pub best_streak: u32, #[serde(default)] pub play_days: u32, #[serde(default)] pub dcn: u32, #[serde(default)] pub title: String,
    #[serde(default)] pub bo: u8, #[serde(default)] pub nq: f64, #[serde(default)] pub arc: crate::extra::Arcade, #[serde(default)] pub pp_tot: u32,
    #[serde(default)] pub cm: Vec<Comment>, #[serde(default)] pub cid: u32, #[serde(default)] pub rp: u32,
    #[serde(default = "yes")] pub memb: bool, #[serde(default = "yes")] pub sup: bool, #[serde(default = "yes")] pub auto_ads: bool,
    #[serde(default)] pub posts: Vec<Post>, #[serde(default)] pub last_post: Option<u32>,
    #[serde(default)] pub rl: Realism,
    #[serde(default)] pub rev: u64,                         // save counter, only ever goes up
    #[serde(default)] pub play_secs: u64,
}
impl State {
    pub fn new(seed: u64) -> Self {
        State { subs: 0, views: 0, hours: 0., hrs_l: 0., cash: 0., t: 0, vids: vec![], up: [0; 6], mon: false,
            applied_at: 0, eligible: false, ms: 0, mom: 1., sf: 0., lf: 0., hist: vec![], ch: "My Channel".into(),
            team: Team::default(), qb: 0., effort: 1, notes: vec![], rng: Rng::new(seed), next_id: 1,
            trend: None, alg: None, rb: 0, honors: vec![], goal_day: u32::MAX, goal_up0: 0, goal_s0: 0, goal_v0: 0, goal_done: false,
            login_day: 0, streak: 0, rivals: vec![], last_real: 0, rate: 0, total_earned: 0., rev: 0, play_secs: 0,
            best_streak: 0, play_days: 0, dcn: 0, title: String::new(), bo: 0, nq: 0., arc: Default::default(), pp_tot: 0, rl: Realism { pay: true, st: true, ..Default::default() }, memb: true, sup: true, auto_ads: true, posts: vec![], last_post: None, cm: vec![], cid: 0, rp: 0, cheats: 0, god: 0., inf: false, ev: vec![], eid: 0, tut_done: 0, tut_on: true, tut_ch: 0, handle: String::new(), desc: String::new(), banner: 0, seen_t: 0, opts: Default::default(), skl: Default::default(), decor: [false; 10], season: Default::default(), race: None, race_w: 0, race_n: 0, pp: 0,
            live: None, last_live: None, supers: 0. }
    }
    /// equipment level = number of owned upgrades
    pub fn eq(&self) -> f64 { self.up.iter().sum::<u32>() as f64 }
    pub fn note(&mut self, s: impl Into<String>) { self.notes.insert(0, (self.t, s.into())); self.notes.truncate(30); }
    pub fn to_json(&self) -> String { serde_json::to_string(self).unwrap_or_default() }
    pub fn from_json(s: &str) -> Option<State> { serde_json::from_str(s).ok() }
}

/// Equipment used to be owned/not owned (bool); it is now a level. Accept both when loading.
fn de_levels<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[u32; 6], D::Error> {
    let v: Vec<serde_json::Value> = Deserialize::deserialize(d)?;
    let mut o = [0u32; 6];
    for (i, x) in v.iter().take(6).enumerate() { o[i] = match x { serde_json::Value::Bool(b) => *b as u32, serde_json::Value::Number(n) => n.as_u64().unwrap_or(0) as u32, _ => 0 }; }
    Ok(o)
}
