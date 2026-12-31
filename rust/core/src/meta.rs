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

/// Honors: (id, name, description, explicit tier, test). The tier otherwise comes from the biggest number in the description.
pub type Honor = (&'static str, &'static str, &'static str, Option<char>, fn(&State) -> bool);
fn long_n(s: &State) -> usize { s.vids.iter().filter(|v| !v.fmt.is_short() && !v.live).count() }
pub const HONORS: &[Honor] = &[
    ("first", "First upload", "Upload a video", None, |s| !s.vids.is_empty()),
    ("v10", "Content machine", "Upload 10 videos", None, |s| s.vids.len() >= 10),
    ("v50", "Studio regular", "Upload 50 videos", None, |s| s.vids.len() >= 50),
    ("rep", "Fan favorite", "Reply to 10 comments", None, |s| s.rp >= 10),
    ("post", "Say something", "Share a community post", None, |s| !s.posts.is_empty()),
    ("sh5", "Short stuff", "Upload 5 Shorts", None, |s| s.vids.iter().filter(|v| v.fmt.is_short()).count() >= 5),
    ("s100", "Creator Award", "Reach 100 subscribers", None, |s| s.subs >= 100),
    ("s500", "Partner material", "Reach 500 subscribers", None, |s| s.subs >= 500),
    ("s1k", "Thousandaire", "Reach 1,000 subscribers", None, |s| s.subs >= 1_000),
    ("s10k", "Silver Play Button", "Reach 10,000 subscribers", None, |s| s.subs >= 10_000),
    ("s100k", "Gold Play Button", "Reach 100,000 subscribers", None, |s| s.subs >= 100_000),
    ("s1m", "Diamond Play Button", "Reach 1,000,000 subscribers", Some('L'), |s| s.subs >= 1_000_000),
    ("v1k", "Getting noticed", "Reach 1,000 total views", None, |s| s.views >= 1_000),
    ("v100k", "Going places", "Reach 100,000 total views", None, |s| s.views >= 100_000),
    ("hit", "Hit video", "Get 1,000 views on one video", None, |s| s.vids.iter().any(|v| v.views >= 1_000)),
    ("mon", "Partner", "Get monetization approved", None, |s| s.mon),
    ("cash", "First paycheck", "Earn $100", None, |s| s.total_earned >= 100.),
    ("gear", "Pro setup", "Reach gear level 12 in total", None, |s| s.eq() >= 12.),
    ("live", "Going live", "Finish a live stream", None, |s| s.vids.iter().any(|v| v.live)),
    ("pk", "Packed chat", "Reach 100 live viewers", None, |s| s.vids.iter().any(|v| v.pk >= 100)),
    ("sup", "Supported", "Receive $50 in Supers", None, |s| s.supers >= 50.),
    ("top3", "Top creator", "Rank in the top 3 of the creator rankings", None, |s| rank(s) <= 3),
    ("d30", "One month in", "Play for 30 days", None, |s| s.t >= 720),
    ("n_skl5", "Trained", "Reach level 5 in a skill", Some('S'), |s| s.skl.lv.iter().any(|l| *l >= 5)),
    ("n_skl10", "Master", "Reach level 10 in a skill", Some('G'), |s| s.skl.lv.iter().any(|l| *l >= 10)),
    ("n_skla", "Well rounded", "Reach level 5 in all four skills", Some('P'), |s| s.skl.lv.iter().all(|l| *l >= 5)),
    ("n_rush", "Perfect cut", "Hit all 5 cuts in Edit Rush", Some('S'), |s| s.arc.rw > 0),
    ("n_quiz", "Quiz whiz", "Answer all 5 quiz questions right", Some('S'), |s| s.arc.qw > 0),
    ("n_race", "Race winner", "Win a weekly rival race", Some('S'), |s| s.race_w >= 1),
    ("n_race5", "Rival crusher", "Win 5 weekly rival races", Some('G'), |s| s.race_w >= 5),
    ("n_deco1", "Home improvement", "Buy your first studio decor", Some('B'), |s| s.decor.iter().any(|d| *d)),
    ("n_deco", "Interior designer", "Own all 10 studio decor items", Some('G'), |s| s.decor.iter().all(|d| *d)),
    ("n_seas", "Seasonal", "Claim a seasonal reward", Some('B'), |s| s.season.claimed != 0),
    ("n_st3", "On a roll", "Play 3 days in a row", Some('B'), |s| s.best_streak >= 3),
    ("n_st7", "Weekly habit", "Play 7 days in a row", Some('S'), |s| s.best_streak >= 7),
    ("n_st30", "Monthly habit", "Play 30 days in a row", Some('G'), |s| s.best_streak >= 30),
    ("n_st100", "Dedicated", "Play 100 days in a row", Some('P'), |s| s.best_streak >= 100),
    ("n_tut", "Graduate", "Finish every tutorial chapter", Some('G'), |s| s.tut_done == 127),
    ("n_dc", "Routine", "Finish a full set of daily challenges", Some('S'), |s| s.dcn >= 1),
    ("n_dc7", "Habit", "Finish 7 full sets of daily challenges", Some('G'), |s| s.dcn >= 7),
    ("n_rich", "Penny pincher", "Secret: hold $1,000,000 at once", Some('P'), |s| s.cash >= 1e6),
    ("n_pp", "Prestige hunter", "Secret: bank 20 prestige points", Some('L'), |s| s.pp_tot >= 20),
];
pub fn tier(h: &Honor) -> char {
    if let Some(t) = h.3 { return t; }
    let n = h.2.replace(',', "").split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse::<u64>().ok()).max().unwrap_or(0);
    if n == 0 { 'S' } else if n <= 25 { 'B' } else if n <= 1500 { 'S' } else if n <= 50_000 { 'G' } else if n <= 2_000_000 { 'P' } else { 'L' }
}
pub fn tier_name(t: char) -> &'static str { match t { 'B' => "Bronze", 'S' => "Silver", 'G' => "Gold", 'P' => "Platinum", _ => "Legendary" } }
pub fn tier_cash(t: char) -> f64 { match t { 'B' => 25., 'S' => 100., 'G' => 500., 'P' => 2500., _ => 10_000. } }
pub fn tier_pp(t: char) -> u32 { match t { 'G' => 1, 'P' => 2, 'L' => 3, _ => 0 } }
/// Subscriber awards (Play Buttons) with cash bonuses, index matches data::MILESTONES
pub const AWARD_CASH: [f64; 7] = [0., 0., 1_000., 5_000., 25_000., 100_000., 500_000.];
pub fn next_bonus(s: &State) -> f64 { (25 * (s.streak + 1).min(60)) as f64 }

