//! Plays many in-game days with random actions and checks the game never panics, goes non-finite or writes an invalid save.
use ytsim_core::{comm, dev, extra, meta, save, sim, Fmt, State};

fn all_finite(s: &State) -> bool {
    [s.hours, s.hrs_l, s.cash, s.mom, s.sf, s.lf, s.total_earned].iter().all(|x| x.is_finite())
        && s.vids.iter().all(|v| [v.q, v.ctr, v.acc, v.imp, v.hr, v.rv, v.sg, v.sl, v.likes].iter().all(|x| x.is_finite()))
}

fn play(seed: u64, days: u32, use_dev: bool) {
    let mut s = State::new(seed);
    let key = save::derive_key(b"stress-device", 1);
    let mut r = ytsim_core::rng::Rng::new(seed ^ 0xABCDEF);
    for day in 0..days {
        // a few random "taps" per day, like a player would do
        for _ in 0..3 {
            match (r.u() * 22.) as u32 {
                0..=3 => { let f = [Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming, Fmt::Podcast, Fmt::Documentary, Fmt::Review, Fmt::Compilation][(r.u() * 7.) as usize % 7]; let _ = sim::upload(&mut s, f, (r.u() * 12.) as usize, "", (r.u() * 24.) as usize); }
                4 | 5 => { let _ = sim::upload(&mut s, Fmt::Short, (r.u() * 12.) as usize, "", 0); }
                6 => { s.opts.ltype = (r.u() * 5.) as usize; s.opts.ldur = 0; s.opts.lboost = [r.u() < 0.5, r.u() < 0.5, r.u() < 0.5]; if extra::start_live(&mut s, 1, "").is_ok() { for _ in 0..1000 { if !extra::live_tick(&mut s) { break; } if r.u() < 0.02 { let _ = extra::live_act(&mut s, (r.u() * 3.) as usize); } } if s.live.is_some() { extra::end_live(&mut s); } } }
                7 => { let _ = sim::buy_upgrade(&mut s, (r.u() * 6.) as usize); }
                8 => { let _ = meta::hire(&mut s, (r.u() * 4.) as usize); }
                9 => { let _ = extra::buy_skill(&mut s, (r.u() * 4.) as usize); }
                10 => { let _ = extra::buy_decor(&mut s, (r.u() * 10.) as usize); }
                11 => { let _ = sim::apply_monetization(&mut s); }
                12 => { if let Some(e) = s.ev.iter().find(|e| e.s == 0).cloned() { if e.k == 3 { let _ = meta::career_reply(&mut s, e.id, (r.u() * e.ch.len() as f64) as usize); } else { let _ = meta::event_reply(&mut s, e.id, 1 + (r.u() * 2.) as u8); } } }
                13 => { if let Some(c) = s.cm.first().cloned() { let _ = comm::reply(&mut s, c.id, "thanks"); comm::like(&mut s, c.id); } }
                14 => { let _ = extra::season_claim(&mut s, (r.u() * 4.) as usize); }
                15 => { let _ = extra::rush_finish(&mut s, &[r.u(), r.u(), r.u(), r.u(), r.u()]); }
                16 => { let _ = extra::quiz_finish(&mut s, (r.u() * 6.) as u8); }
                17 => { extra::preset(&mut s, (r.u() * 3.) as usize); }
                18 => { s.opts.boost = [r.u() < 0.5; 4]; s.effort = (r.u() * 3.) as usize; }
                19 => { let _ = meta::tut_finish(&mut s, (r.u() * 7.) as usize); }
                20 => { if !s.vids.is_empty() { let i = (r.u() * s.vids.len() as f64) as usize % s.vids.len(); if r.u() < 0.1 { s.vids.remove(i); } } }
                _ => { let _ = meta::login(&mut s, day as u64 + 20_000); }
            }
        }
        if use_dev && day % 50 == 7 {
            for c in ["addcash 5k", "addsubs 2k", "viral", "views 10k", "monetize", "spawn drama", "spawn sponsor", "skip 24", "nocd", "heal", "hireall", "comments 5", "setday 1", "gear 3"] {
                let _ = dev::run(&mut s, c);
            }
        }
        for _ in 0..24 { sim::tick(&mut s); }
        assert!(all_finite(&s), "non-finite state on day {day} (seed {seed})");
        if day % 30 == 0 {
            save::repair(&mut s);
            if let Err(e) = save::validate(&s) { panic!("invalid state on day {day} (seed {seed}, cheats {}): {e}", s.cheats); }
            s.rev += 1;
            let txt = save::seal(&key, 1, 1000 + day as u64, "nonce", &s);
            let (_, back) = save::open(&key, &txt).unwrap_or_else(|e| panic!("save failed to reopen on day {day} (seed {seed}): {e}"));
            assert_eq!(back.subs, s.subs); assert_eq!(back.vids.len(), s.vids.len());
        }
    }
}

#[test] fn honest_play_never_breaks() { for seed in 1..=(if cfg!(debug_assertions) { 4 } else { 12 }) { play(seed, if cfg!(debug_assertions) { 400 } else { 900 }, false); } }
#[test] fn console_use_never_breaks() { for seed in 100..=(if cfg!(debug_assertions) { 103 } else { 108 }) { play(seed, if cfg!(debug_assertions) { 300 } else { 700 }, true); } }
