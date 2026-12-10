//! Second wave of features ported from the 2.x web game: production options and boosters, presets,
//! quality breakdown, live streams, skills, studio decor, seasons and weekly rival races.
use crate::{data::*, state::*};
use serde::{Deserialize, Serialize};

// ---------- tables ----------
pub const STYLES: [(&str, f64, f64); 4] = [("Talking head", 0., 0.), ("B-roll heavy", 2., 0.2), ("Animated", 3., 0.3), ("Screen recording", 1., 0.)];
pub const SCRIPTS: [(&str, f64); 3] = [("Wing it", 0.), ("Outline", 3.), ("Full script", 6.)];
pub const HOOKS: [(&str, f64); 3] = [("Slow intro", 0.), ("Strong hook", 0.), ("Cold open + hook", 1.)];
pub const EFFORTS: [(&str, f64); 3] = [("Quick", 0.), ("Standard", 6.), ("Polished", 14.)];
pub const BOOSTERS: [(&str, &str); 4] = [("Chapters", "+1.5 quality, adds 1 hour before your next upload"), ("Description and tags", "+0.4 click-through rate, adds 1 hour before your next upload"), ("Pinned comment", "+0.5 quality"), ("End screen", "+10% subscribers from this video")];
pub const SHORT_STYLES: [(&str, f64); 4] = [("Skit", 3.), ("Quick tip", 2.), ("Trend remix", 2.), ("Satisfying loop", 2.)];
pub const SHORT_TEXT: [(&str, f64); 3] = [("No text", 0.), ("Text overlay", 1.), ("Text + jump cuts", 2.)];
pub const SHORT_BOOST: [(&str, &str); 3] = [("Hashtags", "+1 quality"), ("Looping ending", "+1.5 quality, better retention"), ("Reply to a fan comment", "+2 quality")];
/// name, quality bonus, super-chat bonus, subscriber bonus
pub const LIVE_TYPES: [(&str, f64, f64, f64); 5] = [("Just chatting", 0., 0.1, 0.), ("Gameplay", 1., 0., 0.1), ("Q&A", 2., 0.3, 0.), ("IRL", -2., 0.2, 0.05), ("Marathon", -3., 0., 0.15)];
pub const LIVE_BOOST: [(&str, &str, f64); 3] = [("Announce the stream", "+12% starting viewers", 50.), ("Invite a guest", "+20% viewers and more hype", 150.), ("Start with a giveaway", "More hype and subscribers", 200.)];
pub const LIVE_MINUTES: [u32; 4] = [15, 30, 60, 120];
pub const SKILLS: [(&str, &str); 4] = [("Editing", "+0.8 video quality per level"), ("Thumbnails", "+0.1 click-through rate per level"), ("Marketing", "+1.5% views per level"), ("Business", "+2% sponsor pay per level")];
pub const SKILL_MAX: u8 = 10;
pub const DECOR: [(&str, f64, &str); 10] = [("Desk plant", 150., "+0.3 quality on videos"), ("Ring light", 400., "+0.1 click-through rate"), ("Wall posters", 600., "+1% views"), ("Gaming chair", 1200., "+0.5 quality on videos"), ("Neon sign", 2500., "+1.5% views"),
    ("Studio mic", 4000., "+0.8 quality on videos"), ("Trophy shelf", 7500., "+2% sponsor pay"), ("Green screen", 12000., "+0.2 click-through rate"), ("Guest couch", 20000., "+2% views"), ("Golden frame", 50000., "+3% views")];
pub const SEASON_TIERS: [(u32, f64); 4] = [(10, 150.), (25, 400.), (50, 1000.), (100, 3000.)];

