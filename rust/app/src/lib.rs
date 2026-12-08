use slint::{Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, panic::{catch_unwind, AssertUnwindSafe}, path::PathBuf, rc::Rc, sync::atomic::{AtomicBool, Ordering}, time::{Duration, SystemTime, UNIX_EPOCH}};
use ytsim_core::{data::*, meta, save, sim, Fmt, State};

slint::include_modules!();
mod bridge;
mod store;
mod update;
use store::{Settings, Status, Store, SLOTS};
use update::Updater;

const FMTS: [Fmt; 4] = [Fmt::Short, Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming];
const ACCENTS: [(&str, u8, u8, u8); 5] = [("Red", 224, 43, 32), ("Blue", 47, 125, 246), ("Green", 34, 181, 115), ("Purple", 142, 92, 245), ("Orange", 255, 138, 31)];
static FULL: AtomicBool = AtomicBool::new(false);

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn commas(v: u64) -> String { let s = v.to_string(); let mut o = String::new(); for (i, c) in s.chars().rev().enumerate() { if i > 0 && i % 3 == 0 { o.push(','); } o.push(c); } o.chars().rev().collect() }
fn n(x: f64) -> String {
    if FULL.load(Ordering::Relaxed) { return commas(x.max(0.) as u64); }
    if x >= 1e9 { format!("{:.2}B", x / 1e9) } else if x >= 1e6 { format!("{:.2}M", x / 1e6) } else if x >= 1e4 { format!("{:.1}K", x / 1e3) } else { commas(x.max(0.) as u64) }
}
fn money(x: f64) -> String { if x.abs() >= 10_000. && !FULL.load(Ordering::Relaxed) { n(x) } else { format!("{:.2}", x) } }
fn item(title: impl Into<SharedString>, sub: impl Into<SharedString>) -> Item { Item { title: title.into(), sub: sub.into(), ..Default::default() } }
fn model(v: Vec<Item>) -> ModelRc<Item> { ModelRc::new(VecModel::from(v)) }
fn age_h(t: u32, now_t: u32) -> String { let h = now_t.saturating_sub(t); if h < 1 { "just now".into() } else if h < 48 { format!("{h}h ago") } else { format!("{}d ago", h / 24) } }
fn ago(secs: u64) -> String { let d = now().saturating_sub(secs); if d < 90 { "just now".into() } else if d < 5400 { format!("{} min ago", d / 60) } else if d < 172_800 { format!("{} h ago", d / 3600) } else { format!("{} days ago", d / 86400) } }
fn played(s: u64) -> String { if s < 3600 { format!("{} min", s / 60) } else { format!("{:.1} h", s as f64 / 3600.) } }

struct App_ {
    st: State, slot: usize, store: Store, set: Settings, up: Updater, status: String, toast_until: u64,
    fmt: usize, topic: usize, slot_msg: String, pending: Option<(char, usize, u64)>, wipe_at: u64, crash_text: String,
    settings_from: i32, snapshot: Option<State>, last_save: u64, safe_mode: bool,
}

fn theme(ui: &App, set: &Settings) {
    let p = ui.global::<P>();
    let a = ACCENTS[set.accent.min(4)];
    p.set_red(Color::from_rgb_u8(a.1, a.2, a.3));
    if set.amoled { p.set_bg(Color::from_rgb_u8(0, 0, 0)); p.set_card(Color::from_rgb_u8(18, 18, 20)); p.set_card2(Color::from_rgb_u8(30, 30, 33)); p.set_nav(Color::from_rgb_u8(0, 0, 0)); }
    else { p.set_bg(Color::from_rgb_u8(15, 15, 15)); p.set_card(Color::from_rgb_u8(28, 28, 30)); p.set_card2(Color::from_rgb_u8(39, 39, 41)); p.set_nav(Color::from_rgb_u8(21, 21, 23)); }
    p.set_dur(if set.anim { Duration::from_millis(260) } else { Duration::from_millis(0) });
    ui.set_s_accent(set.accent as i32); ui.set_s_amoled(set.amoled); ui.set_s_anim(set.anim); ui.set_s_full(set.full_nums);
    ui.set_s_autosave(set.autosave as i32); ui.set_s_autoupd(set.auto_update);
    FULL.store(set.full_nums, Ordering::Relaxed);
}

