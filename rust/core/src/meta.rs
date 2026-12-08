//! Systems on top of the core sim: events, daily goals, honors, rivals, team, login streak, offline progress.
use crate::{data::*, state::State};

pub const HIRES: [(&str, f64, &str); 4] = [
    ("Editor", 600., "+8 video quality"), ("Thumbnail artist", 500., "+0.8 click-through rate"),
    ("Community manager", 400., "Fewer subscribers drift away"), ("Agent", 900., "More events and deals"),
];
/// real seconds per game hour for each speed setting (Real, Fast, Faster, Turbo)
pub const RATES: [(&str, f64); 4] = [("Real time", 3600.), ("1 min/hr", 60.), ("10 s/hr", 10.), ("1 s/hr", 1.)];

pub fn hire(s: &mut State, i: usize) -> Result<(), String> {
    if i >= 4 { return Err("Unknown role".into()); }
    let have = [s.team.ed, s.team.ta, s.team.cm, s.team.ag][i];
    if have { return Err("Already hired".into()); }
    if s.cash < HIRES[i].1 { return Err("Not enough cash".into()); }
    s.cash -= HIRES[i].1;
    match i { 0 => s.team.ed = true, 1 => s.team.ta = true, 2 => s.team.cm = true, _ => s.team.ag = true }
    s.note(format!("Hired: {}", HIRES[i].0)); Ok(())
}
pub fn team_count(s: &State) -> usize { [s.team.ed, s.team.ta, s.team.cm, s.team.ag].iter().filter(|b| **b).count() }

