//! Comments and replies, ported from the original game.
use crate::state::*;

const CT: [&str; 10] = ["First!", "Great video!", "Underrated channel", "Algorithm brought me here", "Do a part 2!", "lol", "Quality is insane", "This deserves more views", "Early gang", "Which mic do you use?"];
const UN: [&str; 8] = ["pixel", "nova", "duckfan", "toast", "zed", "mango", "kira", "blaze"];
const SUPER_TEXT: [&str; 5] = ["Keep it up!", "This one is for your coffee", "Best video yet", "Take my money", "Thanks for the content"];
const FAN_REPLY: [&str; 5] = ["Thanks for replying!", "You are the best!", "Love this channel", "Haha thanks", "Appreciate it!"];
pub const QUICK: [&str; 3] = ["Thanks for watching!", "Glad you liked it", "Appreciate you"];

/// A viewer comments on the video at index `vi`. Monetized channels sometimes get a Super Thanks tip.
pub fn add_comment(s: &mut State, vi: usize, text: Option<&str>) {
    let Some(v) = s.vids.get(vi) else { return };
    let vid = v.id;
    s.cid += 1;
    let u = format!("@{}{}", UN[(s.rng.u() * 8.) as usize % 8], 10 + (s.rng.u() * 89.) as u32);
    let x = text.map(String::from).unwrap_or_else(|| CT[(s.rng.u() * 10.) as usize % 10].to_string());
    let mut c = Comment { id: s.cid, v: vid, u, x, lc: (s.rng.u() * 6.) as u32, t: s.t, ..Default::default() };
    if s.mon && text.is_none() && s.rng.u() < 0.06 {
        let amt = [1., 1., 1., 2., 2., 3., 5., 10.][(s.rng.u() * 8.) as usize % 8];
        c.sp = amt; c.x = SUPER_TEXT[(s.rng.u() * 5.) as usize % 5].into();
        s.cash += amt; s.total_earned += amt; s.supers += amt;
    }
    s.cm.insert(0, c); s.cm.truncate(40);
}

/// Reply to a comment. The first reply to each comment earns a little subscriber progress.
pub fn reply(s: &mut State, id: u32, text: &str) -> Result<String, String> {
    let t = text.trim(); if t.is_empty() { return Err("Write a reply first".into()); }
    let Some(i) = s.cm.iter().position(|c| c.id == id) else { return Err("That comment is gone".into()) };
    if !s.cm[i].r { s.cm[i].r = true; s.rp += 1; s.sf += 0.3; }
    let liked_roll = s.rng.u() < 0.5; let answer = s.rng.u() < 0.45; let pick = (s.rng.u() * 5.) as usize % 5;
    let c = &mut s.cm[i];
    c.rep.push(Reply { x: t.chars().take(120).collect(), you: true, liked: false });
    if answer { let k = c.rep.len() - 1; if liked_roll { c.rep[k].liked = true; } c.rep.push(Reply { x: FAN_REPLY[pick].into(), you: false, liked: false }); }
    while c.rep.len() > 4 { c.rep.remove(0); }
    Ok(format!("Replied to {}", c.u))
}
pub fn like(s: &mut State, id: u32) { if let Some(c) = s.cm.iter_mut().find(|c| c.id == id) { c.lk = !c.lk; if c.lk { s.sf += 0.02; } } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim, Fmt};
    #[test] fn comments_and_replies() {
        let mut s = State::new(9); let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0);
        s.mon = true; for _ in 0..24 * 20 { sim::tick(&mut s); }
        for i in 0..10 { add_comment(&mut s, 0, Some(&format!("hello {i}"))); }
        assert!(!s.cm.is_empty() && s.cm.len() <= 40);
        let id = s.cm[0].id; let before = s.sf; assert!(reply(&mut s, id, "thanks").is_ok()); assert!(s.cm.iter().find(|c| c.id == id).unwrap().r); assert_eq!(s.rp, 1); let _ = before;
        assert!(reply(&mut s, id, "  ").is_err()); like(&mut s, id); assert!(s.cm.iter().find(|c| c.id == id).unwrap().lk);
        assert!(crate::save::validate(&s).is_ok());
    }
}
