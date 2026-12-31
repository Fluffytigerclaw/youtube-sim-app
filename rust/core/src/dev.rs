//! Advanced settings (the old dev console). Every command goes through the game, so saves stay signed;
//! any change marks the save as "cheats used" and relaxes the plausibility checks for that save only.
use crate::{data::*, extra, meta, save, sim, state::*};

pub const HELP: &str = "stats, payout, strike, adsall, comments N, subs N, addsubs N, unsub N, cash N, addcash N, hours N, views N, supers N, monetize, unmonetize, viral [id], boost [id] [hours], quality N, gear N, skills, decor, xp N, skip N, day, setday N, speed 0-3, nocd, spawn collab|sponsor|drama, event, trend N, algo up|down, delvid [id], clear, rename NAME, handle NAME, banner N, milestones, heal, hire ed|ta|cm|ag, hireall, fire ROLE, achall, ach ID, unach ID, golive, endlive, viewers N, hype N, goals, complete, race win|lose, season N, tut, clearnotif, god, inf, repeat K cmd";
pub const QUICK: [(&str, &str); 12] = [("Add $1,000", "addcash 1000"), ("Add 1K subs", "addsubs 1000"), ("Add 10K views", "views 10000"), ("Skip 24 hours", "skip 24"), ("Skip a week", "skip 168"), ("Monetize", "monetize"),
    ("Make latest viral", "viral"), ("Max gear", "gear 5"), ("Unlock honors", "achall"), ("Reset cooldowns", "nocd"), ("Hire everyone", "hireall"), ("Repair save", "heal")];

fn num(a: Option<&&str>) -> f64 {
    let t = a.map(|x| x.trim().to_lowercase()).unwrap_or_default();
    let (b, m) = match t.chars().last() { Some('k') => (&t[..t.len() - 1], 1e3), Some('m') => (&t[..t.len() - 1], 1e6), Some('b') => (&t[..t.len() - 1], 1e9), _ => (&t[..], 1.) };
    b.parse::<f64>().unwrap_or(0.) * m
}
fn vid(s: &State, a: Option<&&str>) -> Option<usize> { match a.and_then(|x| x.parse::<u32>().ok()) { Some(id) => s.vids.iter().position(|v| v.id == id), None => if s.vids.is_empty() { None } else { Some(0) } } }
fn role(a: Option<&&str>) -> Option<usize> { match a.map(|x| x.to_lowercase()).as_deref() { Some("ed") | Some("editor") => Some(0), Some("ta") | Some("thumb") => Some(1), Some("cm") | Some("community") => Some(2), Some("ag") | Some("agent") => Some(3), _ => None } }
fn set_role(s: &mut State, i: usize, v: bool) { match i { 0 => s.team.ed = v, 1 => s.team.ta = v, 2 => s.team.cm = v, _ => s.team.ag = v } }