pub fn rival_names() -> [&'static str; 9] { ["PixelPanda","VlogVortex","TechTide","GameGrove","CookingCrew","MusicMesa","FitFox","TravelTrek","DIYDuck"] }
pub fn rank(s: &State) -> usize { s.rivals.iter().filter(|r| r.1 > s.subs as f64).count() + 1 }
/// all creators sorted by subs, (name, subs, is_me)
pub fn leaderboard(s: &State) -> Vec<(String, f64, bool)> {
    let mut v: Vec<_> = s.rivals.iter().map(|r| (r.0.clone(), r.1, false)).collect();
    v.push((s.ch.clone(), s.subs as f64, true));
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)); v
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
        s.goal_done = true; s.dcn += 1; s.rb = s.rb.max(s.t + 24); s.note("Daily goals done: +25% views for 24 hours");
    }
    // events: once a day around noon (offers you accept or decline, as in the original game)
    if s.t % 24 == 12 && !s.vids.is_empty() && s.rng.u() < if s.team.ag { 0.7 } else { 0.45 } {
        let mut ks: Vec<u8> = vec![0, 3, 4];
        if s.mon { ks.push(1); }
        if s.vids.len() >= 3 && s.subs >= 20 { ks.push(2); }
        let k = ks[(s.rng.u() * ks.len() as f64) as usize % ks.len()];
        s.eid += 1; let id = s.eid; let t = s.t;
        match k {
            2 => { let x = DRAMA[(s.rng.u() * DRAMA.len() as f64) as usize % DRAMA.len()].to_string(); s.ev.insert(0, Ev { id, k, x, g: 0., t, s: 0, id2: String::new(), ch: vec![] }); s.note("A viewer is calling you out. Check the bell"); }
            0 => { let g = (10. + s.subs as f64 * 0.03).round(); s.ev.insert(0, Ev { id, k, x: format!("A creator wants to collab with you. Accepting could bring about {} new subscribers.", g as u64), g, t, s: 0, ..Default::default() }); s.note("New collab request"); }
            1 => { let g = (50. + s.subs as f64 * 0.15).round(); s.ev.insert(0, Ev { id, k, x: format!("A brand offers ${} to feature their product on your channel.", g as u64), g, t, s: 0, ..Default::default() }); s.note("New sponsorship offer"); }
            3 => { let tp = (s.rng.u() * 12.) as usize % 12; s.trend = Some((tp, s.t + 72)); s.note(format!("{} is trending. Videos about it get +50% views for 3 days", TOPICS[tp])); }
            _ => { let up = s.rng.u() < 0.5; s.alg = Some((if up { 1.15 } else { 0.85 }, s.t + 72));
                s.note(if up { "The algorithm is favoring your channel for 3 days" } else { "An algorithm change is hurting reach for 3 days" }); }
        }
        s.ev.truncate(10);
    }
    if s.t % 24 == 0 { crate::extra::race_daily(s); realism_daily(s); }
    if s.t % 24 == 14 { career_daily(s); }
    // honors every 5 hours
    if s.t % 5 == 0 {
        for h in HONORS { if !s.honors.iter().any(|x| x == h.0) && (h.4)(s) { s.honors.push(h.0.into()); let t = tier(h); let (c, p) = (tier_cash(t), tier_pp(t));
            s.cash += c; s.total_earned += c; s.pp += p; s.pp_tot += p;
            s.note(format!("Honor unlocked: {} ({}). +${:.0}{}", h.1, tier_name(t), c, if p > 0 { format!(" and {p} prestige point{}", if p > 1 { "s" } else { "" }) } else { String::new() })); } }
    }
}

