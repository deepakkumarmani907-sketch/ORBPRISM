//! Extra floating views: top-right single notification, compact side player,
//! Addons manager for removed icons/islands, and Reset-to-default warning modal.
use super::bar::music_color;
use super::quick::TILE_INFO;
use super::settings::island_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Island;
use smooth_core::date::countdown;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_platform::media::Cmd;

pub const TOAST_SIZE: (f32, f32) = (356.0, 82.0);
pub const PLAYER_SIZE: (f32, f32) = (268.0, 146.0);
pub const ADDONS_SIZE: (f32, f32) = (560.0, 480.0);
pub const RESET_SIZE: (f32, f32) = (410.0, 214.0);
pub const BANNER_SIZE: (f32, f32) = (430.0, 232.0);

/// Single sleek notification card rendered strictly in the top-right corner.
pub fn toast_corner(ui: &mut Ui) {
    let Some(t) = &ui.st.toast else { return };
    let n = &t.note;
    let c = ui.c;
    let mut a = ui.p.area().inset(14.0, 12.0);
    let act = match &t.to {
        To::Sender => Act::NoteOpen(n.id),
        To::Thread(id) => Act::Agent(id.clone()),
        To::Update => Act::Open(What::Update),
    };
    let title = if n.title.is_empty() { n.app.as_str() } else { n.title.as_str() };
    let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " · ") };
    let s = ui.spot(ui.p.area(), &format!("{title}: {body}"), 20.0, act);
    s.detail = n.app.clone();

    let close = a.cut_right(28.0).center(26.0, 26.0);
    ui.icon_button(close, g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id)).tip = Some(tr("Dismiss").into());
    a.cut_right(8.0);

    let icon = a.cut_left(42.0).center(40.0, 40.0);
    if !n.aumid.is_empty() || n.face.is_some() {
        ui.sender(n, icon);
    } else if n.app == smooth_core::APP {
        super::welcome::mark(ui, icon.center(28.0, 28.0));
    } else {
        ui.p.icon(g::BELL, icon, 20.0, c.accent);
    }
    a.cut_left(12.0);
    ui.text(&n.app, rect(a.x, a.y, a.w, 16.0), 11.0, 600, c.accent);
    ui.text(title, rect(a.x, a.y + 16.0, a.w, 20.0), 13.5, 600, c.text);
    ui.text(&body, rect(a.x, a.y + 37.0, a.w, 18.0), 12.0, 400, c.dim);
}

/// Compact side mini player with smooth track-change loading state.
pub fn side_player(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let loading = st.media_loading.is_some();
    ui.p.fill_gradient(ui.p.area(), 22.0, &[(0.0, tint.alpha(0.28)), (1.0, tint.alpha(0.06))], true);
    let mut a = ui.p.area().inset(14.0, 14.0);
    let mut top = a.cut_top(66.0);
    let art = top.cut_left(66.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, art, 14.0, if loading { 0.55 } else { 1.0 }),
        None => {
            ui.p.fill(art, 14.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), art.center(34.0, 34.0));
        }
    }
    if loading {
        ui.p.ring(art.cx(), art.cy(), 13.0, 2.6, 0.72, c.accent, c.track);
    }
    let cs = ui.spot(art, tr("Open playing app"), 14.0, Act::MediaOpen);
    cs.tip = Some(tr("Open playing app").into());
    cs.lift = 2.0;
    top.cut_left(12.0);
    let mut info = top;
    let expand = info.cut_right(26.0).center(24.0, 24.0);
    let open = ui.icon_button(expand, g::HOME, tr("Open player"), Act::Toggle(What::Home));
    open.tip = Some(tr("Open player").into());
    open.lift = 2.5;
    let title = if loading { tr("Loading next song…") } else { &t.title };
    let sub = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(title, rect(info.x, info.y + 8.0, info.w, 20.0), 13.5, 600, if loading { c.accent } else { c.text });
    ui.text(sub, rect(info.x, info.y + 30.0, info.w, 18.0), 11.5, 400, c.dim);
    let ts = ui.spot(rect(info.x, info.y + 4.0, info.w, 48.0), tr("Open playing app"), 10.0, Act::MediaOpen);
    ts.tip = Some(tr("Open playing app").into());

    a.cut_top(10.0);
    if t.duration > 0.0 {
        let now = t.now();
        let v = if loading { 0.25 } else { (now / t.duration).clamp(0.0, 1.0) as f32 };
        let prog = a.cut_top(18.0);
        let bar = rect(prog.x, prog.y + 1.0, prog.w, 4.0);
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        let ts = rect(prog.x, prog.y + 6.0, prog.w, 12.0);
        ui.text(&countdown(now as i64), rect(ts.x, ts.y, 44.0, ts.h), 10.5, 400, c.faint);
        ui.right(&countdown(t.duration as i64), rect(ts.right() - 44.0, ts.y, 44.0, ts.h), 10.5, 400, c.faint);
        a.cut_top(4.0);
    }
    let controls = a.cut_bottom(28.0);
    let m = controls.center(110.0, 26.0);
    let [p, k, n] = [0.0, 42.0, 84.0].map(|x| rect(m.x + x, m.y, 26.0, 26.0));
    ui.p.icon(g::PREV, p, 14.0, c.text.alpha(0.9));
    let s = ui.spot(p, tr("Previous"), 13.0, Act::Media(Cmd::Prev));
    s.tip = Some(tr("Previous").into());
    s.lift = 2.5;
    ui.p.circle(k.cx(), k.cy(), 13.0, c.text);
    let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
    ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, k, 12.0, ink);
    let play = ui.spot(k, if t.playing { tr("Pause") } else { tr("Play") }, 13.0, Act::Media(Cmd::Toggle));
    play.tip = Some(if t.playing { tr("Pause") } else { tr("Play") }.into());
    play.lift = 2.5;
    ui.p.icon(g::NEXT, n, 14.0, c.text.alpha(0.9));
    let s = ui.spot(n, tr("Next"), 13.0, Act::Media(Cmd::Next));
    s.tip = Some(tr("Next").into());
    s.lift = 2.5;
}