/// Honors: (id, name, hint, test)
pub type Honor = (&'static str, &'static str, &'static str, fn(&State) -> bool);
pub const HONORS: &[Honor] = &[
    ("first_upload", "First upload", "Upload a video", |s| !s.vids.is_empty()),
    ("subs10", "Ten fans", "Reach 10 subscribers", |s| s.subs >= 10),
    ("subs100", "Creator Award", "Reach 100 subscribers", |s| s.subs >= 100),
    ("subs1k", "Rising star", "Reach 1,000 subscribers", |s| s.subs >= 1_000),
    ("subs10k", "Silver Play Button", "Reach 10,000 subscribers", |s| s.subs >= 10_000),
    ("subs100k", "Gold Play Button", "Reach 100,000 subscribers", |s| s.subs >= 100_000),
    ("subs1m", "Diamond Play Button", "Reach 1,000,000 subscribers", |s| s.subs >= 1_000_000),
    ("views1k", "First thousand", "1,000 total views", |s| s.views >= 1_000),
    ("views100k", "Going places", "100,000 total views", |s| s.views >= 100_000),
    ("views1m", "Million views", "1,000,000 total views", |s| s.views >= 1_000_000),
    ("viral", "It went viral", "Have a viral video", |s| s.vids.iter().any(|v| v.viral)),
    ("mon", "Monetized", "Get monetization approved", |s| s.mon),
    ("cash1k", "Four figures", "Earn $1,000 in total", |s| s.total_earned >= 1_000.),
    ("cash100k", "Six figures", "Earn $100,000 in total", |s| s.total_earned >= 100_000.),
    ("gear", "Fully equipped", "Own all equipment", |s| s.up.iter().all(|b| *b)),
    ("team", "Dream team", "Hire your whole team", |s| team_count(s) == 4),
    ("lib25", "Back catalog", "Have 25 videos", |s| s.vids.len() >= 25),
    ("lib100", "Prolific", "Have 100 videos", |s| s.vids.len() >= 100),
    ("hit", "Banger", "A video with 50,000 views", |s| s.vids.iter().any(|v| v.views >= 50_000)),
    ("streak7", "Regular", "7 day login streak", |s| s.streak >= 7),
    ("live", "Going live", "Finish a live stream", |s| s.vids.iter().any(|v| v.live)),
    ("pk100", "Packed chat", "Reach 100 live viewers", |s| s.vids.iter().any(|v| v.pk >= 100)),
    ("super50", "Supported", "Receive $50 in Super Chats", |s| s.supers >= 50.),
    ("decor", "Interior designer", "Buy 5 studio decor items", |s| s.decor.iter().filter(|b| **b).count() >= 5),
    ("skill", "Quick learner", "Reach level 5 in any skill", |s| s.skl.lv.iter().any(|l| *l >= 5)),
    ("race", "Race winner", "Win a weekly rival race", |s| s.race_w >= 1),
    ("season", "Seasonal", "Claim a seasonal reward", |s| s.season.claimed != 0),
    ("top", "Number one", "Rank #1 among creators", |s| rank(s) == 1 && s.subs > 1_000),
];

pub fn rival_names() -> [&'static str; 9] { ["PixelPanda","VlogVortex","TechTide","GameGrove","CookingCrew","MusicMesa","FitFox","TravelTrek","DIYDuck"] }
pub fn rank(s: &State) -> usize { s.rivals.iter().filter(|r| r.1 > s.subs as f64).count() + 1 }
/// all creators sorted by subs, (name, subs, is_me)
pub fn leaderboard(s: &State) -> Vec<(String, f64, bool)> {
    let mut v: Vec<_> = s.rivals.iter().map(|r| (r.0.clone(), r.1, false)).collect();
    v.push((s.ch.clone(), s.subs as f64, true));
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); v
}

pub struct Goal { pub text: String, pub have: f64, pub need: f64 }
pub fn goals(s: &State) -> Vec<Goal> {
    let g = ((s.subs as f64 * 0.02).round()).max(10.);
    vec![
        Goal { text: "Upload 2 videos".into(), have: (s.vids.len().saturating_sub(s.goal_up0)) as f64, need: 2. },
        Goal { text: format!("Gain {g} subscribers"), have: s.subs.saturating_sub(s.goal_s0) as f64, need: g },
        Goal { text: "Get 500 views".into(), have: s.views.saturating_sub(s.goal_v0) as f64, need: 500. },
    ]
}

/// Called once per game hour from sim::tick.
pub fn hourly(s: &mut State) {
    if s.rivals.is_empty() {
        for n in rival_names() { let subs = 10f64.powf(s.rng.r(2., 6.3)).round(); let g = s.rng.r(0.002, 0.02); s.rivals.push((n.into(), subs, g)); }
    }
    let day = s.t / 24;
    if s.t % 24 == 0 {
        for i in 0..s.rivals.len() { let k = s.rng.r(0.3, 1.5); let g = s.rivals[i].2; s.rivals[i].1 = (s.rivals[i].1 * (1. + g * k)).round(); }
    }
    if s.goal_day != day { // new day: reset goals
        s.goal_day = day; s.goal_up0 = s.vids.len(); s.goal_s0 = s.subs; s.goal_v0 = s.views; s.goal_done = false;
    } else if !s.goal_done && goals(s).iter().all(|g| g.have >= g.need) {
        s.goal_done = true; s.rb = s.rb.max(s.t + 24); s.note("Daily goals done: +25% views for 24 hours");
    }
    // events: once a day around noon
    if s.t % 24 == 12 && !s.vids.is_empty() && s.rng.u() < if s.team.ag { 0.7 } else { 0.45 } {
        match (s.rng.u() * if s.mon { 4. } else { 3. }) as u32 {
            0 => { let tp = (s.rng.u() * 12.) as usize % 12; s.trend = Some((tp, s.t + 72)); s.note(format!("{} is trending. Make one now for +50% views", TOPICS[tp])); }
            1 => { let m = s.rng.r(1.25, 1.6); s.alg = Some((m, s.t + 48)); s.note("The algorithm is favoring your channel for 2 days"); }
            2 => { let bonus = (s.subs as f64 * s.rng.r(0.01, 0.04)).ceil() + 5.; s.subs += bonus as u64; s.note(format!("A creator collab sent you {} subscribers", bonus as u64)); }
            _ => { let pay = ((50. + s.subs as f64 * 0.02).min(5_000.) * crate::extra::sponsor_mult(s)).round(); s.cash += pay; s.total_earned += pay; s.note(format!("Sponsor deal paid ${:.0}", pay)); }
        }
    }
    if s.t % 24 == 0 { crate::extra::race_daily(s); }
    // honors every 5 hours
    if s.t % 5 == 0 {
        for h in HONORS { if !s.honors.iter().any(|x| x == h.0) && (h.3)(s) { s.honors.push(h.0.into()); let m = format!("Honor unlocked: {}", h.1); s.note(m); s.cash += 25.; } }
    }
    // weekly wages for the team (each hire costs 15% of price per 30 days)
    if s.t > 0 && s.t % 720 == 0 {
        let w: f64 = [s.team.ed, s.team.ta, s.team.cm, s.team.ag].iter().zip(HIRES).filter(|(b, _)| **b).map(|(_, h)| h.1 * 0.15).sum();
        if w > 0. { s.cash -= w; s.note(format!("Paid team wages: ${:.0}", w)); }
        if s.mon { let tax = s.cash.max(0.) * 0.0; s.cash -= tax; }
    }
}

/// Daily login streak, `day` = days since unix epoch.
pub fn login(s: &mut State, day: u64) -> Option<String> {
    if s.login_day == day { return None; }
    s.streak = if s.login_day + 1 == day { s.streak + 1 } else { 1 };
    s.login_day = day;
    if s.vids.is_empty() { return None; }
    s.rb = s.rb.max(s.t + 24);
    Some(format!("Day {} in a row. +25% views for 24 hours.", s.streak))
}

/// Offline catch-up: returns hours simulated. Capped at 1800 like the JS game.
pub fn away(s: &mut State, now_secs: u64) -> u32 {
    let last = s.last_real; s.last_real = now_secs;
    if last == 0 || now_secs <= last { return 0; }
    let hours = (((now_secs - last) as f64 / RATES[s.rate.min(3)].1).floor() as u32).min(1800);
    for _ in 0..hours { crate::sim::tick(s); }
    hours
}