// ---------- state pieces ----------
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opts {
    pub mode: usize,            // 0 video, 1 short, 2 live
    pub vfmt: usize,            // 0 Vlog, 1 Tutorial, 2 Gaming
    pub style: usize, pub script: usize, pub hook: usize, pub boost: [bool; 4],
    pub sstyle: usize, pub stext: usize, pub sboost: [bool; 3],
    pub ltype: usize, pub ldur: usize, pub lboost: [bool; 3],
}
impl Default for Opts { fn default() -> Self { Opts { mode: 0, vfmt: 0, style: 0, script: 0, hook: 0, boost: [false; 4], sstyle: 0, stext: 0, sboost: [false; 3], ltype: 0, ldur: 1, lboost: [false; 3] } } }
impl Opts { pub fn video_fmt(&self) -> Fmt { [Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming, Fmt::Podcast, Fmt::Documentary, Fmt::Review, Fmt::Compilation][self.vfmt % 7] } }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Skills { pub lv: [u8; 4], pub xp: u32, pub sp: u32, pub gp: u32 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SeasonState { pub id: String, pub tokens: u32, pub claimed: u8 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Race { pub d0: u32, pub rv: String, pub base: u64, pub tgt: u64 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Live {
    pub el: u32, pub dur: u32, pub tp: usize, pub lt: usize, pub title: String, pub q: f64, pub ccv: f64, pub tg: Option<f64>, pub pk: u32,
    pub views: f64, pub likes: f64, pub subs: f64, pub rev: f64, pub hype: f64, pub vs: f64, pub sf: f64, pub msgs: Vec<(String, String, f64)>, pub cd: [u32; 3], pub guest: bool, pub msg_n: u32,
}

// ---------- skills ----------
pub fn skill_xp(s: &mut State, a: u32) {
    s.skl.xp += a; let t = s.skl.xp / 60;
    if t > s.skl.gp { s.skl.sp += t - s.skl.gp; s.skl.gp = t; s.note("Skill point earned"); }
}
pub fn buy_skill(s: &mut State, i: usize) -> Result<(), String> {
    if i >= 4 { return Err("Unknown skill".into()); }
    if s.skl.lv[i] >= SKILL_MAX { return Err("Already at the top level".into()); }
    if s.skl.sp == 0 { return Err("You need a skill point. Upload videos to earn XP".into()); }
    s.skl.sp -= 1; s.skl.lv[i] += 1; Ok(())
}
pub fn skill(s: &State, i: usize) -> f64 { s.skl.lv[i % 4] as f64 }

// ---------- decor ----------
pub fn buy_decor(s: &mut State, i: usize) -> Result<(), String> {
    if i >= 10 || s.decor[i] { return Err("Already owned".into()); }
    if s.cash < DECOR[i].1 { return Err("Not enough cash".into()); }
    s.cash -= DECOR[i].1; s.decor[i] = true; s.note(format!("Studio decor: {}", DECOR[i].0)); Ok(())
}
/// (quality, ctr, views multiplier, sponsor multiplier)
pub fn decor_bonus(s: &State) -> (f64, f64, f64, f64) {
    let d = &s.decor;
    let q = d[0] as u8 as f64 * 0.3 + d[3] as u8 as f64 * 0.5 + d[5] as u8 as f64 * 0.8;
    let c = d[1] as u8 as f64 * 0.1 + d[7] as u8 as f64 * 0.2;
    let v = 1. + d[2] as u8 as f64 * 0.01 + d[4] as u8 as f64 * 0.015 + d[8] as u8 as f64 * 0.02 + d[9] as u8 as f64 * 0.03;
    (q, c, v, 1. + d[6] as u8 as f64 * 0.02)
}
/// views multiplier from skills and decor, used by vsim
pub fn views_mult(s: &State) -> f64 { (1. + skill(s, 2) * 0.015) * decor_bonus(s).2 }
pub fn sponsor_mult(s: &State) -> f64 { (1. + skill(s, 3) * 0.02) * decor_bonus(s).3 }

// ---------- quality ----------
/// What goes into the expected quality, as (label, points). The last entry is the average luck roll.
pub fn quality_parts(s: &State, mode: usize) -> Vec<(String, f64)> {
    let o = &s.opts; let eq = s.eq(); let mut v: Vec<(String, f64)> = vec![];
    let staff = if s.team.ed { 8. } else { 0. };
    let (skq, dq) = (skill(s, 0) * 0.8, decor_bonus(s).0);
    match mode {
        0 => {
            let f = FORMATS[o.video_fmt().idx()];
            let mut prod = STYLES[o.style % 4].1 + SCRIPTS[o.script % 3].1 + HOOKS[o.hook % 3].1;
            if o.style == 3 && o.vfmt >= 1 { prod += 2.; }
            let b = if o.boost[0] { 1.5 } else { 0. } + if o.boost[2] { 0.5 } else { 0. };
            v.push(("Starting quality".into(), 15.)); v.push(("Equipment".into(), eq * 9.)); v.push(("Format".into(), f.2 / 5.));
            v.push(("Effort".into(), EFFORTS[s.effort.min(2)].1)); v.push(("Production, script and hook".into(), prod));
            v.push(("Boosters".into(), b)); v.push(("Staff".into(), staff)); v.push(("Skills".into(), skq)); v.push(("Studio decor".into(), dq)); v.push(("Bonuses".into(), s.qb)); v.push(("Arcade bonus".into(), s.nq)); v.push(("Burnout".into(), if s.bo > 0 { -10. } else { 0. }));
            v.push(("Average luck".into(), 22.5));
        }
        1 => {
            let b = if o.sboost[0] { 1. } else { 0. } + if o.sboost[1] { 1.5 } else { 0. } + if o.sboost[2] { 2. } else { 0. };
            v.push(("Starting quality".into(), 15.)); v.push(("Equipment".into(), eq * 9.));
            v.push(("Style and text".into(), SHORT_STYLES[o.sstyle % 4].1 + SHORT_TEXT[o.stext % 3].1));
            v.push(("Boosters".into(), b)); v.push(("Staff".into(), staff)); v.push(("Skills".into(), skq)); v.push(("Bonuses".into(), s.qb)); v.push(("Average luck".into(), 25.));
        }
        _ => {
            let boost = if o.lboost[1] { 1. } else { 0. };
            v.push(("Starting quality".into(), 25.)); v.push(("Equipment".into(), eq * 7.)); v.push(("Stream type".into(), LIVE_TYPES[o.ltype % 5].1 + boost)); v.push(("Average luck".into(), 17.5));
        }
    }
    v
}
pub fn expected_quality_mode(s: &State, mode: usize) -> f64 { quality_parts(s, mode).iter().map(|p| p.1).sum::<f64>().clamp(0., 100.) }
/// Sum of all parts except the average-luck entry (the roll replaces it).
pub fn quality_base(s: &State, mode: usize) -> f64 { let p = quality_parts(s, mode); p[..p.len() - 1].iter().map(|x| x.1).sum() }
/// extra click-through rate from boosters, skills and decor
pub fn ctr_bonus(s: &State) -> f64 { skill(s, 1) * 0.1 + decor_bonus(s).1 + if s.opts.boost[1] { 0.4 } else { 0. } }

pub fn preset(s: &mut State, i: usize) {
    let o = &mut s.opts;
    match i { 0 => { s.effort = 0; o.style = 0; o.script = 0; o.hook = 0; o.boost = [false; 4]; }
        1 => { s.effort = 1; o.style = 1; o.script = 1; o.hook = 1; o.boost = [true, false, true, false]; }
        _ => { s.effort = 2; o.style = 2; o.script = 2; o.hook = 2; o.boost = [true; 4]; } }
}

// ---------- live streams ----------
const NAMES_A: [&str; 16] = ["Swift","Lucky","Silent","Cosmic","Pixel","Turbo","Frosty","Mighty","Sleepy","Crispy","Neon","Shadow","Golden","Rapid","Fuzzy","Wild"];
const NAMES_B: [&str; 16] = ["Falcon","Toast","Panda","Wizard","Noodle","Goblin","Otter","Waffle","Dragon","Pickle","Rocket","Muffin","Viking","Koala","Banana","Raven"];
const CHAT: [&str; 18] = ["LETS GOOO","first time here, loving it","this is so chill","can you do a giveaway?","hi from Canada","chat is moving fast","W streamer","how are you so good at this","subbed!","this part is so funny","the audio is perfect","clip it!","pls notice me","new here, what did I miss?","best stream today","LOL","wait what?","your setup is clean"];

pub fn live_cooldown(s: &State) -> u32 { s.last_live.map_or(0, |l| 24u32.saturating_sub(s.t.saturating_sub(l))) }

pub fn start_live(s: &mut State, tp: usize, title: &str) -> Result<(), String> {
    if s.live.is_some() { return Err("You are already live".into()); }
    if s.subs < 50 { return Err("Live unlocks at 50 subscribers".into()); }
    let cd = live_cooldown(s); if cd > 0 { return Err(format!("You can go live again in {cd} hours")); }
    let o = s.opts.clone();
    let cost: f64 = (0..3).filter(|i| o.lboost[*i]).map(|i| LIVE_BOOST[i].2).sum();
    if s.cash < cost { return Err("Not enough cash for the boosters".into()); }
    s.cash -= cost;
    let q = (quality_base(s, 2) + s.rng.r(0., 35.) - 25. + 25. - 0.).min(100.).max(1.); // base already holds the 25
    let mut ccv = (3. + s.subs as f64 * 0.01).floor();
    if o.lboost[0] { ccv *= 1.12; } if o.lboost[1] { ccv *= 1.2; }
    let hype = 1. + if o.lboost[1] { 0.1 } else { 0. } + if o.lboost[2] { 0.15 } else { 0. };
    let title = if title.trim().is_empty() { format!("LIVE: {} with chat", TOPICS[tp % 12]) } else { title.trim().chars().take(60).collect() };
    let mut l = Live { el: 0, dur: LIVE_MINUTES[o.ldur % 4] * 60, tp, lt: o.ltype % 5, title, q, ccv: ccv.max(1.), tg: None, pk: 0, views: 0., likes: 0., subs: 0., rev: 0., hype, vs: 0., sf: 0., msgs: vec![], cd: [0; 3], guest: o.lboost[1], msg_n: 0 };
    if o.lboost[2] { l.subs += (s.subs as f64 * 0.003).ceil(); s.subs += (s.subs as f64 * 0.003).ceil() as u64; }
    s.live = Some(l); s.note("You went live"); Ok(())
}

/// One second of a live stream. Returns false when the stream has just ended.
pub fn live_tick(s: &mut State) -> bool {
    let Some(mut l) = s.live.take() else { return false };
    l.el += 1;
    let subs = s.subs as f64;
    let tg = (4. + subs.powf(0.85) * 0.17 * (1. + (subs / 50_000.).log10().clamp(0., 2.5))) * (l.q / 50.).powf(1.3) * l.hype * (1. + (l.el as f64 / 40.).sin() * 0.03)
        * if l.el < 300 { 1. } else { (1. - (l.el as f64 - 300.) / 2000.).max(0.4) };
    l.tg = Some(match l.tg { None => tg, Some(p) => p + (tg - p) * 0.03 });
    let gp = l.tg.unwrap() - l.ccv;
    let pull = gp.signum() * (gp.abs() * 0.05).min((l.ccv * 0.0008).max(1.).max(gp.abs() * 0.01));
    let jit = (s.rng.r(-1., 1.) * (l.ccv * 0.0003).clamp(1., 20.)).round();
    l.ccv = (l.ccv + pull + jit).round().max(1.);
    l.pk = l.pk.max(l.ccv as u32); l.vs += l.ccv;
    let lt = LIVE_TYPES[l.lt];
    l.views += l.ccv / 90.; l.likes += l.ccv / 90. * 0.05;
    l.sf += l.ccv * 0.00035 * (1. + l.q / 100.) * (1. + lt.3 * 4.) * if l.guest { 1.2 } else { 1. };
    let ns = l.sf.floor(); if ns > 0. { l.sf -= ns; l.subs += ns; s.subs += ns as u64; }
    if s.mon && s.rng.u() < l.ccv * 0.00005 * (1. + lt.2 * 3.) {
        let a = (s.rng.r(1., 6.) * if s.rng.u() < 0.1 { 5. } else { 1. }).round() * sponsor_mult(s);
        l.rev += a; s.supers += a; s.cash += a; s.total_earned += a;
        l.msgs.push((format!("${:.0}", a), "Super Chat".to_string(), a));
    }
    if s.rng.u() < (0.12 + l.ccv / 250.).min(0.9) {
        let u = format!("{}{}", NAMES_A[(s.rng.u() * 16.) as usize % 16], NAMES_B[(s.rng.u() * 16.) as usize % 16]);
        l.msgs.push((u, CHAT[(s.rng.u() * 18.) as usize % 18].into(), 0.)); l.msg_n += 1;
    }
    if l.msgs.len() > 40 { l.msgs.remove(0); }
    for c in l.cd.iter_mut() { *c = c.saturating_sub(1); }
    let done = l.el >= l.dur;
    s.live = Some(l);
    if done { end_live(s); return false; }
    true
}

/// Interactions during a stream: 0 say hi, 1 shout-out, 2 thank chat. Each has a cooldown in seconds.
pub fn live_act(s: &mut State, k: usize) -> Result<(), String> {
    let Some(l) = s.live.as_mut() else { return Err("You are not live".into()) };
    let k = k.min(2); if l.cd[k] > 0 { return Err(format!("Wait {} seconds", l.cd[k])); }
    l.cd[k] = [20, 45, 30][k];
    match k { 0 => l.hype += 0.04, 1 => { l.hype += 0.08; l.sf += 1.5; } _ => { l.hype += 0.05; l.ccv += 1.; } }
    l.hype = l.hype.min(2.0); Ok(())
}

pub fn end_live(s: &mut State) {
    let Some(l) = s.live.take() else { return };
    let id = s.next_id; s.next_id += 1;
    let cb = (3. + l.q / 100. * 7. * 10.).round() / 10.;
    let v = Video { id, t: s.t, title: l.title.clone(), topic: l.tp, len: ((l.el as f64 / 2.).round()).clamp(5., 720.), q: l.q, ctr: cb, ads: s.mon, cd: 24, fmt: Fmt::Vlog,
        views: l.views as u64, likes: l.likes, sg: l.subs, rv: l.rev, hr: l.views * 0.2, live: true, pk: l.pk, ..Default::default() };
    s.views += v.views; s.vids.insert(0, v);
    s.last_live = Some(s.t);
    skill_xp(s, 15);
    let avg = if l.el > 0 { l.vs / l.el as f64 } else { l.ccv };
    s.note(format!("Stream ended: peak {} viewers (average {:.0}), +{} subs{}", l.pk, avg, l.subs as u64, if l.rev > 0. { format!(", ${:.0} in Supers", l.rev) } else { String::new() }));
}

// ---------- seasons ----------
/// Seasonal event for a calendar month. Returns (id, name, token name).
pub fn season_of(month: u32, year: i32) -> (String, &'static str, &'static str) {
    match month {
        12 | 1 => (format!("w{}", if month == 1 { year - 1 } else { year }), "Winter Festival", "snowflakes"),
        10 => (format!("h{year}"), "Spooky Season", "pumpkins"),
        6..=8 => (format!("s{year}"), "Summer Fest", "sunshines"),
        2 => (format!("l{year}"), "Creator Love Week", "hearts"),
        m => (format!("m{year}-{m}"), "Monthly Challenge", "stars"),
    }
}
pub fn season_sync(s: &mut State, month: u32, year: i32) { let id = season_of(month, year).0; if s.season.id != id { s.season = SeasonState { id, tokens: 0, claimed: 0 }; } }
pub fn season_claim(s: &mut State, i: usize) -> Result<f64, String> {
    let Some(t) = SEASON_TIERS.get(i) else { return Err("Unknown reward".into()) };
    if s.season.claimed & (1 << i) != 0 { return Err("Already claimed".into()) }
    if s.season.tokens < t.0 { return Err("Not enough tokens yet".into()) }
    s.season.claimed |= 1 << i; s.cash += t.1; s.total_earned += t.1; Ok(t.1)
}

// ---------- weekly rival races ----------
pub fn race_daily(s: &mut State) {
    let d = s.t / 24;
    if let Some(c) = s.race.clone() { if d >= c.d0 + 7 {
        let gain = s.subs.saturating_sub(c.base); s.race_n += 1;
        if gain >= c.tgt { s.race_w += 1; let cash = (200. + s.subs as f64 * 0.01).round(); s.cash += cash; s.total_earned += cash; s.pp += 1;
            s.note(format!("You won the race against {}: +{} subscribers. Reward ${:.0} and 1 prestige point.", c.rv, gain, cash)); }
        else { s.note(format!("You lost the race against {} ({} of {} subscribers).", c.rv, gain, c.tgt)); }
        s.race = None; } }
    if s.race.is_none() && !s.vids.is_empty() {
        let pool: Vec<String> = s.rivals.iter().map(|r| r.0.clone()).collect();
        let rv = if pool.is_empty() { "PixelPete".to_string() } else { pool[(s.rng.u() * pool.len() as f64) as usize % pool.len()].clone() };
        let tgt = ((s.subs as f64 * s.rng.r(0.025, 0.075)).round() as u64).max(20);
        s.race = Some(Race { d0: d, rv, base: s.subs, tgt });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;
    #[test] fn dev_menu() {
        let mut s = State::new(3); for _ in 0..24 { sim::tick(&mut s); }
        assert!(crate::dev::run(&mut s, "addcash 5k").contains("5000"));
        assert!(crate::dev::run(&mut s, "gear 3").contains("3")); assert!(crate::dev::run(&mut s, "nonsense").starts_with("Unknown"));
        assert!(crate::dev::run(&mut s, "repeat 3 addsubs 2k").contains("ran 3")); assert!(s.subs >= 6000);
        assert!(s.cheats > 0 && crate::save::validate(&s).is_ok());
    }
    #[test] fn live_skills_decor_season_race() {
        let mut s = State::new(11); s.cash = 5000.; s.total_earned = 5000.;
        for d in 0..60u32 { if d % 2 == 0 { let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0); } for _ in 0..24 { sim::tick(&mut s); } }
        assert!(s.skl.sp > 0 || s.skl.xp >= 60 || s.skl.gp > 0, "xp {}", s.skl.xp);
        s.skl.sp = 2; buy_skill(&mut s, 0).unwrap(); assert_eq!(s.skl.lv[0], 1);
        buy_decor(&mut s, 0).unwrap(); assert!(s.decor[0]);
        season_sync(&mut s, 12, 2026); assert!(s.season.tokens == 0 || s.season.id == "w2026");
        s.season.tokens = 30; assert!(season_claim(&mut s, 1).is_ok()); assert!(season_claim(&mut s, 1).is_err());
        assert!(s.race.is_some() || s.vids.is_empty());
        s.subs = s.subs.max(60); s.opts.lboost = [true, false, false]; s.opts.ldur = 0;
        start_live(&mut s, 1, "test").unwrap();
        let mut secs = 0; while live_tick(&mut s) { secs += 1; if secs > 2000 { break; } }
        assert!(s.vids[0].live); println!("live: secs={} peak={} subs={}", secs, s.vids[0].pk, s.subs);
        assert!(start_live(&mut s, 1, "x").is_err()); // cooldown
        let q = expected_quality_mode(&s, 0); assert!(q > 0. && q <= 100.);
        assert!(crate::save::validate(&s).is_ok(), "{:?}", crate::save::validate(&s));
    }
}

// ---------- arcade: Edit Rush and Creator Quiz ----------
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Arcade { pub day: u32, pub rush: u8, pub quiz: u8, pub rw: u32, pub qw: u32 }
pub const ARCADE_DAILY: u8 = 3;
pub fn arcade_day(s: &mut State) { let d = s.t / 24; if s.arc.day != d { s.arc.day = d; s.arc.rush = 0; s.arc.quiz = 0; } }
pub fn rush_left(s: &State) -> u8 { if s.arc.day != s.t / 24 { ARCADE_DAILY } else { ARCADE_DAILY.saturating_sub(s.arc.rush) } }
pub fn quiz_left(s: &State) -> u8 { if s.arc.day != s.t / 24 { ARCADE_DAILY } else { ARCADE_DAILY.saturating_sub(s.arc.quiz) } }
/// Finish an Edit Rush round. `acc` is the accuracy (0..1) of each of the five cuts. Boosts your next video by up to +8 quality.
pub fn rush_finish(s: &mut State, acc: &[f64; 5]) -> Result<String, String> {
    arcade_day(s); if s.arc.rush >= ARCADE_DAILY { return Err("No Edit Rush plays left today".into()); }
    s.arc.rush += 1; let avg = acc.iter().sum::<f64>() / 5.; let bonus = (avg * 8.).round();
    s.nq = s.nq.max(bonus).min(8.); skill_xp(s, 4);
    let perfect = acc.iter().all(|a| *a >= 0.8); if perfect { s.arc.rw += 1; }
    Ok(format!("{}Your next video gets +{} quality.", if perfect { "Perfect cut! " } else { "" }, bonus as u32))
}
pub fn quiz_finish(s: &mut State, correct: u8) -> Result<String, String> {
    arcade_day(s); if s.arc.quiz >= ARCADE_DAILY { return Err("No quiz plays left today".into()); }
    s.arc.quiz += 1; let c = correct.min(5) as f64; let cash = c * 20. + if correct >= 5 { 60. } else { 0. };
    s.cash += cash; s.total_earned += cash; skill_xp(s, correct as u32 * 3); if correct >= 5 { s.arc.qw += 1; }
    Ok(format!("{correct} of 5 right. You earned ${cash:.0} and {} skill XP.", correct as u32 * 3))
}
pub const QUIZ: [(&str, [&str; 4], usize); 20] = [
    ("What does CTR stand for?", ["Click-through rate", "Channel traffic ratio", "Content transfer rate", "Clip tracking record"], 0),
    ("What is a thumbnail?", ["The preview image of a video", "A comment filter", "A kind of ad", "A playlist"], 0),
    ("Which makes viewers more likely to keep watching?", ["A strong opening", "A very long intro", "A silent first minute", "A blurry video"], 0),
    ("What is watch time?", ["Total time people spend watching", "How long a video is", "The upload time", "The number of likes"], 0),
    ("Which usually helps a new channel grow the most?", ["Uploading regularly", "Deleting old videos", "Never using titles", "Uploading once a year"], 0),
    ("What are chapters in a video?", ["Labelled sections you can jump to", "A paid feature", "A type of Short", "Background music"], 0),
    ("What is a collab?", ["Making content together with another creator", "A copyright claim", "A monthly payment", "A kind of thumbnail"], 0),
    ("What is a Short?", ["A very short vertical video", "A short comment", "A one-line title", "A small ad"], 0),
    ("What does monetization let you do?", ["Earn money from your videos", "Delete comments faster", "Upload longer titles", "Hide your subscriber count"], 0),
    ("What is a subscriber?", ["Someone who follows your channel", "A paid sponsor", "A video editor", "A comment bot"], 0),
    ("Why do creators add tags and descriptions?", ["To help people find the video", "To make the video louder", "To lower the quality", "To hide the video"], 0),
    ("What is a live stream?", ["Broadcasting in real time with chat", "A deleted video", "An old upload", "A thumbnail test"], 0),
    ("What are Super Chats?", ["Paid messages highlighted in live chat", "Private messages", "Spam filters", "Video chapters"], 0),
    ("What is a sponsorship?", ["A brand pays you to feature a product", "A free subscriber boost", "A policy strike", "A new camera"], 0),
    ("Which is a good habit before uploading?", ["Check the title and thumbnail", "Skip editing", "Use a random title", "Delete the audio"], 0),
    ("What does the algorithm do?", ["Decides which videos to suggest to people", "Edits your videos", "Pays your bills", "Writes your titles"], 0),
    ("What is burnout?", ["Being exhausted from too much work", "A kind of ad", "A video format", "A sponsor deal"], 0),
    ("What does quality affect in this game?", ["How viewers react to your video", "Only your balance", "Nothing", "Only the thumbnail color"], 0),
    ("What is an end screen?", ["Suggestions shown at the end of a video", "The first scene", "A comment", "An intro"], 0),
    ("What helps when your viewers ask questions in comments?", ["Replying to them", "Turning the video off", "Changing the title daily", "Ignoring everything"], 0),
];