/// Addons screen: stores removed Quick settings icons and hidden bar islands, each with a `+` button
/// and description so users know its exact purpose and can add it back live.
pub fn addons(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(22.0, 18.0);
    let mut head = a.cut_top(38.0);
    ui.icon_button(head.cut_right(32.0).center(30.0, 30.0), g::CLOSE, tr("Close"), Act::Close).tip = Some(tr("Close").into());
    ui.text(tr("Addons"), head, 19.0, 600, c.text);
    a.cut_top(4.0);
    ui.text(tr("Click + on any item to restore it immediately"), a.cut_top(22.0), 12.5, 400, c.dim);
    a.cut_top(10.0);

    let hidden_quick: Vec<_> = TILE_INFO.iter().filter(|t| st.cfg.bar.hidden_quick.iter().any(|h| h == t.0)).collect();
    let hidden_islands: Vec<Island> = Island::ALL.iter().copied().filter(|i| !i.fixed() && !st.cfg.bar.order.contains(i)).collect();
    let total = (hidden_quick.len() + hidden_islands.len()) as f32;
    if total == 0.0 {
        ui.empty(a, g::APPS, tr("Nothing removed"), tr("Right-click a Quick settings tile or toggle a bar island to store it here"));
        return;
    }
    let h = (if !hidden_quick.is_empty() { 30.0 + hidden_quick.len() as f32 * 60.0 } else { 0.0 }) + (if !hidden_islands.is_empty() { 30.0 + hidden_islands.len() as f32 * 60.0 } else { 0.0 });
    ui.out.body = Some((a, h + 8.0));
}

