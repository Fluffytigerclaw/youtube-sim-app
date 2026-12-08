use slint::{Color, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc, time::{Duration, SystemTime, UNIX_EPOCH}};
use ytsim_core::{data::*, meta, sim, Fmt, State};

slint::include_modules!();
mod bridge;
mod update;
use update::Updater;

const FMTS: [Fmt; 4] = [Fmt::Short, Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming];

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn n(x: f64) -> String {
    if x >= 1e9 { format!("{:.2}B", x / 1e9) } else if x >= 1e6 { format!("{:.2}M", x / 1e6) }
    else if x >= 1e4 { format!("{:.1}K", x / 1e3) } else { let v = x as u64; let s = v.to_string(); let mut o = String::new(); for (i, c) in s.chars().rev().enumerate() { if i > 0 && i % 3 == 0 { o.push(','); } o.push(c); } o.chars().rev().collect() }
}
fn money(x: f64) -> String { if x.abs() >= 10_000. { n(x) } else { format!("{:.2}", x) } }
fn item(title: impl Into<SharedString>, sub: impl Into<SharedString>) -> Item { Item { title: title.into(), sub: sub.into(), ..Default::default() } }
fn model(v: Vec<Item>) -> ModelRc<Item> { ModelRc::new(VecModel::from(v)) }
fn age(t: u32, now_t: u32) -> String { let h = now_t.saturating_sub(t); if h < 1 { "just now".into() } else if h < 48 { format!("{h}h ago") } else { format!("{}d ago", h / 24) } }

