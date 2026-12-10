//! Sealed saves: encrypted with a keystream, authenticated with HMAC-SHA256, and sanity-checked on load.
//! Nothing on a device is truly cheat-proof, but a save that is edited, copied from another install,
//! rolled back or filled with impossible numbers is rejected.
use crate::state::State;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

type H = Hmac<Sha256>;
// Key material is split and masked so it is not a plain string in the binary.
const A: [u8; 16] = [0x5a, 0x13, 0xc8, 0x77, 0x21, 0xe4, 0x9b, 0x3d, 0x06, 0xaf, 0x52, 0xd1, 0x68, 0x84, 0x1f, 0xcb];
const B: [u8; 16] = [0x2e, 0x91, 0x4c, 0xf0, 0x73, 0x0a, 0xb5, 0x68, 0xd9, 0x37, 0x8e, 0x15, 0xa2, 0x4b, 0xe6, 0x7c];
const MASK: u8 = 0xa7;

#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Meta { #[serde(default)] pub cheats: u32, pub v: u32, pub slot: u8, pub rev: u64, pub name: String, pub subs: u64, pub day: u32, pub play: u64, pub saved: u64, pub nonce: String }

#[derive(Debug, PartialEq)]
pub enum SaveErr { Corrupt, Tampered, Implausible(String) }
impl std::fmt::Display for SaveErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self { SaveErr::Corrupt => write!(f, "file is damaged"), SaveErr::Tampered => write!(f, "file was modified"), SaveErr::Implausible(s) => write!(f, "impossible values ({s})") }
    }
}