fn slot_items(a: &App_) -> Vec<Item> {
    (1..=SLOTS).map(|i| {
        let info = a.store.info(i);
        let (tag, col) = match &info.status { Status::Empty => ("Empty".to_string(), Color::from_rgb_u8(154, 154, 159)), Status::Verified => ("Verified".into(), Color::from_rgb_u8(61, 220, 132)),
            Status::Recovered => ("Restored from backup".into(), Color::from_rgb_u8(255, 201, 60)), Status::Damaged => ("Damaged. Cannot be opened".into(), Color::from_rgb_u8(255, 90, 80)),
            Status::Modified(e) => (format!("Rejected: {e}"), Color::from_rgb_u8(255, 90, 80)) };
        let (title, sub) = match &info.meta { Some(m) => (format!("Slot {i} · {}", m.name), format!("{} subscribers · Day {} · played {} · saved {}", n(m.subs as f64), m.day, played(m.play), ago(m.saved))),
            None => (format!("Slot {i}"), "Nothing saved here yet".into()) };
        Item { title: title.into(), sub: sub.into(), flag: info.meta.is_some(), col, tag: tag.into(), ..Default::default() }
    }).collect()
}

fn refresh(ui: &App, a: &App_) {
    let s = &a.st;
    ui.set_channel(s.ch.clone().into());
    let handle: String = s.ch.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    ui.set_handle(format!("@{}", if handle.is_empty() { "channel".into() } else { handle }).into());
    ui.set_subs(n(s.subs as f64).into()); ui.set_views(n(s.views as f64).into()); ui.set_hours(n(s.hours).into());
    ui.set_cash(money(s.cash).into()); ui.set_rank(format!("#{}", meta::rank(s)).into());
    ui.set_streak(if s.streak > 0 { format!("🔥 {} day streak", s.streak) } else { String::new() }.into());
    ui.set_rate(s.rate as i32); ui.set_status(a.status.clone().into());
    ui.set_version(format!("Version {} (build {})", bridge::version_name(), bridge::version_code()).into());
    ui.set_menu_ver(format!("Version {}", bridge::version_name()).into());
    ui.set_quality(format!("{:.0} / 100", sim::expected_quality(s, FMTS[a.fmt])).into());
    let cd = sim::cooldown(s, a.fmt == 0);
    ui.set_cooldown(if cd > 0 { format!("Next upload of this kind in {cd} game hours") } else { "Ready to upload".into() }.into());
    ui.set_fmt(a.fmt as i32); ui.set_topic(a.topic as i32);

    ui.set_videos(model(s.vids.iter().take(25).map(|v| {
        let col = Color::from_hsva((v.topic as f32 * 30. + 10.) % 360., 0.65, 0.85, 1.0);
        Item { title: v.title.clone().into(), sub: format!("{} views · {} {}", n(v.views as f64), age_h(v.t, s.t), if v.viral { "· 🔥 viral" } else { "" }).into(),
            frac: (v.q / 100.) as f32, flag: v.viral, col, tag: if v.fmt.is_short() { "SHORT".into() } else { format!("{}:00", v.len as u32).into() } }
    }).collect()));
    ui.set_goals(model(meta::goals(s).into_iter().map(|g| { let d = g.have >= g.need;
        Item { title: g.text.into(), sub: format!("{} / {}", n(g.have.min(g.need)), n(g.need)).into(), frac: (g.have / g.need) as f32, flag: d, ..Default::default() } }).collect()));
    ui.set_notes(model(s.notes.iter().take(8).map(|(t, x)| item(format!("Day {} · {x}", t / 24 + 1), "")).collect()));
    ui.set_gear(model(UPGRADES.iter().enumerate().map(|(i, (name, c))| Item { title: (*name).into(),
        sub: "Raises video quality and ad pay".into(), flag: s.up[i], tag: if s.up[i] { "Owned".into() } else { format!("${c}").into() }, ..Default::default() }).collect()));
    ui.set_team(model(meta::HIRES.iter().enumerate().map(|(i, (name, c, fx))| { let has = [s.team.ed, s.team.ta, s.team.cm, s.team.ag][i];
        Item { title: (*name).into(), sub: format!("{fx} · wage ${:.0}/month", c * 0.15).into(), flag: has, tag: if has { "Hired".into() } else { format!("${c}").into() }, ..Default::default() } }).collect()));
    let elig = s.eligible && s.applied_at == 0 && !s.mon;
    ui.set_earn(model(vec![if s.mon { item("Monetization", "Approved. New videos earn ad money.") }
        else if s.applied_at > 0 { item("Monetization", "Application under review (about a day)") }
        else { Item { title: "Monetization".into(), sub: format!("Needs 500 subs ({}), 3,000 public watch hours ({}) and 3 uploads in 90 days", n(s.subs as f64), n(s.hrs_l)).into(), tag: if elig { "Apply".into() } else { "".into() }, ..Default::default() } }]));
    ui.set_honors(model(meta::HONORS.iter().map(|h| { let on = s.honors.iter().any(|x| x == h.0); Item { title: h.1.into(), sub: h.2.into(), flag: on, ..Default::default() } }).collect()));
    ui.set_board(model(meta::leaderboard(s).into_iter().enumerate().map(|(i, (name, subs, me))| Item { title: format!("{}. {}{}", i + 1, name, if me { " (you)" } else { "" }).into(), sub: n(subs).into(), flag: me, ..Default::default() }).collect()));

    // menu
    let last = a.set.last_slot; let li = if last > 0 { Some(a.store.info(last)) } else { None };
    let can = li.as_ref().map_or(false, |i| matches!(i.status, Status::Verified | Status::Recovered));
    ui.set_can_continue(can);
    ui.set_menu_sub(match (&li, can) { (Some(i), true) => i.meta.as_ref().map(|m| format!("{} · {} subs · Day {}", m.name, n(m.subs as f64), m.day)).unwrap_or_default(), _ => String::new() }.into());
    ui.set_slots(model(slot_items(a)));
    ui.set_slot_msg(a.slot_msg.clone().into());
    ui.set_crash_log(a.crash_text.clone().into());
    ui.set_confirm_wipe(a.wipe_at > now());

    // updater
    let u = &a.up;
    ui.set_upd(if u.dialog { 2 } else if u.banner() { 1 } else { 0 });
    if let Some(i) = &u.info {
        let cur = bridge::version_name();
        ui.set_upd_can_update(!u.history_view);
        ui.set_upd_title(if u.history_view { format!("You have {cur}") } else { format!("Version {}  ({} → {})", i.name, cur, i.name) }.into());
        let mb = if i.size > 0 { format!(" · {:.1} MB download", i.size as f64 / 1e6) } else { String::new() };
        ui.set_upd_sub(format!("{} → {}{}", cur, i.name, mb).into());
        let newest = i.versions.first();
        let mut notes = i.notes.clone();
        if let Some(v) = newest { if !v.items.is_empty() { notes += "\n\nHighlights\n"; for it in v.items.iter().take(5) { notes += &format!("• {it}\n"); } } }
        notes += "\nYour save is kept. The app downloads the update, checks it, then asks Android to install it. Nothing is installed without your confirmation.";
        ui.set_upd_notes(notes.into());
        ui.set_upd_items(model(i.versions.iter().map(|v| Item { title: format!("{}  ·  {}", v.v, v.d).into(), tag: v.t.clone().into(),
            sub: v.items.iter().map(|x| format!("• {x}")).collect::<Vec<_>>().join("\n").into(), flag: update::cmp_ver(&v.v, &cur) == std::cmp::Ordering::Greater && !u.history_view, ..Default::default() }).collect()));
    }
    ui.set_upd_msg(u.msg.clone().into()); ui.set_upd_frac(u.frac); ui.set_upd_busy(u.busy()); ui.set_upd_btn(u.button().into());
    ui.set_toast(if a.toast_until > now() { a.status.clone() } else { String::new() }.into());
}

