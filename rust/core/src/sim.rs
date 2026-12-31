use crate::data::*;
use crate::state::*;

const WK: [f64; 7] = [1., 0.97, 0.96, 0.98, 1.03, 1.1, 1.12];

/// time-of-day / weekday audience factor (JS audF)
fn aud_f(t: u32, short: bool) -> f64 {
    let hf = 1. + 0.35 * (((t % 24) as f64 - 20.) / 24. * 6.2832).cos();
    let w = WK[(t / 24 % 7) as usize] / 1.023;
    1. + ((if short { 1. + (hf - 1.) * 0.6 } else { hf }) * w - 1.)
}
/// retention factor by video length (JS rlf)
fn rlf(l: f64) -> f64 { if l <= 3. { 1.15 } else if l <= 8. { 1.05 } else if l <= 15. { 0.95 } else if l <= 25. { 0.82 } else { 0.7 } }

/// Expected [subs from subscribers, browse, search, impressions] per hour (JS vsim)
pub fn vsim(s: &mut State, vi: usize, age: f64) -> [f64; 4] {
    let subs = s.subs as f64;
    let mom = s.mom;
    let topic0 = s.vids[vi].topic;
    let mul = (1. + s.honors.len() as f64 * 0.01)
        * if s.trend.map_or(false, |(tp, u)| u > s.t && tp == topic0) { 1.5 } else { 1. }
        * s.alg.map_or(1., |(m, u)| if u > s.t { m } else { 1. })
        * if s.rb > s.t { 1.25 } else { 1. } * crate::extra::views_mult(s) * if s.god > 1. { s.god } else { 1. };
    let (idle_slow, t) = (s.vids.first().map_or(false, |v| s.t.saturating_sub(v.t) > 168), s.t);
    let v = &mut s.vids[vi];
    let mul = mul * if v.vb > t { 8. } else { 1. };
    let top = TOP[v.topic % TOP.len()];
    let x = FMX[v.fmt.idx()];
    let sh = v.fmt.is_short();
    if v.p.is_none() { v.p = Some(mom.clamp(0.5, 1.3) * 0.7); }
    let (mut sv, cv, mut sr, im);
    if sh {
        let ret = (0.3 + v.q / 170. + if v.lp { 0.05 } else { 0. }).clamp(0.2, 0.92);
        let mut p = v.p.unwrap();
        if age < 48. { let tg = (ret / 0.5).powf(3.2).clamp(0.05, 25.) * if v.viral { 12. } else { 1. }; p += (tg - p) * 0.1; }
        v.p = Some(p);
        im = (K_S0[0] + K_S0[1] * subs.powf(0.7)) * top[0] * (1. + K_SB * (-subs / K_EBS).exp()) * p
            * ((-age / 14.).exp() / 14. * 0.9 + (-age / 260.).exp() / 260. * 0.1) * mul;
        cv = im * ret.min(0.9); sv = 0.; sr = 0.;
    } else {
        let ctr = v.ctr / 100.;
        let ret = (25. + v.q / 2.) / 100.;
        let pf = (ctr / 0.065) * (ret / 0.45);
        let mut p = v.p.unwrap();
        if age < 72. { let tg = (pf * pf).clamp(0.05, 12.) * if v.viral { 10. } else { 1. }; p += (tg - p) * 0.06; }
        v.p = Some(p);
        let idle_f = if idle_slow { 0.6 } else { 1. };
        let se = (K_SE[0] + v.q / 100. * K_SE[1]).min(0.22) * (1000. / (1000. + subs)).powf(0.15) * idle_f;
        sv = subs * se * x[0] * ((-age / 18.).exp() / 18.) * mul;
        im = (K_I0[0] + K_I0[1] * subs.powf(K_IE)) * top[0] * x[0] * (1. + K_EB * (-subs / K_EBS).exp()) * p
            * ((-age / 36.).exp() / 36. * 0.6 + (-age / 500.).exp() / 500. * 0.4) * mul;
        cv = im * ctr * K_CC;
        sr = K_CS * (0.3 + subs.powf(0.3) * 0.8) / 24. * top[2] * x[2] * (v.q / 50.).powf(1.5)
            * (1. - (-age / 72.).exp()) * (-age / 2400.).exp() * mul;
    }
    let _ = (&mut sv, &mut sr);
    [sv, cv, sr, im]
}

