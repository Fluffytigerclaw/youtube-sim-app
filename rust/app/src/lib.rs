use slint::{ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};
use ytsim_core::{data::*, sim, Fmt, State};

slint::include_modules!();

fn n(x: f64) -> String {
    if x >= 1e9 { format!("{:.1}B", x / 1e9) } else if x >= 1e6 { format!("{:.1}M", x / 1e6) }
    else if x >= 1e4 { format!("{:.1}K", x / 1e3) } else { format!("{}", x as u64) }
}
fn row(a: String, b: String) -> Row { Row { title: a.into(), sub: b.into() } }

fn refresh(ui: &App, s: &State) {
    ui.set_channel(s.ch.clone().into());
    ui.set_subs(n(s.subs as f64).into()); ui.set_views(n(s.views as f64).into());
    ui.set_hours(n(s.hours).into()); ui.set_cash(format!("{:.2}", s.cash).into());
    ui.set_can_apply(s.eligible && s.applied_at == 0 && !s.mon);
    let v: Vec<Row> = s.vids.iter().take(40).map(|v| row(v.title.clone(), format!("{} views · quality {:.0} · {}", n(v.views as f64), v.q, if v.viral { "viral" } else { "" }))).collect();
    ui.set_videos(ModelRc::new(VecModel::from(v)));
    let u: Vec<Row> = UPGRADES.iter().enumerate().map(|(i, (name, c))| row(name.to_string(), if s.up[i] { "owned".into() } else { format!("${c}") })).collect();
    ui.set_upgrades(ModelRc::new(VecModel::from(u)));
    let nt: Vec<Row> = s.notes.iter().take(12).map(|(t, x)| row(format!("Day {}: {x}", t / 24 + 1), String::new())).collect();
    ui.set_notes(ModelRc::new(VecModel::from(nt)));
}

pub fn run(dir: PathBuf) {
    let file = dir.join("save.json");
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let st = Rc::new(RefCell::new(std::fs::read_to_string(&file).ok().and_then(|j| State::from_json(&j)).unwrap_or_else(|| State::new(seed))));
    let ui = App::new().unwrap();
    ui.set_formats(ModelRc::new(VecModel::from(FORMATS.iter().map(|f| SharedString::from(f.0)).collect::<Vec<_>>())));
    ui.set_topics(ModelRc::new(VecModel::from(TOPICS.iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>())));
    refresh(&ui, &st.borrow());
    let speed = Rc::new(Cell::new(1));
    let w = ui.as_weak();
    { let (st, w) = (st.clone(), w.clone());
      ui.on_upload(move |f, t, title| { let ui = w.unwrap(); let fmt = [Fmt::Short, Fmt::Vlog, Fmt::Tutorial, Fmt::Gaming][f as usize % 4];
        let r = sim::upload(&mut st.borrow_mut(), fmt, t as usize, title.as_str(), 0);
        ui.set_status(match r { Ok(_) => "Uploaded!".into(), Err(e) => e.into() }); refresh(&ui, &st.borrow()); }); }
    { let (st, w) = (st.clone(), w.clone());
      ui.on_buy(move |i| { let ui = w.unwrap(); let r = sim::buy_upgrade(&mut st.borrow_mut(), i as usize);
        if let Err(e) = r { ui.set_status(e.into()); } refresh(&ui, &st.borrow()); }); }
    { let (st, w) = (st.clone(), w.clone());
      ui.on_apply(move || { sim::apply_monetization(&mut st.borrow_mut()); refresh(&w.unwrap(), &st.borrow()); }); }
    { let sp = speed.clone(); ui.on_speed(move |x| sp.set(x)); }
    let timer = Timer::default();
    { let (st, w, sp) = (st.clone(), w.clone(), speed.clone()); let file = file.clone(); let cnt = Cell::new(0u32);
      timer.start(TimerMode::Repeated, std::time::Duration::from_millis(1000), move || {
        { let mut s = st.borrow_mut(); for _ in 0..sp.get() { sim::tick(&mut s); } }
        cnt.set(cnt.get() + 1);
        if cnt.get() % 10 == 0 { let _ = std::fs::write(&file, st.borrow().to_json()); }
        refresh(&w.unwrap(), &st.borrow()); }); }
    ui.run().unwrap();
    let _ = std::fs::write(&file, st.borrow().to_json());
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().unwrap_or_else(|| PathBuf::from("."));
    slint::android::init(app).unwrap();
    run(dir);
}