pub fn run(s: &mut State, line: &str) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let Some(cmd) = parts.first().map(|c| c.to_lowercase()) else { return "Type a command. Try help.".into() };
    let a = &parts[1..];
    if cmd == "help" { return HELP.into(); }
    if cmd == "stats" { return format!("hour {}, subs {}, views {}, cash ${:.0}, watch hours {:.0}, videos {}, monetized {}, rank #{}, cheats {}", s.t, s.subs, s.views, s.cash, s.hours, s.vids.len(), s.mon, meta::rank(s), s.cheats); }
    if cmd == "repeat" {
        let k = (num(a.first())).clamp(1., 50.) as usize; let inner = a[1.min(a.len())..].join(" ");
        if inner.is_empty() { return "repeat K command".into(); }
        let mut last = String::new(); for _ in 0..k { last = run(s, &inner); } return format!("ran {k} times. Last: {last}");
    }
    s.cheats += 1;
    match cmd.as_str() {
        "subs" => { s.subs = num(a.first()).max(0.) as u64; format!("subs {}", s.subs) }
        "addsubs" => { s.subs = (s.subs as f64 + num(a.first())).max(0.) as u64; format!("subs {}", s.subs) }
        "unsub" => { s.subs = s.subs.saturating_sub(num(a.first()).max(0.) as u64); format!("subs {}", s.subs) }
        "cash" => { s.cash = num(a.first()).max(0.); s.total_earned = s.total_earned.max(s.cash); format!("cash ${:.2}", s.cash) }
        "addcash" => { s.cash = (s.cash + num(a.first())).max(0.); s.total_earned = s.total_earned.max(s.cash); format!("cash ${:.2}", s.cash) }
        "hours" => { s.hours = num(a.first()).max(0.); s.hrs_l = s.hrs_l.min(s.hours); format!("watch hours {:.0}", s.hours) }
        "views" => { let n = num(a.first()).max(0.) as u64; if s.vids.is_empty() { return "no videos".into(); } let k = s.vids.len() as u64;
            for v in s.vids.iter_mut() { v.views += n / k; v.likes += (n / k) as f64 * 0.04; } s.views += n; format!("added {n} views") }
        "comments" => { let n = num(a.first()).clamp(1., 100.) as usize; if s.vids.is_empty() { return "no videos".into(); } for _ in 0..n { let i = (s.rng.u() * s.vids.len() as f64) as usize % s.vids.len(); crate::comm::add_comment(s, i, None); } format!("added {n} comments") }
        "supers" => { let n = num(a.first()).max(0.); s.supers += n; s.cash += n; s.total_earned += n; format!("supers ${n:.0}") }
        "payout" => { let p = s.rl.pend; s.cash += p; s.rl.paid += p; s.rl.pend = 0.; format!("paid out ${p:.2}") }
        "strike" => { let d = s.t / 24; s.rl.strikes.push(d); s.rl.tot += 1; format!("{} strike(s)", s.rl.strikes.len()) }
        "adsall" => { for v in s.vids.iter_mut() { v.ads = true; } s.memb = true; s.sup = true; s.auto_ads = true; "ads, memberships and supers on".into() }
        "monetize" => { s.mon = true; s.eligible = true; s.applied_at = s.applied_at.max(1); "monetized".into() }
        "unmonetize" => { s.mon = false; s.eligible = false; s.applied_at = 0; "monetization removed".into() }
        "viral" => match vid(s, a.first()) { Some(i) => { s.vids[i].viral = true; s.vids[i].p = Some(15.); format!("{} is viral", s.vids[i].title) } None => "no such video".into() },
        "boost" => match vid(s, a.first()) { Some(i) => { let h = if a.len() > 1 { num(a.get(1)) } else { 48. }; s.vids[i].vb = s.t + h as u32; format!("{} boosted for {} hours", s.vids[i].title, h as u32) } None => "no such video".into() },
        "quality" => { s.qb = num(a.first()); format!("bonus quality {}", s.qb) }
        "gear" => { let n = num(a.first()).max(0.) as u32; s.up = [n; 6]; format!("all equipment level {n}") }
        "skills" => { s.skl.lv = [extra::SKILL_MAX; 4]; "skills maxed".into() }
        "decor" => { s.decor = [true; 10]; "all decor owned".into() }
        "xp" => { extra::skill_xp(s, num(a.first()).max(0.) as u32); format!("xp {}, points {}", s.skl.xp, s.skl.sp) }
        "skip" | "tickn" => { let n = num(a.first()).clamp(0., 5000.) as u32; for _ in 0..n { sim::tick(s); } format!("skipped {n} hours (day {})", s.t / 24 + 1) }
        "day" => { for _ in 0..24 { sim::tick(s); } format!("day {}", s.t / 24 + 1) }
        "setday" => { let want = (num(a.first()).max(1.) as u32 - 1) * 24; let min = s.vids.iter().map(|v| v.t).max().unwrap_or(0); s.t = want.max(min); format!("day {}", s.t / 24 + 1) }
        "speed" => { s.rate = (num(a.first()) as usize).min(3); format!("speed {}", meta::RATES[s.rate].0) }
        "nocd" | "resetcd" => { for v in s.vids.iter_mut() { v.cd = 0; } s.last_live = None; "cooldowns cleared".into() }
        "spawn" | "event" => { let k = match a.first().map(|x| x.to_lowercase()).as_deref() { Some("sponsor") | Some("spon") => 1u8, Some("drama") => 2, _ => 0 };
            s.eid += 1; let (id, t) = (s.eid, s.t);
            let e = match k { 1 => { let g = (50. + s.subs as f64 * 0.15).round(); Ev { id, k, x: format!("A brand offers ${} to feature their product on your channel.", g as u64), g, t, s: 0, ..Default::default() } }
                2 => Ev { id, k, x: meta::DRAMA[0].into(), g: 0., t, s: 0, id2: String::new(), ch: vec![] },
                _ => { let g = (10. + s.subs as f64 * 0.03).round(); Ev { id, k, x: format!("A creator wants to collab with you. Accepting could bring about {} new subscribers.", g as u64), g, t, s: 0, ..Default::default() } } };
            s.ev.insert(0, e); s.ev.truncate(10); "offer added. Check the bell".into() }
        "trend" => { let tp = num(a.first()) as usize % 12; s.trend = Some((tp, s.t + 72)); format!("{} is trending", TOPICS[tp]) }
        "algo" => { let up = a.first().map_or(true, |x| *x != "down"); s.alg = Some((if up { 1.15 } else { 0.85 }, s.t + 72)); format!("algorithm {}", if up { "up" } else { "down" }) }
        "delvid" => match vid(s, a.first()) { Some(i) => { let v = s.vids.remove(i); format!("deleted {}", v.title) } None => "no such video".into() },
        "clear" => { let n = s.vids.len(); s.vids.clear(); format!("deleted {n} videos") }
        "rename" => { let n = a.join(" "); if n.is_empty() { return "rename NAME".into(); } s.ch = n.chars().take(24).collect(); format!("channel is now {}", s.ch) }
        "handle" => { s.handle = a.join("").to_lowercase().chars().take(24).collect(); format!("handle @{}", s.handle) }
        "banner" => { s.banner = num(a.first()) as usize % 5; format!("banner {}", s.banner + 1) }
        "milestones" => { s.ms = MILESTONES.len(); "play buttons unlocked".into() }
        "heal" => { save::repair(s); "save repaired".into() }
        "hire" => match role(a.first()) { Some(i) => { set_role(s, i, true); "hired".into() } None => "hire ed|ta|cm|ag".into() },
        "fire" => match role(a.first()) { Some(i) => { set_role(s, i, false); "let go".into() } None => "fire ed|ta|cm|ag".into() },
        "hireall" => { for i in 0..4 { set_role(s, i, true); } "everyone hired".into() }
        "achall" => { for h in meta::HONORS { if !s.honors.iter().any(|x| x == h.0) { s.honors.push(h.0.into()); } } format!("{} honors unlocked", s.honors.len()) }
        "ach" => { let id = a.first().copied().unwrap_or(""); if meta::HONORS.iter().any(|h| h.0 == id) { if !s.honors.iter().any(|x| x == id) { s.honors.push(id.into()); } "honor unlocked".into() } else { format!("ids: {}", meta::HONORS.iter().map(|h| h.0).collect::<Vec<_>>().join(", ")) } }
        "unach" => { let id = a.first().copied().unwrap_or(""); s.honors.retain(|x| x != id); "honor removed".into() }
        "golive" => match extra::start_live(s, 0, "") { Ok(()) => "you are live".into(), Err(e) => e },
        "endlive" => { extra::end_live(s); "stream ended".into() }
        "viewers" => match s.live.as_mut() { Some(l) => { l.ccv = num(a.first()).max(1.); l.pk = l.pk.max(l.ccv as u32); format!("{} viewers", l.ccv as u64) } None => "not live".into() },
        "hype" => match s.live.as_mut() { Some(l) => { l.hype = num(a.first()).clamp(0.1, 10.); format!("hype {:.2}", l.hype) } None => "not live".into() },
        "goals" => { s.goal_day = u32::MAX; "new goals".into() }
        "complete" => { s.goal_done = true; s.rb = s.rb.max(s.t + 24); "goals complete, views boosted".into() }
        "race" => { if let Some(c) = s.race.clone() { if a.first().map_or(true, |x| *x != "lose") { s.race.as_mut().unwrap().base = s.subs.saturating_sub(c.tgt); "race is won, it pays out on the last day".into() } else { s.race.as_mut().unwrap().base = s.subs + c.tgt; "race will be lost".into() } } else { "no race right now".into() } }
        "season" => { s.season.tokens = num(a.first()) as u32; format!("tokens {}", s.season.tokens) }
        "tut" => { s.tut_on = true; s.tut_ch = 0; "tutorial restarted".into() }
        "clearnotif" => { s.notes.clear(); s.ev.clear(); s.seen_t = s.t + 1; "notifications cleared".into() }
        "god" => { s.god = if s.god > 1. { 1. } else { 100. }; format!("view multiplier x{}", if s.god > 1. { 100 } else { 1 }) }
        "inf" => { s.inf = !s.inf; format!("infinite money {}", s.inf) }
        _ => { s.cheats -= 1; "Unknown command. Try help.".into() }
    }
}