/// Advance the game by one in-game hour (JS tick0, videos/subs/money part).
pub fn tick(s: &mut State) {
    s.t += 1;
    let (mut dv, mut dh, mut dhl, mut ds, mut dl, mut dm) = (0u64, 0f64, 0f64, 0f64, 0f64, 0f64);
    let n = s.vids.len(); let mut cm_spawn: Vec<usize> = vec![];
    for i in 0..n {
        let (id, t0) = (s.vids[i].id, s.vids[i].t);
        let ag0 = s.t.saturating_sub(t0);
        if ag0 > 1500 && (s.t + id) % 6 != 0 { continue; }
        let sk = if ag0 > 1500 { 6. } else { 1. };
        let sh = s.vids[i].fmt.is_short();
        let q3 = vsim(s, i, ag0 as f64);
        let tf = aud_f(s.t, sh);
        let (r1, r2, r3) = (s.rng.noise(), s.rng.noise(), s.rng.noise()); let rcm = s.rng.u();
        let (a1, a2, a3) = (q3[0] * r1 * tf * sk, q3[1] * r2 * tf * sk, q3[2] * r3 * tf * sk);
        let tot = a1 + a2 + a3;
        let eq = s.eq();
        let subs = s.subs as f64;
        let mon = s.mon;
        let (rp, rr) = (s.rng.r(0., 0.04), s.rng.r(0., 1.2));
        let v = &mut s.vids[i];
        let top = TOP[v.topic % TOP.len()];
        let x = FMX[v.fmt.idx()];
        v.acc += tot;
        let vw = v.acc.floor(); v.acc -= vw; v.views += vw as u64;
        v.likes += vw * (0.018 + v.q / 100. * 0.04);
        dv += vw as u64; if rcm < vw * 0.004 { cm_spawn.push(i); }
        v.imp += q3[3] * sk;
        if tot > 0. { let f = vw / tot; v.tsub += a1 * f; v.tbr += a2 * f; v.tsr += a3 * f; }
        let hh = vw * v.len.min(v.len * (0.25 + v.q / 200.).max(0.12) * if sh { 1. } else { rlf(v.len) }) / 60.;
        dh += hh; if !sh { dhl += hh; } v.hr += hh;
        let cold = if tot > 0. { vw * (a2 + a3) / tot } else { 0. };
        let conv = if sh { 0.0006 + v.q / 100. * 0.0016 } else { K_CV[0] + v.q / 100. * K_CV[1] }
            * top[3] * x[3] * (1. + subs / 20000.).powf(-0.5) * if subs < 20. { 3. } else { 1. };
        let vd = cold * conv * if v.es { 1.1 } else { 0.0 + 1.0 }; ds += vd; v.sg += vd;
        let lr = if sh { ((18. - v.q) / 18.).max(0.) * 0.0003 } else { ((30. - v.q) / 30.).max(0.) * 0.006 }
            + (v.ctr - 7.5).max(0.) * ((30. - v.q) / 30.).max(0.) * 0.002;
        let vl = vw * lr; dl += vl; v.sl += vl;
        let rpm = if sh { 0.03 + rp } else { (1.3 + eq * 0.12 + rr) * top[1] * x[1] * if v.len >= 8. { 1.25 } else { 0.75 } };
        let vr = if mon && v.ads { vw / 1000. * rpm } else { 0. };
        v.rv += vr; dm += vr;
        if !sh && !v.sc && ag0 >= 72 {
            v.sc = true;
            let pf = (v.ctr / 6.5) * ((25. + v.q / 2.) / 45.);
            s.mom = (s.mom + (pf.clamp(0.4, 1.8) - s.mom) * 0.25).clamp(0.6, 1.4);
        }
    }
    for i in cm_spawn { crate::comm::add_comment(s, i, None); }
    s.hrs_l += dhl;
    s.sf += ds;
    let ns = s.sf.floor(); s.sf -= ns; s.subs += ns as u64;
    if ns > 0. && !s.vids.is_empty() { crate::comm::add_comment(s, 0, Some("Subscribed")); }
    if s.subs >= 20 {
        if let Some(f) = s.vids.first() {
            let idle = s.t.saturating_sub(f.t) as f64;
            if idle > 240. { dl += s.subs as f64 * 0.00003 * ((idle - 240.) / 168.).min(6.) * if s.team.cm { 0.7 } else { 1. }; }
        }
    }
    s.lf += dl;
    let mut nl = s.lf.floor(); s.lf -= nl;
    nl = nl.min((s.subs as f64 * 0.05).floor() + 1.).min(s.subs as f64).max(0.);
    s.subs -= nl as u64;
    s.views += dv; s.hours += dh;
    // with payout delay on, ad money waits as pending earnings until the next payout day
    if s.rl.pay { s.rl.pend += dm; } else { s.cash += dm; }
    // memberships pay once a game day
    if s.mon && s.memb && s.t % 24 == 0 { let mr = (s.subs as f64 * 0.004).floor() * 0.17; s.cash += mr; s.total_earned += mr; }
    // community posts collect likes for two days
    let (subs_f, tn) = (s.subs as f64, s.t);
    for i in 0..s.posts.len() { if tn.saturating_sub(s.posts[i].t) < 48 { let g = (subs_f * 0.0006 * s.rng.u()).round() as u32 + (s.rng.u() < 0.3) as u32; s.posts[i].l += g; } }
    // monetization eligibility and approval
    let recent = s.vids.iter().filter(|v| !v.fmt.is_short() && s.t.saturating_sub(v.t) <= 2160).count();
    if !s.mon && s.applied_at == 0 && !s.eligible && s.subs >= 500 && s.hrs_l >= 3000. && recent >= 3 {
        s.eligible = true; s.note("You can now apply for monetization in Studio, Earn");
    }
    if s.applied_at > 0 && !s.mon && s.t + 1 - s.applied_at >= 24 {
        s.mon = true; s.note("Monetization approved. Turn on ads in Earn");
    }
    for i in s.ms..MILESTONES.len() {
        if s.subs >= MILESTONES[i].0 {
            if i == 1 { continue; }
            s.ms = s.ms.max(i + 1);
            let c = crate::meta::AWARD_CASH[i]; if c > 0. { s.cash += c; s.total_earned += c; }
            s.note(format!("Milestone: {}{}", MILESTONES[i].1, if c > 0. { format!(". Bonus ${:.0}", c) } else { String::new() }));
        }
    }
    s.hist.push(dv); if s.hist.len() > 60 { s.hist.remove(0); }
    s.total_earned += dm;
    if s.inf { s.cash = s.cash.max(1e9); s.total_earned = s.total_earned.max(s.cash); }
    crate::meta::hourly(s);
}