pub fn addons_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let hidden_quick: Vec<_> = TILE_INFO.iter().filter(|t| st.cfg.bar.hidden_quick.iter().any(|h| h == t.0)).collect();
    if !hidden_quick.is_empty() {
        ui.text(tr("Quick settings tiles"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        for (id, gl, label, purpose) in hidden_quick {
            addon_row(ui, a.cut_top(58.0).inset(0.0, 3.0), *gl, tr(label), tr(purpose), Act::RestoreQuick((*id).into()));
        }
    }
    let hidden_islands: Vec<Island> = Island::ALL.iter().copied().filter(|i| !i.fixed() && !st.cfg.bar.order.contains(i)).collect();
    if !hidden_islands.is_empty() {
        ui.text(tr("Taskbar islands"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        for i in hidden_islands {
            addon_row(ui, a.cut_top(58.0).inset(0.0, 3.0), island_glyph(i), island_name(i), island_purpose(i), Act::RestoreIsland(i));
        }
    }
}

fn addon_row(ui: &mut Ui, r: smooth_core::Rect, glyph: char, title: &str, purpose: &str, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 14.0, c.card);
    let mut q = r.inset(12.0, 0.0);
    let icon = q.cut_left(36.0).center(34.0, 34.0);
    ui.p.fill(icon, 10.0, c.track);
    ui.p.icon(glyph, icon, 16.0, c.accent);
    q.cut_left(12.0);
    let add = q.cut_right(36.0).center(34.0, 34.0);
    ui.p.fill(add, 17.0, c.accent);
    ui.p.icon(g::ADD, add, 15.0, c.on_accent);
    let s = ui.spot(add, &format!("{} {title}", tr("Add")), 17.0, act);
    s.tip = Some(format!("{title} — {purpose}"));
    s.lift = 3.0;
    q.cut_right(10.0);
    ui.text(title, rect(q.x, q.y + 8.0, q.w, 19.0), 13.5, 600, c.text);
    ui.text(purpose, rect(q.x, q.y + 27.0, q.w, 17.0), 11.8, 400, c.dim);
}

fn island_glyph(i: Island) -> char {
    match i {
        Island::Memory => g::MEMORY,
        Island::Cpu => g::CPU,
        Island::Gpu => g::GPU,
        Island::Disk => g::DISK,
        Island::Network => g::NETWORK,
        Island::Ai => g::BOLT,
        Island::Github => g::CODE,
        Island::ScreenTime => g::TIMER,
        Island::Wallpaper => g::PICTURE,
        Island::Recent => g::CLOCK,
        _ => g::APPS,
    }
}
fn island_purpose(i: Island) -> &'static str {
    match i {
        Island::Memory => tr("Live RAM usage and top memory apps"),
        Island::Cpu => tr("Live processor load and history chart"),
        Island::Gpu => tr("Live GPU load, history chart and VRAM usage"),
        Island::Disk => tr("Free disk space and quick cleanup"),
        Island::Network => tr("Live download and upload speeds"),
        Island::Ai => tr("AI account plan limits and reset timers"),
        Island::Github => tr("Daily public GitHub contributions"),
        Island::ScreenTime => tr("Daily app screen time summary"),
        Island::Wallpaper => tr("Quick wallpaper gallery and switcher"),
        Island::Recent => tr("Recently used apps in a smooth popup"),
        _ => tr("Taskbar island"),
    }
}

/// Warning confirmation popup before resetting all settings to defaults.
pub fn confirm_reset(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(24.0, 20.0);
    let top = a.cut_top(48.0);
    let badge = top.center(46.0, 46.0);
    ui.p.fill(badge, 23.0, c.bad.alpha(0.18));
    ui.p.icon(g::WARN, badge, 22.0, c.bad);
    a.cut_top(10.0);
    ui.center(tr("Reset all settings to default?"), a.cut_top(26.0), 16.5, 600, c.text);
    a.cut_top(4.0);
    ui.center(tr("This restores theme, transparency, blur, bar layout and options immediately."), a.cut_top(38.0), 12.2, 400, c.dim);
    let btns = a.cut_bottom(38.0).columns(2, 10.0);
    ui.button(btns[0], None, tr("Cancel"), Kind::Normal, Act::Open(What::Settings(Page::General))).lift = 2.0;
    ui.p.fill(btns[1], 14.0, c.bad);
    ui.center(tr("Reset to default"), btns[1], 13.0, 600, smooth_core::color::Color::WHITE);
    let s = ui.spot(btns[1], tr("Reset to default"), 14.0, Act::ResetConfirm);
    s.tip = Some(tr("Restore every setting to its default value").into());
    s.lift = 2.0;
}

/// Ask permission before taking control of Windows notification banners (hiding duplicate pop-ups).
pub fn confirm_banners(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(24.0, 20.0);
    let top = a.cut_top(48.0);
    let badge = top.center(46.0, 46.0);
    ui.p.fill(badge, 23.0, c.accent.alpha(0.18));
    ui.p.icon(g::BELL, badge, 22.0, c.accent);
    a.cut_top(10.0);
    ui.center(tr("Let ORBPRISM handle notifications alone?"), a.cut_top(26.0), 16.0, 600, c.text);
    a.cut_top(4.0);
    ui.para(
        tr("This turns off Windows pop-up banners for your apps so only ORBPRISM shows one clean card. Notifications stay saved in Notification Center and are backed up to restore anytime."),
        a.cut_top(54.0),
        12.0,
        c.dim,
    );
    let btns = a.cut_bottom(38.0).columns(2, 10.0);
    ui.button(btns[0], None, tr("Keep Windows banners"), Kind::Normal, Act::Open(What::Settings(Page::Alerts))).lift = 2.0;
    ui.button(btns[1], None, tr("Take full control"), Kind::Primary, Act::TakeBanners(true)).lift = 2.0;
}