struct App_ { st: State, up: Updater, toast_until: u64, status: String, fmt: usize, topic: usize, dir: PathBuf }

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
    ui.set_quality(format!("{:.0} / 100", sim::expected_quality(s, FMTS[a.fmt])).into());
    let cd = sim::cooldown(s, a.fmt == 0);
    ui.set_cooldown(if cd > 0 { format!("Next upload of this kind in {cd} game hours") } else { "Ready to upload".into() }.into());
    ui.set_fmt(a.fmt as i32); ui.set_topic(a.topic as i32);

    ui.set_videos(model(s.vids.iter().take(25).map(|v| {
        let col = Color::from_hsva((v.topic as f32 * 30. + 10.) % 360., 0.65, 0.85, 1.0);
        Item { title: v.title.clone().into(), sub: format!("{} views · {} {}", n(v.views as f64), age(v.t, s.t), if v.viral { "· 🔥 viral" } else { "" }).into(),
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
    ui.set_earn(model(vec![if s.mon { Item { title: "Monetization".into(), sub: "Approved. New videos earn ad money.".into(), ..Default::default() } }
        else if s.applied_at > 0 { Item { title: "Monetization".into(), sub: "Application under review (about a day)".into(), ..Default::default() } }
        else { Item { title: "Monetization".into(), sub: format!("Needs 500 subs ({}), 3,000 public watch hours ({}) and 3 uploads in 90 days", n(s.subs as f64), n(s.hrs_l)).into(), tag: if elig { "Apply".into() } else { "".into() }, ..Default::default() } }]));
    ui.set_honors(model(meta::HONORS.iter().map(|h| { let on = s.honors.iter().any(|x| x == h.0); Item { title: h.1.into(), sub: h.2.into(), flag: on, ..Default::default() } }).collect()));
    ui.set_board(model(meta::leaderboard(s).into_iter().enumerate().map(|(i, (name, subs, me))| Item { title: format!("{}. {}{}", i + 1, name, if me { " (you)" } else { "" }).into(), sub: n(subs).into(), flag: me, ..Default::default() }).collect()));

    let u = &a.up;
    ui.set_upd(if u.dialog { 2 } else if u.banner() { 1 } else { 0 });
    if let Some(i) = &u.info { ui.set_upd_title(format!("Version {}", i.name).into()); ui.set_upd_notes(i.notes.clone().into()); ui.set_upd_log(i.log.clone().into()); }
    ui.set_upd_msg(u.msg.clone().into()); ui.set_upd_frac(u.frac); ui.set_upd_busy(u.busy()); ui.set_upd_show_log(u.show_log); ui.set_upd_btn(u.button().into());
    ui.set_toast(if a.toast_until > now() { a.status.clone() } else { String::new() }.into());
}

fn save(a: &mut App_) { a.st.last_real = now(); let _ = std::fs::write(a.dir.join("save.json"), a.st.to_json()); }
fn say(a: &mut App_, msg: impl Into<String>) { a.status = msg.into(); a.toast_until = now() + 3; }

pub fn run(dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let seed = now().wrapping_mul(2862933555777941757) ^ 0x9E3779B97F4A7C15;
    let mut st = std::fs::read_to_string(dir.join("save.json")).ok().and_then(|j| State::from_json(&j)).unwrap_or_else(|| State::new(seed));
    let h = meta::away(&mut st, now());
    let mut app = App_ { st, up: Updater::new(), toast_until: 0, status: String::new(), fmt: 1, topic: 0, dir };
    if let Some(m) = meta::login(&mut app.st, now() / 86400) { say(&mut app, m); }
    else if h > 0 { say(&mut app, format!("While you were away: {h} game hours passed")); }
    let nt = now(); app.up.check(false, nt);

    let ui = App::new().unwrap();
    ui.set_formats(ModelRc::new(VecModel::from(FORMATS.iter().map(|f| SharedString::from(f.0)).collect::<Vec<_>>())));
    ui.set_topics(ModelRc::new(VecModel::from(TOPICS.iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>())));
    ui.set_rates(ModelRc::new(VecModel::from(meta::RATES.iter().map(|r| SharedString::from(r.0)).collect::<Vec<_>>())));
    let app = Rc::new(RefCell::new(app));
    refresh(&ui, &app.borrow());
    let w = ui.as_weak();

    macro_rules! cb { ($reg:ident, |$a:ident, $($p:ident),*| $body:block) => {{ let (app, w) = (app.clone(), w.clone());
        ui.$reg(move |$($p),*| { let ui = w.unwrap(); { let $a = &mut *app.borrow_mut(); $body } refresh(&ui, &app.borrow()); }); }}; }
    cb!(on_upload, |a, f, t, title| { let th = (a.st.vids.len() * 7) % NTH; let r = sim::upload(&mut a.st, FMTS[f as usize % 4], t as usize, title.as_str(), th);
        match r { Ok(id) => { let q = a.st.vids.iter().find(|v| v.id == id).map(|v| v.q).unwrap_or(0.); say(a, if q > 70. { "Great video uploaded!" } else if q > 40. { "Video uploaded!" } else { "Uploaded... meh quality" }); }
            Err(e) => say(a, e) } save(a); });
    cb!(on_act, |a, sec, i| { let r = match sec { 0 => sim::buy_upgrade(&mut a.st, i as usize), 1 => meta::hire(&mut a.st, i as usize),
        _ => if sim::apply_monetization(&mut a.st) { a.st.note("You applied for monetization"); Ok(()) } else { Err("Not eligible yet".into()) } };
        if let Err(e) = r { say(a, e); } else { say(a, "Done"); } save(a); });
    cb!(on_pick, |a, k, i| { if k == 0 { a.fmt = i as usize % 4 } else { a.topic = i as usize % 12 } });
    cb!(on_set_rate, |a, i| { a.st.rate = i as usize % 4; });
    cb!(on_rename, |a, name| { let t = name.trim(); if !t.is_empty() { a.st.ch = t.chars().take(30).collect(); say(a, "Channel renamed"); } });
    cb!(on_check_update, |a,| { a.up.check(true, now()); });
    cb!(on_upd_start, |a,| { a.up.start(); });
    cb!(on_upd_later, |a,| { a.up.later(); });
    cb!(on_upd_open, |a,| { a.up.dialog = true; });
    cb!(on_upd_toggle_log, |a,| { a.up.show_log = !a.up.show_log; });

    // game clock + updater polling
    let timer = Timer::default();
    { let (app, w) = (app.clone(), w.clone()); let acc = Cell::new(0.0f64); let tick_n = Cell::new(0u32);
      timer.start(TimerMode::Repeated, Duration::from_millis(400), move || {
        let mut a = app.borrow_mut();
        acc.set(acc.get() + 0.4 / meta::RATES[a.st.rate.min(3)].1);
        let mut ticks = 0; while acc.get() >= 1. && ticks < 50 { acc.set(acc.get() - 1.); sim::tick(&mut a.st); ticks += 1; }
        let live = false; let changed = a.up.poll(live);
        tick_n.set(tick_n.get() + 1);
        let t = now();
        if tick_n.get() % 25 == 0 { save(&mut a); }
        if t > a.up.last_check + 120 && a.up.phase == update::Phase::Idle { a.up.check(false, t); }
        if ticks > 0 || changed || tick_n.get() % 5 == 0 || a.toast_until + 1 > t { refresh(&w.unwrap(), &a); }
      }); }
    ui.run().unwrap();
    save(&mut app.borrow_mut());
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().unwrap_or_else(|| PathBuf::from("."));
    slint::android::init(app).unwrap();
    run(dir);
}