/// Cooldown hours left before another upload of this kind (JS cdVid, assumed shape).
pub fn cooldown(s: &State, short: bool) -> u32 {
    let def = if short { 4 } else { 12 };
    // live streams have their own cooldown, so they never block regular uploads
    match s.vids.iter().find(|v| v.fmt.is_short() == short && !v.live) {
        Some(v) => (if short { def } else { v.cd }).saturating_sub(s.t.saturating_sub(v.t)),
        None => 0,
    }
}

/// Upload a video (JS upload). Returns Err(msg) if blocked.
pub fn upload(s: &mut State, fmt: Fmt, topic: usize, title: &str, thumb: usize) -> Result<u32, String> {
    let short = fmt.is_short();
    let cd = cooldown(s, short);
    if cd > 0 { return Err(format!("Wait {cd} hours before uploading again")); }
    let ef = s.effort.min(2);
    let mode = if short { 1 } else { 0 };
    let luck = if short { s.rng.r(0., 50.) } else { s.rng.r(0., 45.) };
    let qu = (crate::extra::quality_base(s, mode) + luck).clamp(1., 100.);
    let viral = s.rng.u() < 0.04 + qu / 2500.;
    let cb = 3. + qu / 100. * 7. + s.rng.r(-1., 1.5);
    let ctr = ((cb + thumb_bonus(thumb) + if s.team.ta { 0.8 } else { 0. } + crate::extra::ctr_bonus(s)) * 10.).round() / 10.;
    let id = s.next_id; s.next_id += 1;
    let title = if title.trim().is_empty() { format!("I tried {} for 24 hours", TOPICS[topic % 12]) } else { title.trim().chars().take(60).collect() };
    let f = FORMATS[fmt.idx()];
    let (es, lp) = (s.opts.boost[3] && !short, s.opts.sboost[1] && short);
    let v = Video { id, t: s.t, title, topic, len: f.1, es, lp, q: qu, ctr, viral, ads: s.mon && s.auto_ads, cd: [8, 12, 20][ef] + if short { 0 } else { s.opts.boost[0] as u32 + s.opts.boost[1] as u32 }, fmt, ..Default::default() };
    s.vids.insert(0, v);
    if !short { s.nq = 0.; s.bo = s.bo.saturating_sub(1); }
    s.season.tokens += 1; crate::extra::skill_xp(s, if short { 6 } else { 12 });
    if viral { s.note("Your new video is getting a lot of attention"); }
    Ok(id)
}

