use slint::{Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, panic::{catch_unwind, AssertUnwindSafe}, path::PathBuf, rc::Rc, sync::atomic::{AtomicBool, Ordering}, time::{Duration, SystemTime, UNIX_EPOCH}};
use ytsim_core::{comm, data::*, extra, meta, save, sim, Fmt, State};

slint::include_modules!();
mod bridge;
mod store;
mod update;
use store::{Settings, Status, Store, SLOTS};
use update::Updater;

const FMTS: [Fmt; 4] = [Fmt::Short, Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming];
const ACCENTS: [(&str, u8, u8, u8); 6] = [("Red", 255, 0, 0), ("Blue", 6, 95, 212), ("Green", 29, 185, 84), ("Purple", 142, 68, 255), ("Orange", 255, 140, 0), ("Pink", 255, 45, 135)];
static FULL: AtomicBool = AtomicBool::new(false);

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn commas(v: u64) -> String { let s = v.to_string(); let mut o = String::new(); for (i, c) in s.chars().rev().enumerate() { if i > 0 && i % 3 == 0 { o.push(','); } o.push(c); } o.chars().rev().collect() }
fn n(x: f64) -> String {
    if FULL.load(Ordering::Relaxed) { return commas(x.max(0.) as u64); }
    if x >= 1e9 { format!("{:.2}B", x / 1e9) } else if x >= 1e6 { format!("{:.2}M", x / 1e6) } else if x >= 1e4 { format!("{:.1}K", x / 1e3) } else { commas(x.max(0.) as u64) }
}
fn ymd(secs: u64) -> (i32, u32) {
    let z = (secs / 86400) as i64 + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + (m <= 2) as i64) as i32, m as u32)
}
fn strs(v: Vec<String>) -> ModelRc<SharedString> { ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>())) }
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
    cm_filter: usize, reply_id: u32, h_filter: usize, rush: Option<(u8, [f64; 5], f64)>, quiz: Option<(Vec<usize>, Vec<Vec<usize>>, usize, u8)>, arc_msg: String, arc_mode: u8, open_vid: Option<u32>, vd_confirm: u64, dev_open: bool, dev_log: Vec<String>, home_tab: usize, filter: usize, query: String, c_filter: usize, c_sort: usize, cquery: String, last_cash: f64, cash_up_until: u64,
}

fn theme(ui: &App, set: &Settings) {
    let p = ui.global::<P>();
    let a = ACCENTS[set.accent.min(5)];
    p.set_red(Color::from_rgb_u8(a.1, a.2, a.3));
    p.set_theme(set.theme as i32); p.set_amoled(set.amoled);
    p.set_dur(if set.anim { 260 } else { 0 });
    ui.set_s_theme(set.theme as i32); ui.set_s_accent(set.accent as i32); ui.set_s_amoled(set.amoled); ui.set_s_anim(set.anim); ui.set_s_full(set.full_nums);
    ui.set_s_autosave(set.autosave as i32); ui.set_s_autoupd(set.auto_update);
    FULL.store(set.full_nums, Ordering::Relaxed);
}

fn slot_items(a: &App_) -> Vec<Item> {
    (1..=SLOTS).map(|i| {
        let info = a.store.info(i);
        let (tag, col) = match &info.status { Status::Empty => ("Empty".to_string(), Color::from_rgb_u8(154, 154, 159)), Status::Verified => (if info.meta.as_ref().map_or(false, |m| m.cheats > 0) { "Verified · cheats used" } else { "Verified" }.into(), Color::from_rgb_u8(61, 220, 132)),
            Status::Recovered => ("Restored from backup".into(), Color::from_rgb_u8(255, 201, 60)), Status::Damaged => ("Damaged. Cannot be opened".into(), Color::from_rgb_u8(255, 90, 80)),
            Status::Modified(e) => (format!("Rejected: {e}"), Color::from_rgb_u8(255, 90, 80)) };
        let (title, sub) = match &info.meta { Some(m) => (format!("Slot {i} · {}", m.name), format!("{} subscribers · Day {} · played {} · saved {}", n(m.subs as f64), m.day, played(m.play), ago(m.saved))),
            None => (format!("Slot {i}"), "Nothing saved here yet".into()) };
        Item { title: title.into(), sub: sub.into(), flag: info.meta.is_some(), col, tag: tag.into(), ..Default::default() }
    }).collect()
}

fn topic_col(t: usize) -> Color { Color::from_hsva((t as f32 * 30. + 8.) % 360., 0.72, 0.9, 1.0) }
fn clen(v: &ytsim_core::Video) -> String { if v.live { format!("{}:00", v.len as u32) } else if v.fmt.is_short() { "0:30".into() } else { format!("{}:00", v.len as u32) } }
fn vitem(v: &ytsim_core::Video, now_t: u32, likes: bool) -> Item {
    let meta = if likes { format!("{} views · {} likes", n(v.views as f64), n(v.likes)) } else { format!("{} views · {}{}", n(v.views as f64), age_h(v.t, now_t), if v.live { " · Live" } else { "" }) };
    Item { title: v.title.clone().into(), sub: meta.into(), frac: (v.q / 100.) as f32, flag: v.viral || v.q >= 70., col: topic_col(v.topic), tag: clen(v).into(),
        big: TOPICS[v.topic % 12].to_uppercase().into(), kind: if v.live { 2 } else if v.fmt.is_short() { 1 } else { 0 }, id: v.id as i32, ..Default::default() }
}
fn quality_label(q: f64) -> &'static str { if q < 30. { "Rough" } else if q < 50. { "Okay" } else if q < 65. { "Decent" } else if q < 80. { "Good" } else if q < 92. { "Great" } else { "Masterpiece" } }
fn chart(h: &[u64]) -> String {
    let h: Vec<f64> = h.iter().rev().take(48).rev().map(|x| *x as f64).collect();
    if h.len() < 2 { return "M 0 38 L 100 38".into(); }
    let mx = h.iter().cloned().fold(1., f64::max);
    h.iter().enumerate().map(|(i, v)| format!("{} {:.1} {:.1}", if i == 0 { "M" } else { "L" }, i as f64 * 100. / (h.len() - 1) as f64, 38. - v / mx * 36.)).collect::<Vec<_>>().join(" ")
}
fn need(cash: f64, c: f64) -> (String, bool) { if cash >= c { (format!("${}", n(c)), false) } else { (format!("Need ${} more", n((c - cash).ceil())), true) } }