/// Daily login streak, `day` = days since unix epoch. Pays a growing cash bonus every day.
pub fn login(s: &mut State, day: u64) -> Option<String> {
    if s.login_day == day { return None; }
    s.streak = if s.login_day + 1 == day { s.streak + 1 } else { 1 };
    s.login_day = day; s.best_streak = s.best_streak.max(s.streak); s.play_days += 1;
    let mut c = (25 * s.streak.min(60)) as f64;
    if s.streak % 7 == 0 { c += 200.; } if s.streak % 30 == 0 { c += 1000.; }
    s.cash += c; s.total_earned += c;
    if !s.vids.is_empty() { s.rb = s.rb.max(s.t + 24); }
    Some(format!("Day {} in a row! +${:.0}{}", s.streak, c, if s.vids.is_empty() { "" } else { " and +25% views for 24 hours" }))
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

// ---------- career events (the 11 events from the original game) ----------
/// id, title, text, choices
pub const CAREER: [(&str, &str, &str, &[&str]); 11] = [
    ("fanart", "Fan art contest", "Your fans are drawing you. You could host a contest.", &["Host it ($200)", "Skip"]),
    ("claim", "Copyright claim", "A claim hit one of your videos.", &["Dispute it", "Accept the claim", "Remove the video"]),
    ("burnout", "Burnout", "You are exhausted. Videos feel like a chore.", &["Take a week off", "Push through"]),
    ("flood", "Studio flood", "A pipe burst in your studio.", &["Pay for repairs", "Cut corners"]),
    ("meme", "You became a meme", "A clip of you is going around the internet.", &["Lean into it", "Ignore it"]),
    ("charity", "Charity request", "A charity asks you to help with a fundraiser.", &["Donate 5% of your cash", "Decline"]),
    ("audit", "Tax audit", "The tax office wants to review your income.", &["Hire an accountant ($1,000)", "Handle it yourself"]),
    ("scandal", "Sponsor scandal", "A brand you promoted is in the news for the wrong reasons.", &["Drop them publicly", "Stay quiet"]),
    ("award", "Award nomination", "You were nominated for a creator award.", &["Attend ($1,000)", "Skip"]),
    ("glitch", "Platform glitch", "A bug on the platform froze view counts.", &["Wait it out"]),
    ("superfan", "Intense fan", "A fan is messaging you every hour.", &["Reply politely", "Block them"]),
];
fn career_ok(s: &State, id: &str) -> bool {
    match id { "fanart" => s.subs >= 2000, "claim" => long_n(s) >= 3, "burnout" => s.t > 720 && long_n(s) >= 4, "flood" => s.cash >= 2000., "meme" => s.subs >= 5000,
        "charity" => s.cash >= 1000., "audit" => s.t > 1440 && s.cash > 5000., "scandal" => s.subs >= 3000, "award" => s.subs >= 20_000, "glitch" => s.vids.len() >= 3, _ => s.subs >= 1000 }
}
/// Called once a day: maybe offer a career event.
pub fn career_daily(s: &mut State) {
    if s.ev.iter().any(|e| e.k == 3 && e.s == 0) || s.rng.u() > 0.35 { return; }
    let ok: Vec<usize> = (0..CAREER.len()).filter(|i| career_ok(s, CAREER[*i].0)).collect();
    if ok.is_empty() { return; }
    let c = CAREER[ok[(s.rng.u() * ok.len() as f64) as usize % ok.len()]];
    s.eid += 1; let (id, t) = (s.eid, s.t);
    s.ev.insert(0, Ev { id, k: 3, x: format!("{}: {}", c.1, c.2), g: 0., t, s: 0, id2: c.0.into(), ch: c.3.iter().map(|x| x.to_string()).collect() });
    s.ev.truncate(10); s.note(format!("Career event: {}", c.1));
}
/// Answer a career event with the zero-based choice index. Err keeps the event open (for example not enough cash).
pub fn career_reply(s: &mut State, id: u32, idx: usize) -> Result<String, String> {
    let Some(p) = s.ev.iter().position(|e| e.id == id && e.k == 3) else { return Err("That event is gone".into()) };
    if s.ev[p].s != 0 { return Err("Already answered".into()); }
    let ev = s.ev[p].id2.clone(); let t = s.t;
    let first_long = s.vids.iter().position(|v| !v.fmt.is_short() && !v.live);
    let pct = |v: u64, k: f64| (v as f64 * k).floor() as u64;
    let msg: String = match (ev.as_str(), idx) {
        ("fanart", 0) => { if s.cash < 200. { return Err("Not enough cash".into()); } s.cash -= 200.; let g = (s.subs as f64 * 0.006 + 5.).round() as u64; s.subs += g; format!("The art was amazing. +{g} subscribers.") }
        ("fanart", _) => "Maybe next time.".into(),
        ("claim", 0) => { if s.rng.u() < 0.5 { "You won the dispute.".into() } else { s.subs = pct(s.subs, 0.99); "You lost the dispute. -1% subscribers.".into() } }
        ("claim", 1) => { if let Some(i) = first_long { s.vids[i].ads = false; } "Ads are off for that video.".into() }
        ("claim", _) => { if let Some(i) = first_long { s.vids.remove(i); } "The video is gone.".into() }
        ("burnout", 0) => { s.alg = Some((0.6, t + 168)); "You rested. Views dip for a week, but you feel better.".into() }
        ("burnout", _) => { s.bo = 3; "Your next 3 videos will suffer.".into() }
        ("flood", 0) => { let c = (s.cash * 0.05).round(); s.cash -= c; format!("Repairs cost ${c:.0}.") }
        ("flood", _) => { let owned: Vec<usize> = (0..6).filter(|i| s.up[*i] > 0).collect();
            if owned.is_empty() { "Nothing was ruined, luckily.".into() } else { let i = owned[(s.rng.u() * owned.len() as f64) as usize % owned.len()]; s.up[i] -= 1; format!("Your {} was damaged. Buy it again.", UPGRADES[i].0) } }
        ("meme", 1) => "It faded away.".into(),
        ("meme", _) => { if s.rng.u() < 0.6 { s.rb = s.rb.max(t + 48); s.subs += (s.subs as f64 * 0.01).round() as u64; "It worked. Views and subscribers jumped.".into() } else { s.subs = pct(s.subs, 0.99); "People found it cringe. -1% subscribers.".into() } }
        ("charity", 1) => "You declined.".into(),
        ("charity", _) => { let c = (s.cash * 0.05).round(); s.cash -= c; s.sf += s.subs as f64 * 0.003; format!("You donated ${c:.0}. Fans noticed.") }
        ("audit", 0) => { if s.cash < 1000. { return Err("Not enough cash".into()); } s.cash -= 1000.; "The accountant sorted it out.".into() }
        ("audit", _) => { if s.rng.u() < 0.5 { let f = (s.cash * 0.1).round(); s.cash -= f; format!("You made mistakes. Fine: ${f:.0}.") } else { "You got lucky. Nothing found.".into() } }
        ("scandal", 0) => { let f = s.cash.min(500.); s.cash -= f; s.sf += s.subs as f64 * 0.002; format!("Fans respect it. You lost a ${f:.0} deal.") }
        ("scandal", _) => { if s.rng.u() < 0.5 { s.subs = pct(s.subs, 0.98); "Fans were angry. -2% subscribers.".into() } else { "Nobody noticed.".into() } }
        ("award", 0) => { if s.cash < 1000. { return Err("Not enough cash".into()); } s.cash -= 1000.;
            if s.rng.u() < 0.4 { s.pp += 1; s.pp_tot += 1; s.subs += (s.subs as f64 * 0.01).round() as u64; "You won! +1 prestige point and +1% subscribers.".into() } else { "You did not win, but you made contacts.".into() } }
        ("award", _) => "You stayed home.".into(),
        ("glitch", _) => { s.alg = Some((0.7, t + 48)); "Views are slow for two days.".into() }
        ("superfan", 0) => { s.sf += s.subs as f64 * 0.001; "They calmed down and became a fan.".into() }
        ("superfan", _) => "Blocked. Peace restored.".into(),
        _ => return Err("Unknown choice".into()),
    };
    s.ev[p].s = idx as u8 + 1; Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{extra, sim, Fmt};
    #[test] fn career_honors_login_arcade() {
        let mut s = State::new(5); s.cash = 20_000.; s.total_earned = 20_000.; s.subs = 30_000; s.views = 60_000;
        for d in 0..70u32 { if d % 2 == 0 { let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0); } for _ in 0..24 { sim::tick(&mut s); } }
        for (i, c) in CAREER.iter().enumerate() { for idx in 0..c.3.len() {
            s.eid += 1; let id = s.eid; s.ev.insert(0, Ev { id, k: 3, x: c.1.into(), t: s.t, s: 0, id2: c.0.into(), ch: c.3.iter().map(|x| x.to_string()).collect(), ..Default::default() });
            s.cash = 20_000.; s.subs = s.subs.max(30_000); let r = career_reply(&mut s, id, idx); assert!(r.is_ok(), "{} {} {:?}", i, idx, r); } }
        assert!(HONORS.iter().all(|h| ['B', 'S', 'G', 'P', 'L'].contains(&tier(h))));
        assert_eq!(login(&mut s, 100).is_some(), true); assert!(login(&mut s, 100).is_none());
        let before = s.cash; login(&mut s, 101); assert!(s.cash >= before + 50.); assert_eq!(s.streak, 2);
        assert!(extra::rush_finish(&mut s, &[1.; 5]).is_ok() && s.nq == 8. && s.arc.rw == 1);
        assert!(extra::quiz_finish(&mut s, 5).is_ok() && s.arc.qw == 1);
        assert!(s.honors.len() > 5, "honors {}", s.honors.len());
        assert!(crate::save::validate(&s).is_ok(), "{:?}", crate::save::validate(&s));
    }
}

