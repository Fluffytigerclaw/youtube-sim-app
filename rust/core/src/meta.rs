//! Systems on top of the core sim: events, daily goals, honors, rivals, team, login streak, offline progress.
use crate::{data::*, state::{Ev, State}};

pub const HIRES: [(&str, f64, &str); 4] = [
    ("Video Editor", 400., "+8 quality on every upload"), ("Thumbnail Artist", 300., "+0.8 click-through on every upload"),
    ("Community Manager", 600., "Fewer subscribers drift away"), ("Brand Agent", 800., "Brings more sponsorship offers and events"),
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
    ("gear", "Fully equipped", "Own all equipment", |s| s.up.iter().all(|l| *l >= 1)),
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
    // events: once a day around noon (offers you accept or decline, as in the original game)
    if s.t % 24 == 12 && !s.vids.is_empty() && s.rng.u() < if s.team.ag { 0.7 } else { 0.45 } {
        let mut ks: Vec<u8> = vec![0, 3, 4];
        if s.mon { ks.push(1); }
        if s.vids.len() >= 3 && s.subs >= 20 { ks.push(2); }
        let k = ks[(s.rng.u() * ks.len() as f64) as usize % ks.len()];
        s.eid += 1; let id = s.eid; let t = s.t;
        match k {
            2 => { let x = DRAMA[(s.rng.u() * DRAMA.len() as f64) as usize % DRAMA.len()].to_string(); s.ev.insert(0, Ev { id, k, x, g: 0., t, s: 0 }); s.note("A viewer is calling you out. Check the bell"); }
            0 => { let g = (10. + s.subs as f64 * 0.03).round(); s.ev.insert(0, Ev { id, k, x: format!("A creator wants to collab with you. Accepting could bring about {} new subscribers.", g as u64), g, t, s: 0 }); s.note("New collab request"); }
            1 => { let g = (50. + s.subs as f64 * 0.15).round(); s.ev.insert(0, Ev { id, k, x: format!("A brand offers ${} to feature their product on your channel.", g as u64), g, t, s: 0 }); s.note("New sponsorship offer"); }
            3 => { let tp = (s.rng.u() * 12.) as usize % 12; s.trend = Some((tp, s.t + 72)); s.note(format!("{} is trending. Videos about it get +50% views for 3 days", TOPICS[tp])); }
            _ => { let up = s.rng.u() < 0.5; s.alg = Some((if up { 1.15 } else { 0.85 }, s.t + 72));
                s.note(if up { "The algorithm is favoring your channel for 3 days" } else { "An algorithm change is hurting reach for 3 days" }); }
        }
        s.ev.truncate(10);
    }
    if s.t % 24 == 0 { crate::extra::race_daily(s); }
    // honors every 5 hours
    if s.t % 5 == 0 {
        for h in HONORS { if !s.honors.iter().any(|x| x == h.0) && (h.3)(s) { s.honors.push(h.0.into()); let m = format!("Honor unlocked: {}", h.1); s.note(m); s.cash += 25.; } }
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

pub const DRAMA: [&str; 3] = ["A viewer posted a long video calling out your latest upload. People are taking sides in the comments.",
    "A clip of you from an old video is going around and people are asking you to respond.",
    "Someone says your thumbnails are misleading, and the thread is getting big."];

/// Answer an event. choice 1 = accept / apologize, 2 = decline / ignore. Returns a message for the toast.
pub fn event_reply(s: &mut State, id: u32, choice: u8) -> Result<String, String> {
    let Some(i) = s.ev.iter().position(|e| e.id == id) else { return Err("That offer is gone".into()) };
    if s.ev[i].s != 0 { return Err("Already answered".into()); }
    s.ev[i].s = choice; let e = s.ev[i].clone();
    Ok(match (e.k, choice) {
        (2, c) => { let loss = ((s.subs as f64 * if c == 1 { 0.003 } else { 0.012 }).floor() as u64).max(1).min(s.subs); s.subs -= loss;
            if c == 2 { s.alg = Some((0.9, s.t + 48)); }
            format!("{} {} subscribers", if c == 1 { "You apologized and lost" } else { "The backlash cost you" }, loss) }
        (0, 1) => { s.subs += e.g as u64; format!("Collab done: +{} subscribers", e.g as u64) }
        (1, 1) => { s.cash += e.g; s.total_earned += e.g; format!("Sponsorship paid ${}", e.g as u64) }
        _ => "Declined".into(),
    })
}

// ---------- tutorial ----------
pub const TUTORIAL: [(&str, &str, f64); 7] = [
    ("Your first video", "Open Create, pick a format and a topic, then upload. Quality comes from your equipment, effort and a bit of luck.", 100.),
    ("Growing your channel", "Upload regularly and keep quality up. Studio shows views, watch hours and where viewers come from.", 100.),
    ("Making money", "At 500 subscribers and 3,000 public watch hours, apply for monetization in the Career hub (the briefcase). Ads then pay per view.", 150.),
    ("Live streaming", "From 50 subscribers you can go live in Create. Chat with viewers, give shout-outs and use boosters for more viewers and Super Chats.", 150.),
    ("Career hub", "The briefcase holds daily goals, honors, seasons and weekly races. Finish all three daily goals for a views boost.", 150.),
    ("Risks and realism", "Weak videos and long breaks make viewers leave. Offers in the bell can come with drama, so read them before you answer.", 150.),
    ("Make it yours", "Rename your channel and pick a banner in You, and change the theme and accent colour in Settings.", 200.),
];
/// Finish a tutorial chapter once. Returns the cash reward paid (the last chapter adds a bonus).
pub fn tut_finish(s: &mut State, ch: usize) -> f64 {
    if ch >= 7 || s.tut_done & (1 << ch) != 0 { return 0.; }
    s.tut_done |= 1 << ch; let mut r = TUTORIAL[ch].2;
    if s.tut_done == 127 { r += 1000.; s.note("Tutorial complete: $1,000 bonus"); }
    s.cash += r; s.total_earned += r; r
}