fn refresh(ui: &App, a: &App_) {
    let s = &a.st;
    ui.set_channel(s.ch.clone().into());
    ui.set_ch_initial(s.ch.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "M".into()).into());
    let handle: String = if s.handle.is_empty() { s.ch.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase() } else { s.handle.clone() };
    ui.set_handle(format!("@{}", if handle.is_empty() { "channel".into() } else { handle }).into());
    ui.set_subs(n(s.subs as f64).into()); ui.set_views(n(s.views as f64).into()); ui.set_hours(n(s.hours).into());
    ui.set_cash(money(s.cash).into()); ui.set_cash_up(a.cash_up_until > now()); ui.set_rank(format!("#{}", meta::rank(s)).into());
    ui.set_vcount(n(s.vids.len() as f64).into());
    ui.set_streak_days(s.streak as i32); ui.set_streak_text(format!("{} day streak", s.streak).into());
    ui.set_notif_count((s.notes.iter().filter(|(t, _)| *t >= s.seen_t).count() + s.ev.iter().filter(|e| e.s == 0).count()).min(99) as i32);
    ui.set_banner(s.banner as i32); ui.set_tip_on(!a.set.tip_seen);
    ui.set_rate(s.rate as i32); ui.set_status(a.status.clone().into());
    ui.set_version(format!("Version {} (build {})", bridge::version_name(), if bridge::version_code() >= 100_000 { bridge::version_code() - 100_000 } else { bridge::version_code() }).into());
    ui.set_menu_ver(format!("Version {}", bridge::version_name()).into());
    ui.set_topic(a.topic as i32);

    // ---- home / shorts / studio lists
    let q = a.query.to_lowercase(); let cq = a.cquery.to_lowercase();
    let mut home: Vec<&ytsim_core::Video> = s.vids.iter().filter(|v| (q.is_empty() || v.title.to_lowercase().contains(&q))
        && match a.home_tab { 1 => !v.fmt.is_short() && !v.live, 2 => v.fmt.is_short(), 3 => v.live, _ => true }).collect();
    match a.filter { 1 => home.sort_by(|x, y| y.views.cmp(&x.views)), 2 => home.sort_by(|x, y| y.t.cmp(&x.t)),
        3 => home.sort_by(|x, y| { let f = |v: &ytsim_core::Video| v.views as f64 / (s.t.saturating_sub(v.t) as f64 + 24.); f(y).partial_cmp(&f(x)).unwrap_or(std::cmp::Ordering::Equal) }), _ => {} }
    ui.set_home_tab(a.home_tab as i32); ui.set_filter(a.filter as i32);
    ui.set_videos(model(home.iter().take(30).map(|v| vitem(v, s.t, false)).collect()));
    ui.set_shorts_list(model(s.vids.iter().filter(|v| v.fmt.is_short()).take(30).map(|v| vitem(v, s.t, true)).collect()));
    let mut cont: Vec<&ytsim_core::Video> = s.vids.iter().filter(|v| (cq.is_empty() || v.title.to_lowercase().contains(&cq))
        && match a.c_filter { 1 => !v.fmt.is_short() && !v.live, 2 => v.fmt.is_short(), 3 => v.live, _ => true }).collect();
    match a.c_sort { 1 => cont.sort_by(|x, y| y.views.cmp(&x.views)), 2 => cont.sort_by(|x, y| y.likes.partial_cmp(&x.likes).unwrap_or(std::cmp::Ordering::Equal)), _ => {} }
    ui.set_c_filter(a.c_filter as i32); ui.set_c_sort(a.c_sort as i32);
    ui.set_content(model(cont.iter().take(60).map(|v| vitem(v, s.t, true)).collect()));
    let (sg, sl): (f64, f64) = s.vids.iter().fold((0., 0.), |t, v| (t.0 + v.sg, t.1 + v.sl));
    ui.set_chart_path(chart(&s.hist).into());
    ui.set_rt_subs(n(s.subs as f64).into());
    ui.set_rt_watch(if let Some(l) = &s.live { n(l.ccv) } else { n(*s.hist.last().unwrap_or(&0) as f64) }.into());
    ui.set_st_views(n(s.views as f64).into()); ui.set_st_hours(format!("{:.1}", s.hours).into());
    ui.set_st_subs(format!("{:+}", (sg - sl).round() as i64).into()); ui.set_st_subs_sub(format!("{} gained · {} lost", n(sg), n(sl)).into());
    ui.set_st_rev(format!("${}", money(s.total_earned)).into()); ui.set_st_likes(n(s.vids.iter().map(|v| v.likes).sum::<f64>()).into());
    let (ta, tb, tc) = s.vids.iter().fold((0., 0., 0.), |t, v| (t.0 + v.tsub, t.1 + v.tbr, t.2 + v.tsr)); let tt = (ta + tb + tc).max(1.);
    ui.set_traffic(model(vec![("Subscribers", ta), ("Browse and suggested", tb), ("Search", tc)].into_iter().map(|(nm, x)| Item { title: nm.into(), sub: format!("{:.0}%", x / tt * 100.).into(), frac: (x / tt) as f32, ..Default::default() }).collect()));
    let mut top: Vec<&ytsim_core::Video> = s.vids.iter().collect(); top.sort_by(|x, y| y.views.cmp(&x.views));
    ui.set_top_videos(model(top.iter().take(3).filter(|v| v.views > 0).map(|v| vitem(v, s.t, true)).collect()));

    // ---- create
    let o = &s.opts; let mode = o.mode.min(2);
    ui.set_mode(o.mode.min(3) as i32); ui.set_vfmt(o.vfmt as i32); ui.set_style(o.style as i32); ui.set_script(o.script as i32); ui.set_hook(o.hook as i32); ui.set_effort(s.effort as i32);
    ui.set_sstyle(o.sstyle as i32); ui.set_stext(o.stext as i32); ui.set_ltype(o.ltype as i32); ui.set_ldur(o.ldur as i32);
    ui.set_vfmts(model(FORMATS.iter().skip(1).map(|f| item(f.0, format!("{} min", f.1 as u32))).collect()));
    ui.set_boost_items(model(extra::BOOSTERS.iter().enumerate().map(|(i, (t, d))| Item { title: (*t).into(), sub: (*d).into(), flag: o.boost[i], ..Default::default() }).collect()));
    ui.set_sboost_items(model(extra::SHORT_BOOST.iter().enumerate().map(|(i, (t, d))| Item { title: (*t).into(), sub: (*d).into(), flag: o.sboost[i], ..Default::default() }).collect()));
    ui.set_lboost_items(model(extra::LIVE_BOOST.iter().enumerate().map(|(i, (t, d, c))| Item { title: (*t).into(), sub: format!("{d} · ${c}").into(), flag: o.lboost[i], ..Default::default() }).collect()));
    let eq = extra::expected_quality_mode(s, mode);
    ui.set_quality(format!("{:.0}", eq).into()); ui.set_pv_frac((eq / 100.) as f32); ui.set_pv_label(quality_label(eq).into());
    ui.set_pv_col(topic_col(a.topic)); ui.set_pv_big(TOPICS[a.topic % 12].to_uppercase().into());
    let vf = o.video_fmt();
    ui.set_pv_fmt(match mode { 0 => FORMATS[vf.idx()].0.to_string(), 1 => "Short".into(), _ => format!("Live · {}", extra::LIVE_TYPES[o.ltype % 5].0) }.into());
    ui.set_pv_len(match mode { 0 => format!("{}:00", FORMATS[vf.idx()].1 as u32), 1 => "0:30".into(), _ => "LIVE".into() }.into());
    ui.set_breakdown(model(extra::quality_parts(s, mode).into_iter().filter(|p| p.1.abs() > 0.001).map(|p| item(p.0, format!("{:+.1}", p.1))).collect()));
    let cd = if mode == 2 { extra::live_cooldown(s) } else { sim::cooldown(s, mode == 1) };
    ui.set_cooldown(if cd > 0 { format!("Ready again in {cd} hours.") } else if mode == 2 && s.subs < 50 { "Live unlocks at 50 subscribers".into() } else { "Ready to upload.".into() }.into());
    if let Some(l) = &s.live {
        ui.set_live_on(true); ui.set_live_title(l.title.clone().into());
        ui.set_live_time(format!("{}:{:02} of {} min", l.el / 60, l.el % 60, l.dur / 60).into());
        ui.set_live_viewers(n(l.ccv).into()); ui.set_live_peak(n(l.pk as f64).into()); ui.set_live_subs(n(l.subs).into()); ui.set_live_rev(format!("${:.0}", l.rev).into()); ui.set_live_hype(format!("{:.2}x", l.hype).into());
        ui.set_chat(model(l.msgs.iter().rev().take(25).rev().map(|m| Item { title: m.0.clone().into(), sub: m.1.clone().into(), flag: m.2 > 0., ..Default::default() }).collect()));
    } else { ui.set_live_on(false); }

    ui.set_dev_state(if a.dev_open { 2 } else if a.set.dev_hash.is_empty() { 0 } else { 1 });
    ui.set_dev_out(a.dev_log.iter().rev().take(40).rev().cloned().collect::<Vec<_>>().join("\n").into());
    ui.set_dev_quick(model(ytsim_core::dev::QUICK.iter().map(|(t, c)| item(*t, *c)).collect()));
    // ---- offers, tutorial, video detail
    ui.set_events(model(s.ev.iter().map(|e| if e.k == 3 {
            let c = |i: usize| e.ch.get(i).cloned().unwrap_or_default();
            Item { title: e.x.clone().into(), flag: e.s == 0, id: e.id as i32, big: c(0).into(), tag: c(1).into(), alt: c(2).into(), sub: if e.s > 0 { format!("You chose: {}", c(e.s as usize - 1)) } else { String::new() }.into(), ..Default::default() }
        } else { Item { title: e.x.clone().into(), flag: e.s == 0, id: e.id as i32,
            big: if e.k == 2 { "Apologize" } else { "Accept" }.into(), tag: if e.k == 2 { "Ignore" } else { "Decline" }.into(),
            sub: match (e.k, e.s) { (_, 1) => if e.k == 2 { "You apologized" } else { "Accepted" }, (_, 2) => if e.k == 2 { "You ignored it" } else { "Declined" }, _ => "" }.into(), ..Default::default() } }).collect()));
    ui.set_tut_on(s.tut_on); ui.set_tut_ch(s.tut_ch as i32);
    { let c = (s.tut_ch as usize).min(6); ui.set_tut_title(meta::TUTORIAL[c].0.into()); ui.set_tut_body(format!("{}  Reward: ${:.0} when you finish this chapter.", meta::TUTORIAL[c].1, meta::TUTORIAL[c].2).into());
      ui.set_tut_prog((s.tut_done.count_ones() as f32) / 7.); }
    if let Some(id) = a.open_vid { if let Some(v) = s.vids.iter().find(|v| v.id == id) {
        let it = vitem(v, s.t, false); ui.set_vd_title(v.title.clone().into()); ui.set_vd_col(it.col); ui.set_vd_big(it.big); ui.set_vd_id(id as i32); ui.set_vd_confirm(a.vd_confirm > now());
        let row = |a: &str, b: String| item(a, b);
        ui.set_vd_rows(model(vec![row("Published", age_h(v.t, s.t)), row("Type", if v.live { "Live stream".into() } else if v.fmt.is_short() { "Short".into() } else { FORMATS[v.fmt.idx()].0.to_string() }), row("Topic", TOPICS[v.topic % 12].to_string()),
            row("Views", n(v.views as f64)), row("Likes", n(v.likes)), row("Watch time (hours)", format!("{:.1}", v.hr)), row("Subscribers gained", n(v.sg)), row("Subscribers lost", n(v.sl)),
            row("Revenue", format!("${}", money(v.rv))), row("Click-through rate", format!("{:.1}%", v.ctr)), row("Quality", format!("{:.0} · {}", v.q, quality_label(v.q)))]));
    } }

    ui.set_posts(model(s.posts.iter().map(|p| item(p.x.clone(), format!("{} likes · {}", n(p.l as f64), age_h(p.t, s.t)))).collect()));
    ui.set_post_info(if comm::post_cooldown(s) > 0 { format!("You can post again in {} hours.", comm::post_cooldown(s)) } else { "Ready to post.".into() }.into());
    ui.set_mon_toggles(model(if s.mon { vec![
        Item { title: "Ads on new uploads".into(), sub: "New videos run ads and earn revenue".into(), flag: s.auto_ads, ..Default::default() },
        Item { title: "Memberships".into(), sub: format!("{} members pay you every day", n(comm::members(s) as f64)).into(), flag: s.memb, ..Default::default() },
        Item { title: "Super Thanks".into(), sub: "Fans can tip on comments".into(), flag: s.sup, ..Default::default() }] } else { vec![] }));
    { let r = &s.rl; let strikes = r.strikes.len();
      let pay = if r.pay { format!("Pending ad earnings: ${:.2}. {} Total paid out so far: ${:.2}.", r.pend, if r.pend >= 100. { format!("It will be paid {}.", if meta::next_pay(s) == 0 { "today".to_string() } else { format!("in {} days", meta::next_pay(s)) }) } else { format!("It needs $100 to pay out. The next payout day is in {} days.", meta::next_pay(s)) }, r.paid) } else { "Payout delay is off. Ad money arrives right away.".to_string() };
      let pol = if r.st { format!("Policy strikes: {strikes} of 3. Misleading thumbnails on weak videos can earn a strike. A strike pauses ads for 14 days and lasts 90 days. Three strikes remove monetization.{}", if r.pause > 0 { format!(" Ads are paused for {} more days.", r.pause.saturating_sub(s.t / 24)) } else { String::new() }) } else { "Policy strikes are off.".to_string() };
      ui.set_real_text(format!("{pay}\n\n{pol}").into()); }
    ui.set_real_toggles(model(vec![
        Item { title: "Payout delay".into(), sub: "Ad money is held and paid once a month, if it has reached $100".into(), flag: s.rl.pay, ..Default::default() },
        Item { title: "Policy strikes".into(), sub: "Weak videos with misleading thumbnails can earn strikes".into(), flag: s.rl.st, ..Default::default() }]));
    ui.set_st_members(n(comm::members(s) as f64).into());
    ui.set_st_rpm(format!("${:.2}", s.vids.iter().map(|v| v.rv).sum::<f64>() / (s.views as f64).max(1.) * 1000.).into());
    // ---- shop
    ui.set_gear(model(UPGRADES.iter().enumerate().map(|(i, (name, _))| { let c = sim::upgrade_cost(s, i); let (t, dis) = need(s.cash, c);
        Item { title: (*name).into(), big: format!("Lv {}", s.up[i]).into(), sub: "Boosts video quality. Costs cash, so monetize first.".into(), flag: dis, tag: if dis { t } else { format!("Upgrade {t}") }.into(), ..Default::default() } }).collect()));
    ui.set_team(model(meta::HIRES.iter().enumerate().map(|(i, (name, c, fx))| { let has = [s.team.ed, s.team.ta, s.team.cm, s.team.ag][i]; let (t, dis) = need(s.cash, *c);
        Item { title: (*name).into(), sub: (*fx).into(), flag: has || dis, tag: if has { "Hired".to_string() } else if dis { t } else { format!("Hire {t}") }.into(), ..Default::default() } }).collect()));
    ui.set_decor(model(extra::DECOR.iter().enumerate().map(|(i, (t, c, d))| { let (tg, dis) = need(s.cash, *c);
        Item { title: (*t).into(), sub: (*d).into(), flag: s.decor[i] || dis, tag: if s.decor[i] { "Owned".to_string() } else if dis { tg } else { format!("Buy {tg}") }.into(), ..Default::default() } }).collect()));
    ui.set_skill_points(format!("{} skill points to spend. You earn one for every 60 XP; XP comes from uploads and streams. ({} XP so far)", s.skl.sp, s.skl.xp).into());
    ui.set_skills(model(extra::SKILLS.iter().enumerate().map(|(i, (t, d))| { let lv = s.skl.lv[i]; Item { title: format!("{t}  ·  level {lv}").into(), sub: (*d).into(), frac: lv as f32 / extra::SKILL_MAX as f32,
        flag: lv >= extra::SKILL_MAX || s.skl.sp == 0, tag: if lv >= extra::SKILL_MAX { "Max".into() } else if s.skl.sp == 0 { "Need a skill point".into() } else { "Level up".into() }, ..Default::default() } }).collect()));

    // ---- hub
    ui.set_goals(model(meta::goals(s).into_iter().map(|g| { let d = g.have >= g.need;
        Item { title: g.text.into(), sub: format!("{} / {}", n(g.have.min(g.need)), n(g.need)).into(), frac: (g.have / g.need) as f32, flag: d, ..Default::default() } }).collect()));
    ui.set_notes(model(s.notes.iter().take(30).map(|(t, x)| item(format!("Day {} · {x}", t / 24 + 1), "")).collect()));
    let elig = s.eligible && s.applied_at == 0 && !s.mon;
    ui.set_earn(model(vec![if s.mon { item("Monetization", "Approved. New videos earn ad money.") }
        else if s.applied_at > 0 { item("Monetization", "Application under review (about a day)") }
        else { Item { title: "Monetization".into(), sub: format!("Needs 500 subs ({}), 3,000 public watch hours ({}) and 3 uploads in 90 days", n(s.subs as f64), n(s.hrs_l)).into(), tag: if elig { "Apply".into() } else { "".into() }, ..Default::default() } }]));
    let vtitle = |id: u32| s.vids.iter().find(|v| v.id == id).map(|v| v.title.clone()).unwrap_or_else(|| "a deleted video".into());
    let unreplied = s.cm.iter().filter(|c| !c.r).count();
    ui.set_cm_filter(a.cm_filter as i32); ui.set_reply_id(a.reply_id as i32);
    ui.set_cm_summary(format!("{} recent comments, {} waiting for a reply. You have replied to {} comments in total. Each first reply gives a little subscriber progress.", s.cm.len(), unreplied, s.rp).into());
    ui.set_comments(model(s.cm.iter().filter(|c| match a.cm_filter { 1 => !c.r, 2 => c.sp > 0., _ => true }).take(40).map(|c| Item {
        title: format!("{} on {}", c.u, vtitle(c.v)).into(), sub: c.x.clone().into(), flag: c.r, id: c.id as i32, kind: if c.sp > 0. { 2 } else if c.lk { 1 } else { 0 },
        alt: format!("${:.0}", c.sp).into(), tag: format!("{} {}", if c.lk { "Liked" } else { "Like" }, n((c.lc + c.lk as u32) as f64)).into(),
        big: c.rep.iter().map(|r| format!("{}: {}{}", if r.you { "You" } else { c.u.as_str() }, r.x, if r.liked { " (liked by the viewer)" } else { "" })).collect::<Vec<_>>().join("\n").into(), ..Default::default() }).collect()));
    let tc = |t: char| match t { 'B' => Color::from_rgb_u8(205, 127, 50), 'S' => Color::from_rgb_u8(160, 170, 185), 'G' => Color::from_rgb_u8(230, 170, 20), 'P' => Color::from_rgb_u8(40, 190, 180), _ => Color::from_rgb_u8(190, 80, 255) };
    let total_h = meta::HONORS.len();
    ui.set_h_filter(a.h_filter as i32);
    ui.set_honor_summary(format!("{} / {} unlocked. Each honor gives +1% views (now +{}%). Honors pay cash, and Gold and above add prestige points. You have {} prestige points banked.", s.honors.len(), total_h, s.honors.len(), s.pp).into());
    ui.set_honors(model(meta::HONORS.iter().enumerate().filter(|(_, h)| { let got = s.honors.iter().any(|x| x == h.0); let t = meta::tier(h);
            match a.h_filter { 1 => got, 2 => !got, 3 => t == 'B', 4 => t == 'S', 5 => t == 'G', 6 => t == 'P', 7 => t == 'L', _ => true } })
        .map(|(i, h)| { let got = s.honors.iter().any(|x| x == h.0); let t = meta::tier(h); let secret = h.2.starts_with("Secret:") && !got; let pp = meta::tier_pp(t);
            Item { title: if secret { "Secret honor".into() } else { h.1.to_string() }.into(), sub: if secret { "Keep playing to find out".into() } else { h.2.to_string() }.into(), flag: got, col: tc(t), id: i as i32,
                tag: format!("{}{}", meta::tier_name(t), if s.title == h.0 { " · your title" } else { "" }).into(), big: format!("+${}{}", n(meta::tier_cash(t)), if pp > 0 { format!(" and {pp} prestige") } else { String::new() }).into(), ..Default::default() } }).collect()));
    ui.set_awards(model(MILESTONES.iter().enumerate().filter(|(i, _)| *i != 1).map(|(i, (need_, name))| { let got = s.subs >= *need_; let c = meta::AWARD_CASH[i];
        Item { title: (*name).into(), sub: format!("{} to go", n((*need_ as f64 - s.subs as f64).max(0.))).into(), frac: (s.subs as f64 / *need_ as f64) as f32, flag: got,
            big: if c > 0. { format!("Reach {} subscribers. Bonus ${}", n(*need_ as f64), n(c)) } else { format!("Reach {} subscribers", n(*need_ as f64)) }.into(), ..Default::default() } }).collect()));
    ui.set_lifetime(model(vec![item("Current streak", format!("{} days", s.streak)), item("Best streak", format!("{} days", s.best_streak)), item("Days played", n(s.play_days as f64)),
        item("Honors unlocked", format!("{} / {}", s.honors.len(), total_h)), item("Prestige points", format!("{} ({} earned in total)", s.pp, s.pp_tot)), item("Races won", format!("{} of {}", s.race_w, s.race_n)),
        item("Total earned", format!("${}", money(s.total_earned))), item("Videos published", n(s.vids.len() as f64)), item("Perfect Edit Rush runs", n(s.arc.rw as f64)), item("Perfect quiz runs", n(s.arc.qw as f64))]));
    if let Some(h) = meta::HONORS.iter().find(|h| h.0 == s.title) { ui.set_title_text(h.1.into()); ui.set_title_col(tc(meta::tier(h))); } else { ui.set_title_text("".into()); }
    ui.set_streak_next(format!("Come back tomorrow for ${}", n(meta::next_bonus(s))).into());
    ui.set_arc_info(format!("Plays left today: Edit Rush {}, Creator Quiz {}. Your next video bonus: +{:.0} quality.", extra::rush_left(s), extra::quiz_left(s), s.nq).into());
    ui.set_arc_mode(a.arc_mode as i32); ui.set_rush_msg(a.arc_msg.clone().into());
    if let Some((cut, _, zone)) = &a.rush { ui.set_rush_cut(*cut as i32); ui.set_rush_zone(*zone as f32); ui.set_rush_speed(1.8 + 0.5 * *cut as f32); }
    if let Some((qs, orders, i, _)) = &a.quiz { if *i < qs.len() { let q = &extra::QUIZ[qs[*i]]; ui.set_quiz_q(q.0.into()); ui.set_quiz_n(*i as i32 + 1);
        ui.set_quiz_opts(strs(orders[*i].iter().map(|k| q.1[*k].to_string()).collect())); } }
    ui.set_quiz_msg(a.arc_msg.clone().into());
    ui.set_board(model(meta::leaderboard(s).into_iter().enumerate().map(|(i, (name, subs, me))| Item { title: format!("{}. {}{}", i + 1, name, if me { " (you)" } else { "" }).into(), sub: n(subs).into(), flag: me, ..Default::default() }).collect()));
    { let (yy, mm) = ymd(now()); let (_, sname, tk) = extra::season_of(mm, yy);
      ui.set_season_title(sname.into());
      ui.set_season_sub(format!("Every video, Short or stream gives you a token. You have {} {tk}. The event follows the real calendar.", s.season.tokens).into());
      ui.set_season_tiers(model(extra::SEASON_TIERS.iter().enumerate().map(|(i, (need_, cash))| { let got = s.season.claimed & (1 << i) != 0;
          Item { title: format!("{need_} {tk}").into(), sub: if got { "Claimed".to_string() } else { format!("Reward ${} · {}/{}", n(*cash), s.season.tokens.min(*need_), need_) }.into(), flag: got,
              tag: if !got && s.season.tokens >= *need_ { "Claim".into() } else { "".into() }, ..Default::default() } }).collect())); }
    ui.set_race(match &s.race { Some(c) => { let gain = s.subs.saturating_sub(c.base); let left = (c.d0 + 7).saturating_sub(s.t / 24);
            Item { title: format!("Race against {}", c.rv).into(), sub: format!("Gain {} subscribers in 7 game days. You have {} so far. {left} days left.", n(c.tgt as f64), n(gain as f64)).into(), frac: (gain as f64 / c.tgt as f64) as f32, ..Default::default() } }
        None => item("No race yet", "Upload a video and a race against a rival starts. Each race lasts 7 game days.") });
    ui.set_race_rec(format!("Record: {} wins from {} races · {} prestige points", s.race_w, s.race_n, s.pp).into());

    // ---- menu and slots
    let last = a.set.last_slot; let li = if last > 0 { Some(a.store.info(last)) } else { None };
    let can = li.as_ref().map_or(false, |i| matches!(i.status, Status::Verified | Status::Recovered));
    ui.set_can_continue(can);
    ui.set_menu_sub(match (&li, can) { (Some(i), true) => i.meta.as_ref().map(|m| format!("{} · {} subs · Day {}", m.name, n(m.subs as f64), m.day)).unwrap_or_default(), _ => String::new() }.into());
    ui.set_slots(model(slot_items(a)));
    ui.set_slot_msg(a.slot_msg.clone().into());
    ui.set_crash_log(a.crash_text.clone().into());
    ui.set_confirm_wipe(a.wipe_at > now());

    // ---- updater
    let u = &a.up;
    ui.set_upd(if u.dialog { 2 } else if u.banner() { 1 } else { 0 });
    if let Some(i) = &u.info {
        let cur = bridge::version_name();
        ui.set_upd_can_update(!u.history_view);
        ui.set_upd_title(if u.history_view { format!("You have {cur}") } else { format!("Version {}  ({} → {})", i.name, cur, i.name) }.into());
        let mb = if i.size > 0 { format!(" · {:.1} MB download", i.size as f64 / 1e6) } else { String::new() };
        ui.set_upd_sub(format!("{} → {}{}", cur, i.name, mb).into());
        let mut notes = i.notes.clone();
        if let Some(v) = i.versions.first() { if !v.items.is_empty() { notes += "\n\nHighlights\n"; for it in v.items.iter().take(5) { notes += &format!("• {it}\n"); } } }
        notes += "\nYour save is kept. The app downloads the update, checks it, then asks Android to install it. Nothing is installed without your confirmation.";
        ui.set_upd_notes(notes.into());
        ui.set_upd_items(model(i.versions.iter().map(|v| Item { title: format!("{}  ·  {}", v.v, v.d).into(), tag: v.t.clone().into(),
            sub: v.items.iter().map(|x| format!("• {x}")).collect::<Vec<_>>().join("\n").into(), flag: update::cmp_ver(&v.v, &cur) == std::cmp::Ordering::Greater && !u.history_view, ..Default::default() }).collect()));
    }
    ui.set_upd_msg(u.msg.clone().into()); ui.set_upd_frac(u.frac); ui.set_upd_busy(u.busy()); ui.set_upd_btn(u.button().into());
    ui.set_toast(if a.toast_until > now() { a.status.clone() } else { String::new() }.into());
}