pub fn derive_key(device: &[u8], slot: u8) -> [u8; 32] {
    let mut h = Sha256::new();
    for (a, b) in A.iter().zip(B.iter()) { h.update([a ^ b ^ MASK]); }
    h.update(device); h.update([slot]); h.update(b"ytsim.save.v3");
    h.finalize().into()
}
fn stream(key: &[u8; 32], nonce: &str, n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n + 32); let mut ctr = 0u64;
    while out.len() < n { let mut h = Sha256::new(); h.update(key); h.update(nonce.as_bytes()); h.update(ctr.to_le_bytes()); out.extend_from_slice(&h.finalize()); ctr += 1; }
    out.truncate(n); out
}
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn unhex(s: &str) -> Option<Vec<u8>> { if s.len() % 2 != 0 { return None; } (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect() }
fn mac(key: &[u8; 32], head: &str, body: &str) -> String {
    let mut m = <H as Mac>::new_from_slice(key).unwrap(); m.update(head.as_bytes()); m.update(b"\n"); m.update(body.as_bytes()); hex(&m.finalize().into_bytes())
}

pub fn seal(key: &[u8; 32], slot: u8, now: u64, nonce: &str, st: &State) -> String {
    let meta = Meta { cheats: st.cheats, v: 3, slot, rev: st.rev, name: st.ch.clone(), subs: st.subs, day: st.t / 24 + 1, play: st.play_secs, saved: now, nonce: nonce.into() };
    let head = serde_json::to_string(&meta).unwrap_or_default();
    let mut data = st.to_json().into_bytes();
    let ks = stream(key, nonce, data.len()); for (d, k) in data.iter_mut().zip(ks) { *d ^= k; }
    let body = hex(&data);
    format!("{head}\n{body}\n{}", mac(key, &head, &body))
}
/// Read only the header (for the slot list). Does not verify, so never trust it for gameplay.
pub fn peek(text: &str) -> Option<Meta> { serde_json::from_str(text.lines().next()?).ok() }

pub fn open(key: &[u8; 32], text: &str) -> Result<(Meta, State), SaveErr> {
    let mut l = text.lines();
    let (head, body, tag) = (l.next().ok_or(SaveErr::Corrupt)?, l.next().ok_or(SaveErr::Corrupt)?, l.next().ok_or(SaveErr::Corrupt)?);
    let meta: Meta = serde_json::from_str(head).map_err(|_| SaveErr::Corrupt)?;
    let want = mac(key, head, body);
    // constant-time-ish compare
    if want.len() != tag.len() || want.bytes().zip(tag.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) != 0 { return Err(SaveErr::Tampered); }
    let mut data = unhex(body).ok_or(SaveErr::Corrupt)?;
    let ks = stream(key, &meta.nonce, data.len()); for (d, k) in data.iter_mut().zip(ks) { *d ^= k; }
    let st = State::from_json(std::str::from_utf8(&data).map_err(|_| SaveErr::Corrupt)?).ok_or(SaveErr::Corrupt)?;
    if st.rev != meta.rev { return Err(SaveErr::Tampered); }
    validate(&st).map_err(SaveErr::Implausible)?;
    Ok((meta, st))
}

/// Reject states that could not have been reached by playing.
pub fn validate(s: &State) -> Result<(), String> {
    let fin = [s.hours, s.hrs_l, s.cash, s.mom, s.sf, s.lf, s.total_earned];
    if fin.iter().any(|x| !x.is_finite()) { return Err("not a number".into()); }
    if s.cheats == 0 && s.cash > s.total_earned + 25. * s.honors.len() as f64 + 1. { return Err("balance".into()); }
    if s.vids.iter().any(|v| v.t > s.t) { return Err("time".into()); }
    if s.vids.len() > 4000 || s.subs > 5_000_000_000 || s.views > 50_000_000_000_000 { return Err("size".into()); }
    if s.cheats == 0 && s.vids.iter().map(|v| v.views).sum::<u64>() != s.views && s.vids.len() < 4000 { /* videos may be removed later; only flag if videos claim more than total */
        if s.vids.iter().map(|v| v.views).sum::<u64>() > s.views { return Err("views".into()); } }
    if s.cheats == 0 && s.subs as f64 > s.views as f64 * 1.0 + 100_000. { return Err("subscribers".into()); }
    if s.cheats == 0 && s.hrs_l > s.hours + 1. { return Err("hours".into()); }
    Ok(())
}

/// Last-resort repair after a bug or crash: make the state safe to continue with.
pub fn repair(s: &mut State) {
    for x in [&mut s.hours, &mut s.hrs_l, &mut s.cash, &mut s.sf, &mut s.lf, &mut s.total_earned] { if !x.is_finite() { *x = 0.; } }
    if !s.mom.is_finite() { s.mom = 1.; }
    s.mom = s.mom.clamp(0.5, 1.5); s.cash = s.cash.min(s.total_earned + 25. * s.honors.len() as f64 + 1.).max(-1e9);
    s.hrs_l = s.hrs_l.min(s.hours);
    s.vids.truncate(2000); s.notes.truncate(30); s.hist.truncate(60);
    for v in s.vids.iter_mut() { for x in [&mut v.q, &mut v.ctr, &mut v.acc, &mut v.imp, &mut v.hr, &mut v.rv, &mut v.sg, &mut v.sl, &mut v.likes] { if !x.is_finite() { *x = 0.; } } if let Some(p) = v.p { if !p.is_finite() { v.p = None; } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim, Fmt};
    fn played() -> State { let mut s = State::new(7); for d in 0..40u32 { if d % 2 == 0 { let _ = sim::upload(&mut s, Fmt::Vlog, 1, "", 0); } for _ in 0..24 { sim::tick(&mut s); } } s.rev = 5; s }
    #[test] fn round_trip_and_tamper() {
        let k = derive_key(b"device-a", 1); let s = played();
        let txt = seal(&k, 1, 1000, "abc123", &s);
        let (m, back) = open(&k, &txt).unwrap(); assert_eq!(m.subs, s.subs); assert_eq!(back.views, s.views);
        // wrong device or slot
        assert_eq!(open(&derive_key(b"device-b", 1), &txt).unwrap_err(), SaveErr::Tampered);
        assert_eq!(open(&derive_key(b"device-a", 2), &txt).unwrap_err(), SaveErr::Tampered);
        // edited header
        let bad = txt.replacen("\"subs\":", "\"subs\":9", 1); assert!(open(&k, &bad).is_err());
        // flipped body byte
        let mut b: Vec<char> = txt.chars().collect(); let i = txt.find('\n').unwrap() + 10; b[i] = if b[i] == 'a' { 'b' } else { 'a' };
        assert!(open(&k, &b.into_iter().collect::<String>()).is_err());
    }
    #[test] fn impossible_values_rejected() {
        let mut s = played(); s.cash = 1e12; assert!(validate(&s).is_err());
        let mut s = played(); s.hours = f64::NAN; assert!(validate(&s).is_err()); repair(&mut s); assert!(validate(&s).is_ok());
    }
}