pub fn upgrade_cost(s: &State, i: usize) -> f64 { (UPGRADES[i.min(5)].1 * 2.2f64.powi(s.up[i.min(5)] as i32)).round() }
pub fn buy_upgrade(s: &mut State, i: usize) -> Result<(), String> {
    if i >= UPGRADES.len() { return Err("Unknown item".into()); }
    let c = upgrade_cost(s, i);
    if s.cash < c { return Err(format!("Need ${:.0} more", c - s.cash)); }
    s.cash -= c; s.up[i] += 1; Ok(())
}
pub fn apply_monetization(s: &mut State) -> bool { if s.eligible && s.applied_at == 0 { s.applied_at = s.t.max(1); true } else { false } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_stream_does_not_block_video_uploads() {
        let mut s = State::new(4); s.subs = 100; for _ in 0..30 { tick(&mut s); }
        s.opts.ldur = 0; crate::extra::start_live(&mut s, 1, "").unwrap(); while crate::extra::live_tick(&mut s) {}
        assert!(s.vids[0].live && crate::extra::live_cooldown(&s) > 0);
        assert_eq!(cooldown(&s, false), 0, "a stream must not lock regular uploads");
        assert!(upload(&mut s, Fmt::Vlog, 1, "", 0).is_ok());
        assert!(cooldown(&s, false) > 0, "a real upload still starts the cooldown");
        for _ in 0..30 { tick(&mut s); } assert_eq!(cooldown(&s, false), 0);
    }
    #[test]
    fn grows_over_time() {
        let mut s = State::new(42);
        s.cash = 500.;
        for day in 0..120u32 {
            if day % 2 == 0 { let _ = upload(&mut s, Fmt::Vlog, (day as usize) % 12, "", 0); }
            if day % 3 == 0 { let _ = upload(&mut s, Fmt::Short, 0, "", 0); }
            for _ in 0..24 { tick(&mut s); }
        }
        println!("day120: subs={} views={} hours={:0.0} vids={} notes={}", s.subs, s.views, s.hours, s.vids.len(), s.notes.len());
        assert!(s.views > 0 && s.subs > 0);
        let j = s.to_json(); assert!(State::from_json(&j).is_some());
    }
}

/// Average quality you can expect from an upload with the current setup (for the Create screen).
pub fn expected_quality(s: &State, fmt: Fmt) -> f64 { crate::extra::expected_quality_mode(s, if fmt.is_short() { 1 } else { 0 }) }