/// Put the game back to the last good snapshot after an unexpected error.
fn recover(a: &mut App_) {
    if let Some(s) = a.snapshot.clone() { a.st = s; }
    save::repair(&mut a.st); a.rush = None; a.quiz = None; a.arc_mode = 0;
    a.status = "Something went wrong, so the game went back to your last save.".into(); a.toast_until = now() + 4;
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
    { let (yy, mm) = ymd(now()); extra::season_sync(&mut a.st, mm, yy); }
    ui.set_yname(a.st.ch.clone().into()); ui.set_yhandle(a.st.handle.clone().into()); ui.set_ydesc(a.st.desc.clone().into()); ui.set_vtitle("".into());
    a.slot_msg.clear(); do_save(a); ui.set_page(0); ui.set_screen(1);
}

pub fn run(dir: PathBuf) {
    store::install_panic_hook(dir.clone());
    let store = Store::new(dir);
    let boots = store.boot();
    let set = store.settings();
    let crash_text = store.crash_log();
    let mut a = App_ { st: State::new(1), slot: 0, store, set, up: Updater::new(), status: String::new(), toast_until: 0, fmt: 1, topic: 0, slot_msg: String::new(),
        pending: None, wipe_at: 0, crash_text: String::new(), settings_from: 0, snapshot: None, last_save: 0, safe_mode: boots >= 3,
        cm_filter: 0, reply_id: 0, h_filter: 0, rush: None, quiz: None, arc_msg: String::new(), arc_mode: 0, open_vid: None, vd_confirm: 0, dev_open: false, dev_log: vec![], home_tab: 0, filter: 0, query: String::new(), c_filter: 0, c_sort: 0, cquery: String::new(), last_cash: 0., cash_up_until: 0 };
    if a.safe_mode { say(&mut a, "Safe mode: the game closed unexpectedly several times. Check Settings, Data and safety."); }
    else if !crash_text.is_empty() { say(&mut a, "The game recovered from an earlier crash"); }
    let nt = now(); if a.set.auto_update { a.up.check(false, nt); }

    let ui = App::new().unwrap();
    theme(&ui, &a.set);
    ui.set_topics(ModelRc::new(VecModel::from(TOPICS.iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>())));
    ui.set_rates(ModelRc::new(VecModel::from(meta::RATES.iter().map(|r| SharedString::from(r.0)).collect::<Vec<_>>())));
    ui.set_styles(strs(extra::STYLES.iter().map(|x| x.0.to_string()).collect())); ui.set_scripts(strs(extra::SCRIPTS.iter().map(|x| x.0.to_string()).collect()));
    ui.set_hooks(strs(extra::HOOKS.iter().map(|x| x.0.to_string()).collect())); ui.set_efforts(strs(extra::EFFORTS.iter().map(|x| x.0.to_string()).collect()));
    ui.set_sstyles(strs(extra::SHORT_STYLES.iter().map(|x| x.0.to_string()).collect()));
    ui.set_stexts(strs(extra::SHORT_TEXT.iter().map(|x| x.0.to_string()).collect())); ui.set_ltypes(strs(extra::LIVE_TYPES.iter().map(|x| x.0.to_string()).collect()));
    ui.set_ldurs(strs(extra::LIVE_MINUTES.iter().map(|m| format!("{m} min")).collect())); ui.set_presets(strs(vec!["Quick".into(), "Balanced".into(), "Polished".into()]));
    ui.set_accents(ModelRc::new(VecModel::from(ACCENTS.iter().map(|x| SharedString::from(x.0)).collect::<Vec<_>>())));
    let app = Rc::new(RefCell::new(a));
    refresh(&ui, &app.borrow());
    let w = ui.as_weak();

    macro_rules! cb { ($reg:ident, |$a:ident, $ui:ident, $($p:ident),*| $body:block) => {{ let (app, w) = (app.clone(), w.clone());
        ui.$reg(move |$($p),*| { let $ui = w.unwrap();
            // fail-safe: a bug in one tap must never close the app. Roll back to the last good save instead.
            let ok = catch_unwind(AssertUnwindSafe(|| { let $a = &mut *app.borrow_mut(); $body })).is_ok();
            if !ok { recover(&mut app.borrow_mut()); }
            if catch_unwind(AssertUnwindSafe(|| refresh(&$ui, &app.borrow()))).is_err() { recover(&mut app.borrow_mut()); } }); }}; }

    cb!(on_menu_start, |a, ui,| { let l = a.set.last_slot;
        match if l > 0 { a.store.load(l).ok() } else { None } { Some((st, rec)) => { start_game(a, &ui, l, st); if rec { say(a, "Your save was restored from its backup"); } }
            None => { a.slot_msg = "Pick a slot for your new channel".into(); ui.set_slot_mode(1); ui.set_screen(3); } } });
    cb!(on_menu_load, |a, ui,| { a.slot_msg.clear(); a.pending = None; ui.set_slot_mode(0); ui.set_screen(2); });
    cb!(on_menu_new, |a, ui,| { a.slot_msg.clear(); a.pending = None; ui.set_slot_mode(1); ui.set_screen(3); });
    cb!(on_menu_settings, |a, ui,| { a.settings_from = ui.get_screen(); ui.set_screen(4); });
    cb!(on_back, |a, ui,| { let to = match ui.get_screen() { 4 => if a.settings_from == 1 { 1 } else { 0 }, 5 | 6 | 7 => 1, 8 => 4, 9 => 5, _ => 0 }; ui.set_screen(to); });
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
    cb!(on_upload, |a, ui, _f, t, title| { let th = (a.st.vids.len() * 7) % NTH; let fm = if a.st.opts.mode == 1 { Fmt::Short } else { a.st.opts.video_fmt() }; let r = sim::upload(&mut a.st, fm, t as usize, title.as_str(), th);
        match r { Ok(id) => { let q = a.st.vids.iter().find(|v| v.id == id).map(|v| v.q).unwrap_or(0.); say(a, if q > 70. { "Great video uploaded!" } else if q > 40. { "Video uploaded!" } else { "Uploaded... meh quality" }); }
            Err(e) => say(a, e) } do_save(a); });
    cb!(on_act, |a, ui, sec, i| { let r = match sec { 0 => sim::buy_upgrade(&mut a.st, i as usize), 1 => meta::hire(&mut a.st, i as usize),
        3 => extra::buy_skill(&mut a.st, i as usize), 4 => extra::buy_decor(&mut a.st, i as usize),
        8 => { match i { 0 => { let on = !a.st.rl.pay; meta::set_payout_delay(&mut a.st, on); } _ => a.st.rl.st = !a.st.rl.st } Ok(()) }
        7 => { match i { 0 => a.st.auto_ads = !a.st.auto_ads, 1 => a.st.memb = !a.st.memb, _ => a.st.sup = !a.st.sup } Ok(()) }
        6 => { match meta::HONORS.get(i as usize) { Some(h) if a.st.honors.iter().any(|x| x == h.0) => { a.st.title = h.0.to_string(); Ok(()) } _ => Err("Unlock it first".into()) } }
        5 => extra::season_claim(&mut a.st, i as usize).map(|c| { a.st.note(format!("Season reward claimed: ${c:.0}")); }),
        _ => if sim::apply_monetization(&mut a.st) { a.st.note("You applied for monetization"); Ok(()) } else { Err("Not eligible yet".into()) } };
        match r { Err(e) => say(a, e), Ok(()) => say(a, "Done") } do_save(a); });
    cb!(on_opt, |a, ui, k, v| { let v = v as usize; let o = &mut a.st.opts; match k { 0 => o.mode = v % 4, 1 => o.vfmt = v % 7, 2 => o.style = v % 4, 3 => o.script = v % 3, 4 => o.hook = v % 3, 5 => a.st.effort = v % 3,
        6 => o.sstyle = v % 4, 7 => o.stext = v % 3, 8 => o.ltype = v % 5, 9 => o.ldur = v % 4, 10 => extra::preset(&mut a.st, v), 11 => o.boost[v % 4] = !o.boost[v % 4],
        12 => o.sboost[v % 3] = !o.sboost[v % 3], 13 => o.lboost[v % 3] = !o.lboost[v % 3], _ => {} } });
    cb!(on_go_live, |a, ui, t, title| { match extra::start_live(&mut a.st, t as usize, title.as_str()) { Ok(()) => { say(a, "You are live!"); ui.set_page(1); } Err(e) => say(a, e) } do_save(a); });
    cb!(on_live_act, |a, ui, k| { if k == 3 { extra::end_live(&mut a.st); say(a, "Stream ended"); do_save(a); } else if let Err(e) = extra::live_act(&mut a.st, k as usize) { say(a, e); } });
    cb!(on_pick, |a, ui, k, i| { if k == 0 { a.fmt = i as usize % 4 } else { a.topic = i as usize % 12 } });
    cb!(on_set_rate, |a, ui, i| { a.st.rate = i as usize % 4; });
    cb!(on_setting, |a, ui, k, v| { match k { 0 => a.set.accent = v as usize % 6, 1 => a.set.amoled = v == 1, 2 => a.set.anim = v == 1, 3 => a.set.full_nums = v == 1,
        4 => a.set.autosave = v as usize % 3, 5 => a.set.auto_update = v == 1, 6 => a.set.theme = v as usize % 3, 9 => { do_save(a); say(a, "Saved"); } _ => {} }
        a.store.save_settings(&a.set); theme(&ui, &a.set); });
    cb!(on_show_crash, |a, ui,| { let t = a.store.crash_log(); a.crash_text = if t.is_empty() { "No crashes recorded".into() } else { t.chars().rev().take(1500).collect::<Vec<_>>().into_iter().rev().collect() }; });
    cb!(on_clear_crash, |a, ui,| { a.store.clear_crash_log(); a.crash_text.clear(); say(a, "Crash log cleared"); });
    cb!(on_wipe, |a, ui,| { let t = now(); if a.wipe_at > t { for i in 1..=SLOTS { a.store.delete(i); } a.slot = 0; a.set.last_slot = 0; a.store.save_settings(&a.set); a.wipe_at = 0; say(a, "All saves deleted"); } else { a.wipe_at = t + 6; } });
    cb!(on_history, |a, ui,| { a.up.history(now()); });
    cb!(on_check_update, |a, ui,| { a.up.check(true, now()); });
    cb!(on_upd_start, |a, ui,| { a.up.start(); });
    cb!(on_upd_later, |a, ui,| { a.up.later(); });
    cb!(on_upd_open, |a, ui,| { a.up.dialog = true; ui.set_upd_tab(0); });

    cb!(on_ui_set, |a, ui, k, v| { let v = v as usize; match k { 4 => a.h_filter = v, 5 => a.cm_filter = v, 0 => a.home_tab = v, 1 => a.filter = v, 2 => a.c_filter = v, 3 => a.c_sort = v, _ => {} } });
    cb!(on_search, |a, ui, t| { a.query = t.to_string(); });
    cb!(on_csearch, |a, ui, t| { a.cquery = t.to_string(); });
    cb!(on_save_profile, |a, ui, name, handle, desc| { let nm = name.trim(); if !nm.is_empty() { a.st.ch = nm.chars().take(24).collect(); }
        a.st.handle = handle.trim().trim_start_matches('@').chars().filter(|c| c.is_alphanumeric() || *c == '_').take(24).collect::<String>().to_lowercase();
        a.st.desc = desc.chars().take(500).collect(); say(a, "Profile saved"); do_save(a); });
    cb!(on_banner_pick, |a, ui, i| { a.st.banner = i as usize % 5; });
    cb!(on_tip_dismiss, |a, ui,| { a.set.tip_seen = true; a.store.save_settings(&a.set); });
    cb!(on_open_bell, |a, ui,| { a.st.seen_t = a.st.t + 1; });
    cb!(on_open_video, |a, ui, id| { a.open_vid = Some(id as u32); a.vd_confirm = 0; ui.set_screen(7); });
    cb!(on_video_delete, |a, ui, id| { let t = now(); if a.vd_confirm > t { a.st.vids.retain(|v| v.id as i32 != id); a.open_vid = None; a.vd_confirm = 0; ui.set_screen(1); say(a, "Video deleted"); do_save(a); } else { a.vd_confirm = t + 5; } });
    cb!(on_ev_reply, |a, ui, id, c| { let career = a.st.ev.iter().any(|e| e.id == id as u32 && e.k == 3);
        let r = if career { meta::career_reply(&mut a.st, id as u32, (c as usize).saturating_sub(1)) } else { meta::event_reply(&mut a.st, id as u32, c as u8) };
        match r { Ok(m) => say(a, m), Err(e) => say(a, e) } do_save(a); });
    cb!(on_arcade, |a, ui, k| { match k {
        2 => { if a.arc_mode != 0 { a.arc_mode = 0; a.rush = None; a.quiz = None; a.arc_msg.clear(); } else { ui.set_screen(5); } }
        0 | 3 => { if ui.get_screen() != 9 { ui.set_screen(9); } extra::arcade_day(&mut a.st);
            if extra::rush_left(&a.st) == 0 { a.arc_mode = 0; a.arc_msg = "No Edit Rush plays left today".into(); } else { let z = 0.25 + a.st.rng.u() * 0.5; a.rush = Some((1, [0.; 5], z)); a.arc_mode = 1; a.arc_msg = "Go!".into(); } }
        _ => { if ui.get_screen() != 9 { ui.set_screen(9); } extra::arcade_day(&mut a.st);
            if extra::quiz_left(&a.st) == 0 { a.arc_mode = 0; a.arc_msg = "No quiz plays left today".into(); } else {
                let mut pool: Vec<usize> = (0..extra::QUIZ.len()).collect(); let mut qs = vec![]; for _ in 0..5 { let i = (a.st.rng.u() * pool.len() as f64) as usize % pool.len(); qs.push(pool.remove(i)); }
                let orders: Vec<Vec<usize>> = (0..5).map(|_| { let mut o = vec![0, 1, 2, 3]; for i in (1..4).rev() { let j = (a.st.rng.u() * (i + 1) as f64) as usize % (i + 1); o.swap(i, j); } o }).collect();
                a.quiz = Some((qs, orders, 0, 0)); a.arc_mode = 2; a.arc_msg.clear(); } } } });
    cb!(on_rush_tap, |a, ui, pos| { if let Some((cut, mut acc, zone)) = a.rush.take() { let ac = (1. - ((pos as f64) - zone).abs() / 0.30).max(0.); acc[cut as usize - 1] = ac;
        if cut >= 5 { match extra::rush_finish(&mut a.st, &acc) { Ok(m) => { a.arc_msg = m; } Err(e) => { a.arc_msg = e; } } a.arc_mode = 0; do_save(a); }
        else { a.arc_msg = format!("Cut {}: {:.0}% accurate", cut, ac * 100.); let z = 0.25 + a.st.rng.u() * 0.5; a.rush = Some((cut + 1, acc, z)); } } });
    cb!(on_quiz_answer, |a, ui, pick| { if let Some((qs, orders, i, mut ok)) = a.quiz.take() { let right = orders[i].iter().position(|k| *k == 0).unwrap_or(0) as i32 == pick; if right { ok += 1; }
        if i + 1 >= qs.len() { match extra::quiz_finish(&mut a.st, ok) { Ok(m) => a.arc_msg = m, Err(e) => a.arc_msg = e } a.arc_mode = 0; do_save(a); }
        else { a.arc_msg = if right { "Correct!".into() } else { "Not quite.".into() }; a.quiz = Some((qs, orders, i + 1, ok)); } } });
    cb!(on_post, |a, ui, text| { match comm::post(&mut a.st, text.as_str()) { Ok(m) => say(a, m), Err(e) => say(a, e) } do_save(a); });
    cb!(on_cm_like, |a, ui, id| { ytsim_core::comm::like(&mut a.st, id as u32); });
    cb!(on_cm_open, |a, ui, id| { a.reply_id = id as u32; ui.set_reply_text("".into()); });
    cb!(on_cm_send, |a, ui, id, text| { match ytsim_core::comm::reply(&mut a.st, id as u32, text.as_str()) { Ok(m) => { a.reply_id = 0; ui.set_reply_text("".into()); say(a, m); do_save(a); } Err(e) => say(a, e) } });
    cb!(on_cm_quick, |a, ui, id, k| { let t = ytsim_core::comm::QUICK[(k as usize) % 3]; match ytsim_core::comm::reply(&mut a.st, id as u32, t) { Ok(m) => { a.reply_id = 0; say(a, m); do_save(a); } Err(e) => say(a, e) } });
    cb!(on_tut, |a, ui, k| { match k { 0 => { a.st.tut_ch = a.st.tut_ch.saturating_sub(1); }
        1 => { let ch = a.st.tut_ch as usize; let r = meta::tut_finish(&mut a.st, ch); if r > 0. { say(a, format!("Chapter complete: +${:.0}", r)); } if ch >= 6 { a.st.tut_on = false; } else { a.st.tut_ch += 1; } do_save(a); }
        2 => { a.st.tut_on = false; do_save(a); }
        _ => { a.st.tut_on = true; a.st.tut_ch = 0; ui.set_page(0); } } });

    cb!(on_dev_unlock, |a, ui, code| { let c = code.trim(); let h = save::derive_key(c.as_bytes(), 99).iter().take(8).map(|b| format!("{b:02x}")).collect::<String>();
        if a.set.dev_hash.is_empty() { if c.chars().count() < 4 { ui.set_dev_msg("Use at least 4 characters".into()); } else { a.set.dev_hash = h; a.store.save_settings(&a.set); a.dev_open = true; ui.set_dev_msg("".into()); } }
        else if a.set.dev_hash == h { a.dev_open = true; ui.set_dev_msg("".into()); } else { ui.set_dev_msg("Wrong code".into()); } ui.set_dev_code("".into()); });
    cb!(on_dev_run, |a, ui, line| { if !a.dev_open { return; } let l = line.trim().to_string(); if l.is_empty() { return; }
        if a.slot == 0 { a.dev_log.push(format!("> {l}")); a.dev_log.push("Start a game first (Start or Load)".into()); } else {
            let out = ytsim_core::dev::run(&mut a.st, &l); a.dev_log.push(format!("> {l}")); a.dev_log.push(out); if a.dev_log.len() > 200 { a.dev_log.drain(..100); } do_save(a); } });
    cb!(on_dev_lock, |a, ui,| { a.dev_open = false; });

    // game clock, autosave, updater polling
    let timer = Timer::default();
    { let (app, w) = (app.clone(), w.clone()); let acc = Cell::new(0.0f64); let beat = Cell::new(0u32); let lacc = Cell::new(0.0f64);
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
            if a.st.live.is_some() {
                lacc.set(lacc.get() + 0.4);
                while lacc.get() >= 1. { lacc.set(lacc.get() - 1.);
                    let alive = catch_unwind(AssertUnwindSafe(|| extra::live_tick(&mut a.st))).unwrap_or(false);
                    if !alive { if a.st.live.is_some() { extra::end_live(&mut a.st); } say(&mut a, "Stream ended"); do_save(&mut a); break; } }
                ticks += 1;
            }
            if beat.get() % 75 == 0 { let (yy, mm) = ymd(t); extra::season_sync(&mut a.st, mm, yy); }
            if t >= a.last_save + a.set.autosave_secs() { do_save(&mut a); }
        }
        if a.st.cash > a.last_cash + 0.004 && a.last_cash > 0. { a.cash_up_until = t + 2; } a.last_cash = a.st.cash;
        let changed = a.up.poll(ui.get_screen() == 1);
        beat.set(beat.get() + 1);
        if beat.get() == 38 { a.store.healthy(); }
        if beat.get() % 5 == 0 && ui.get_screen() == 1 { a.st.play_secs += 2; }
        if a.set.auto_update && t > a.up.last_check + 120 && a.up.phase == update::Phase::Idle { a.up.check(false, t); }
        if ticks > 0 || changed || beat.get() % 5 == 0 || a.toast_until + 1 > t { if catch_unwind(AssertUnwindSafe(|| refresh(&ui, &a))).is_err() { recover(&mut a); } }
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