// ---------- money realism: payout delay and policy strikes ----------
/// Days until the next payout day (day 20 of every 30-day cycle).
pub fn next_pay(s: &State) -> u32 { (20 + 30 - (s.t / 24) % 30) % 30 }
pub fn realism_daily(s: &mut State) {
    let d = s.t / 24;
    if s.rl.pay && d % 30 == 20 && s.rl.pend >= 100. {
        let p = s.rl.pend; s.cash += p; s.rl.paid += p; s.rl.last = p; s.rl.pend = 0.;
        s.note(format!("Ad payout received: ${p:.2}"));
    }
    s.rl.strikes.retain(|x| d.saturating_sub(*x) < 90);
    if s.rl.pause > 0 && d >= s.rl.pause {
        s.rl.pause = 0; let pv = std::mem::take(&mut s.rl.pv);
        for v in s.vids.iter_mut() { if pv.contains(&v.id) { v.ads = true; } }
        s.note("Your ad pause ended. Ads are back on.");
    }
    if s.rl.st && s.mon && s.rl.pause == 0 {
        let t = s.t;
        let bad = s.vids.iter().position(|v| !v.fmt.is_short() && !v.live && !v.flag && t.saturating_sub(v.t) < 168 && v.ctr >= 10. && v.q < 35.);
        if let Some(i) = bad { if s.rng.u() < 0.15 {
            s.vids[i].flag = true; s.rl.strikes.push(d); s.rl.tot += 1;
            if s.rl.strikes.len() >= 3 {
                s.mon = false; s.applied_at = 0; s.eligible = false; s.rl.strikes.clear();
                s.note("Third strike. Monetization was removed. Meet the requirements again to re-apply.");
            } else {
                s.rl.pause = d + 14; s.rl.pv = s.vids.iter().filter(|v| v.ads).map(|v| v.id).collect();
                for v in s.vids.iter_mut() { v.ads = false; }
                let n = s.rl.strikes.len(); let title = s.vids[i].title.clone();
                s.note(format!("Strike {n} of 3 for misleading thumbnails on \"{title}\". Ads are paused for 14 days."));
            }
        } }
    }
}
/// Turn the payout delay on or off. Turning it off pays out whatever is pending right away.
pub fn set_payout_delay(s: &mut State, on: bool) { if !on && s.rl.pay { s.cash += s.rl.pend; s.rl.paid += s.rl.pend; s.rl.pend = 0.; } s.rl.pay = on; }