fn say(a: &mut App_, msg: impl Into<String>) { a.status = msg.into(); a.toast_until = now() + 3; }

fn do_save(a: &mut App_) {
    if a.slot == 0 { return; }
    let t = now();
    save::repair(&mut a.st);
    match a.store.save(a.slot, &mut a.st, t) { Ok(()) => { a.last_save = t; a.snapshot = Some(a.st.clone()); }
        Err(e) => { if let Some(s) = &a.snapshot { if a.st.rev < s.rev { a.st = s.clone(); } } say(a, format!("Could not save: {e}")); } }
}

fn start_game(a: &mut App_, ui: &App, slot: usize, mut st: State) {
    let h = meta::away(&mut st, now());
    a.st = st; a.slot = slot; a.set.last_slot = slot; a.store.save_settings(&a.set); a.snapshot = Some(a.st.clone());
    if let Some(m) = meta::login(&mut a.st, now() / 86400) { say(a, m); } else if h > 0 { say(a, format!("While you were away: {h} game hours passed")); }
    a.slot_msg.clear(); do_save(a); ui.set_page(0); ui.set_screen(1);
}

pub fn run(dir: PathBuf) {
    store::install_panic_hook(dir.clone());
    let store = Store::new(dir);
    let boots = store.boot();
    let set = store.settings();
    let crash_text = store.crash_log();
    let mut a = App_ { st: State::new(1), slot: 0, store, set, up: Updater::new(), status: String::new(), toast_until: 0, fmt: 1, topic: 0, slot_msg: String::new(),
        pending: None, wipe_at: 0, crash_text: String::new(), settings_from: 0, snapshot: None, last_save: 0, safe_mode: boots >= 3 };
    if a.safe_mode { say(&mut a, "Safe mode: the game closed unexpectedly several times. Check Settings, Data and safety."); }
    else if !crash_text.is_empty() { say(&mut a, "The game recovered from an earlier crash"); }
    let nt = now(); if a.set.auto_update { a.up.check(false, nt); }

    let ui = App::new().unwrap();
    theme(&ui, &a.set);
    ui.set_formats(ModelRc::new(VecModel::from(FORMATS.iter().map(|f| SharedString::from(f.0)).collect::<Vec<_>>())));
    ui.set_topics(ModelRc::new(VecModel::from(TOPICS.iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>())));
    ui.set_rates(ModelRc::new(VecModel::from(meta::RATES.iter().map(|r| SharedString::from(r.0)).collect::<Vec<_>>())));
    ui.set_accents(ModelRc::new(VecModel::from(ACCENTS.iter().map(|x| SharedString::from(x.0)).collect::<Vec<_>>())));
    let app = Rc::new(RefCell::new(a));
    refresh(&ui, &app.borrow());
    let w = ui.as_weak();

    macro_rules! cb { ($reg:ident, |$a:ident, $ui:ident, $($p:ident),*| $body:block) => {{ let (app, w) = (app.clone(), w.clone());
        ui.$reg(move |$($p),*| { let $ui = w.unwrap(); { let $a = &mut *app.borrow_mut(); $body } refresh(&$ui, &app.borrow()); }); }}; }

    cb!(on_menu_start, |a, ui,| { let l = a.set.last_slot;
        match if l > 0 { a.store.load(l).ok() } else { None } { Some((st, rec)) => { start_game(a, &ui, l, st); if rec { say(a, "Your save was restored from its backup"); } }
            None => { a.slot_msg = "Pick a slot for your new channel".into(); ui.set_slot_mode(1); ui.set_screen(3); } } });
    cb!(on_menu_load, |a, ui,| { a.slot_msg.clear(); a.pending = None; ui.set_slot_mode(0); ui.set_screen(2); });
    cb!(on_menu_new, |a, ui,| { a.slot_msg.clear(); a.pending = None; ui.set_slot_mode(1); ui.set_screen(3); });
    cb!(on_menu_settings, |a, ui,| { a.settings_from = ui.get_screen(); ui.set_screen(4); });
    cb!(on_back, |a, ui,| { let to = if ui.get_screen() == 4 && a.settings_from == 1 { 1 } else { 0 }; ui.set_screen(to); });
    cb!(on_to_menu, |a, ui,| { do_save(a); ui.set_screen(0); });
    cb!(on_slot_pick, |a, ui, i, name| { let i = i as usize; let t = now();
        if ui.get_screen() == 2 {
            match a.store.load(i) { Ok((st, rec)) => { start_game(a, &ui, i, st); if rec { say(a, "Your save was restored from its backup"); } }
                Err(e) => a.slot_msg = if e == "Empty" { "Nothing in this slot".into() } else { format!("Slot {i} could not be opened: {e}. Nothing was changed.") } }
        } else {
            let used = a.store.info(i).status != Status::Empty;
            if used && !matches!(a.pending, Some(('n', s, until)) if s == i && until > t) { a.pending = Some(('n', i, t + 6)); a.slot_msg = format!("Slot {i} already has a channel. Tap it again to replace it."); }
            else { a.pending = None; let seed = t.wrapping_mul(6364136223846793005) ^ 0x9E3779B97F4A7C15; let mut st = State::new(seed);
                let nm = name.trim(); st.ch = if nm.is_empty() { "My Channel".into() } else { nm.chars().take(30).collect() };
                a.store.delete(i); start_game(a, &ui, i, st); }
        } });
    cb!(on_slot_delete, |a, ui, i| { let i = i as usize; let t = now();
        if matches!(a.pending, Some(('d', s, until)) if s == i && until > t) { a.store.delete(i); a.pending = None; a.slot_msg = format!("Slot {i} deleted"); if a.set.last_slot == i { a.set.last_slot = 0; a.store.save_settings(&a.set); } if a.slot == i { a.slot = 0; } }
        else { a.pending = Some(('d', i, t + 6)); a.slot_msg = format!("Tap the bin again to delete slot {i} for good"); } });
    cb!(on_upload, |a, ui, f, t, title| { let th = (a.st.vids.len() * 7) % NTH; let r = sim::upload(&mut a.st, FMTS[f as usize % 4], t as usize, title.as_str(), th);
        match r { Ok(id) => { let q = a.st.vids.iter().find(|v| v.id == id).map(|v| v.q).unwrap_or(0.); say(a, if q > 70. { "Great video uploaded!" } else if q > 40. { "Video uploaded!" } else { "Uploaded... meh quality" }); }
            Err(e) => say(a, e) } do_save(a); });
    cb!(on_act, |a, ui, sec, i| { let r = match sec { 0 => sim::buy_upgrade(&mut a.st, i as usize), 1 => meta::hire(&mut a.st, i as usize),
        _ => if sim::apply_monetization(&mut a.st) { a.st.note("You applied for monetization"); Ok(()) } else { Err("Not eligible yet".into()) } };
        match r { Err(e) => say(a, e), Ok(()) => say(a, "Done") } do_save(a); });
    cb!(on_pick, |a, ui, k, i| { if k == 0 { a.fmt = i as usize % 4 } else { a.topic = i as usize % 12 } });
    cb!(on_set_rate, |a, ui, i| { a.st.rate = i as usize % 4; });
    cb!(on_rename, |a, ui, name| { let t = name.trim(); if !t.is_empty() { a.st.ch = t.chars().take(30).collect(); say(a, "Channel renamed"); do_save(a); } });
    cb!(on_setting, |a, ui, k, v| { match k { 0 => a.set.accent = v as usize % 5, 1 => a.set.amoled = v == 1, 2 => a.set.anim = v == 1, 3 => a.set.full_nums = v == 1,
        4 => a.set.autosave = v as usize % 3, 5 => a.set.auto_update = v == 1, 9 => { do_save(a); say(a, "Saved"); } _ => {} }
        a.store.save_settings(&a.set); theme(&ui, &a.set); });
    cb!(on_show_crash, |a, ui,| { let t = a.store.crash_log(); a.crash_text = if t.is_empty() { "No crashes recorded".into() } else { t.chars().rev().take(1500).collect::<Vec<_>>().into_iter().rev().collect() }; });
    cb!(on_clear_crash, |a, ui,| { a.store.clear_crash_log(); a.crash_text.clear(); say(a, "Crash log cleared"); });
    cb!(on_wipe, |a, ui,| { let t = now(); if a.wipe_at > t { for i in 1..=SLOTS { a.store.delete(i); } a.slot = 0; a.set.last_slot = 0; a.store.save_settings(&a.set); a.wipe_at = 0; say(a, "All saves deleted"); } else { a.wipe_at = t + 6; } });
    cb!(on_history, |a, ui,| { a.up.history(now()); });
    cb!(on_check_update, |a, ui,| { a.up.check(true, now()); });
    cb!(on_upd_start, |a, ui,| { a.up.start(); });
    cb!(on_upd_later, |a, ui,| { a.up.later(); });
    cb!(on_upd_open, |a, ui,| { a.up.dialog = true; ui.set_upd_tab(0); });

    // game clock, autosave, updater polling
    let timer = Timer::default();
    { let (app, w) = (app.clone(), w.clone()); let acc = Cell::new(0.0f64); let beat = Cell::new(0u32);
      timer.start(TimerMode::Repeated, Duration::from_millis(400), move || {
        let ui = w.unwrap(); let mut a = app.borrow_mut(); let t = now();
        let mut ticks = 0;
        if ui.get_screen() == 1 && a.slot > 0 {
            acc.set(acc.get() + 0.4 / meta::RATES[a.st.rate.min(3)].1);
            while acc.get() >= 1. && ticks < 50 {
                acc.set(acc.get() - 1.); ticks += 1;
                let ok = catch_unwind(AssertUnwindSafe(|| sim::tick(&mut a.st))).is_ok();
                if !ok { // fail-safe: go back to the last good snapshot and repair it
                    if let Some(s) = a.snapshot.clone() { a.st = s; } save::repair(&mut a.st); a.st.note("The game hit an error and went back to your last save"); break; }
            }
            if t >= a.last_save + a.set.autosave_secs() { do_save(&mut a); }
        }
        let changed = a.up.poll(ui.get_screen() == 1);
        beat.set(beat.get() + 1);
        if beat.get() == 38 { a.store.healthy(); }
        if beat.get() % 5 == 0 && ui.get_screen() == 1 { a.st.play_secs += 2; }
        if a.set.auto_update && t > a.up.last_check + 120 && a.up.phase == update::Phase::Idle { a.up.check(false, t); }
        if ticks > 0 || changed || beat.get() % 5 == 0 || a.toast_until + 1 > t { refresh(&ui, &a); }
      }); }
    ui.run().unwrap();
    let mut a = app.borrow_mut(); do_save(&mut a);
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().unwrap_or_else(|| PathBuf::from("."));
    slint::android::init(app).unwrap();
    run(dir);
}