#[cfg(test)]
mod realism_tests {
    use super::*;
    use crate::{sim, Fmt};
    #[test] fn payouts_wait_until_day_20() {
        let mut s = State::new(6); s.mon = true; s.subs = 5000; let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0);
        s.cash = 0.; s.rl.pend = 150.; let mut saw_pending = false; let mut paid_day = None;
        for h in 0..24 * 65 { sim::tick(&mut s); if s.rl.pend > 0. { saw_pending = true; } if s.rl.paid > 0. && paid_day.is_none() { paid_day = Some(s.t / 24); } let _ = h; }
        assert!(saw_pending, "ads should add to pending earnings");
        assert_eq!(paid_day, Some(20), "money must arrive on payout day 20, not before (pending {} paid {})", s.rl.pend, s.rl.paid);
        assert!(s.cash >= 150., "the payout reached the balance");
        assert_eq!(next_pay(&State::new(1)), 20);
        let before = s.rl.pend; set_payout_delay(&mut s, false); assert_eq!(s.rl.pend, 0.); assert!(s.cash >= before);
        assert!(crate::save::validate(&s).is_ok());
    }
    #[test] fn three_strikes_remove_monetization() {
        let mut s = State::new(8); s.mon = true;
        let mut guard = 0;
        while s.mon && guard < 80 { let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0); s.vids[0].ctr = 12.; s.vids[0].q = 20.; for v in s.vids.iter_mut() { v.cd = 0; } for _ in 0..24 * 20 { sim::tick(&mut s); } guard += 1; }
        assert!(!s.mon, "monetization should be removed after three strikes (strikes {})", s.rl.tot);
        assert!(s.rl.tot >= 3);
    }
}
