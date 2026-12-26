//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(2.0);
    ui.field(nav.cut_top(34.0), Field::SettingsSearch, tr("Search settings…"), Some(g::SEARCH), 12.5);
    nav.cut_top(8.0);
    let searching = !ui.st.draft(Field::SettingsSearch).trim().is_empty();
    for x in Page::ALL {
        let r = nav.cut_top(37.0).inset(0.0, 1.5);
        let on = !searching && x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    let q = ui.st.draft(Field::SettingsSearch).trim().to_string();
    ui.text(if q.is_empty() { page(p).1 } else { tr("Search results") }, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    if !q.is_empty() {
        let hits = search_hits(&q);
        if hits.is_empty() {
            ui.empty(a, g::SEARCH, tr("No matching settings"), tr("Try another word"));
        } else {
            ui.out.body = Some((a, hits.len() as f32 * 56.0 + 12.0));
        }
        return;
    }
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let q = ui.st.draft(Field::SettingsSearch).trim().to_string();
    if !q.is_empty() {
        let c = ui.c;
        let mut a = ui.p.area();
        for (pg, title) in search_hits(&q) {
            let r = a.cut_top(56.0).inset(0.0, 3.0);
            ui.p.fill(r, ROW_RADIUS, c.card);
            let mut inner = r.inset(ROW_PAD, 0.0);
            let (gl, pname) = page(pg);
            ui.p.icon(gl, inner.cut_left(22.0), 15.0, c.accent);
            inner.cut_left(10.0);
            ui.p.icon(g::RIGHT, inner.cut_right(18.0), 12.0, c.faint);
            ui.text(tr(title), rect(inner.x, inner.y + 8.0, inner.w, 19.0), 13.5, 600, c.text);
            ui.text(pname, rect(inner.x, inner.y + 27.0, inner.w, 16.0), 11.5, 400, c.faint);
            ui.spot(r, tr(title), ROW_RADIUS, Act::OpenSetting(pg, tr(title).into())).detail = pname.into();
        }
        return;
    }
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

/// Live cross-page search index mapping keywords and setting labels to their page.
/// Exact page-name matches (e.g. typing "bar") come first so Enter jumps straight there.
pub fn search_hits(query: &str) -> Vec<(Page, &'static str)> {
    const INDEX: &[(Page, &str, &str)] = &[
        (Page::General, "Language", "lang english polski auto"),
        (Page::General, "What to call you", "name greeting user"),
        (Page::General, "Size", "scale small normal large larger ui zoom"),
        (Page::General, "Clock", "time 24h 12h format"),
        (Page::General, "Show seconds", "clock seconds tick time"),
        (Page::General, "Week starts on Monday", "calendar week monday sunday"),
        (Page::General, "Start with Windows", "autostart boot startup launch"),
        (Page::General, "Instant start at login", "fast logon login boot pre load"),
        (Page::General, "Replace the taskbar", "hide windows taskbar"),
        (Page::General, "Step aside for games", "fullscreen game mode"),
        (Page::General, "Reset to default settings", "reset restore default factory"),
        (Page::Look, "Theme", "dark light auto windows appearance"),
        (Page::Look, "Background", "live wallpaper solid glass blur"),
        (Page::Look, "Glass opacity", "transparency transparent alpha clear see through"),
        (Page::Look, "Blur strength", "frost frosted glass blur"),
        (Page::Look, "Quick settings tile size", "quick scale tiles size"),
        (Page::Look, "Music player in Home", "music player home card song"),
        (Page::Look, "Side music player above apps", "mini player side card song music float above"),
        (Page::Look, "Low-memory mode", "ram memory storage optimize low end battery"),
        (Page::Look, "Accent", "color colour wallpaper theme hue"),
        (Page::Look, "Typeface", "font family text segoe"),
        (Page::Look, "Transition animations", "motion smooth switch bounce transition"),
        (Page::Look, "Hover pop-up everywhere", "hover popup rise lift tooltip"),
        (Page::Look, "Pop-up height", "hover lift height"),
        (Page::Look, "Character", "springy calm motion style"),
        (Page::Look, "Speed", "relaxed normal snappy animation speed"),
        (Page::Look, "Scroll long titles", "marquee song title scroll"),
        (Page::Look, "Colour from the album cover", "album cover art color music"),
        (Page::Bar, "Bar style", "single bar islands connected dock"),
        (Page::Bar, "Place on the screen", "top bottom edge position"),
        (Page::Bar, "On every screen", "multi monitor displays"),
        (Page::Bar, "Hide by itself", "auto hide autohide"),
        (Page::Bar, "Edge pop-up lighting", "glow light edge popup auto hide wallpaper"),
        (Page::Bar, "Keep space for the bar", "reserve space maximized"),
        (Page::Bar, "Islands & placement", "order left middle right side clock status move gpu cpu ram"),
        (Page::Bar, "Magnify icons", "zoom magnify dock lens"),
        (Page::Bar, "Magnification size", "zoom scale magnify size"),
        (Page::Bar, "Addons", "removed hidden restore plus icon"),
        (Page::Bar, "Open when cursor stays on an island", "auto open hover island popup"),
        (Page::Bar, "Open delay", "auto open delay ms"),
        (Page::Bar, "Close when cursor leaves", "auto close cursor away"),
        (Page::Bar, "Close delay", "auto close timer ms delay"),
        (Page::Bar, "Show names while pointing", "labels tooltip hover bar"),
        (Page::Bar, "Recent apps", "recents history apps popup"),
        (Page::Bar, "Recent apps kept", "recents count limit"),
        (Page::Bar, "Screen time", "screen time usage today island"),
        (Page::Home, "Music", "media player home song next previous"),
        (Page::Home, "Timer and focus", "countdown timer focus"),
        (Page::Home, "Stash", "clipboard history copied"),
        (Page::Home, "To do", "tasks todo checklist"),
        (Page::Home, "Notifications", "alerts notes home"),
        (Page::Home, "Calendar", "holidays festival date agenda"),
        (Page::Home, "Length", "focus minutes duration"),
        (Page::Search, "Search the web with", "google duckduckgo bing brave"),
        (Page::Search, "Find files", "file search index"),
        (Page::Search, "Show recent apps", "start recents"),
        (Page::Search, "Show recent files", "start recent files"),
        (Page::Search, "Show all apps", "start app list"),
        (Page::Alerts, "Do not disturb", "quiet mute alerts dnd"),
        (Page::Alerts, "Top-right corner only", "toast single notification corner"),
        (Page::Alerts, "Control Windows banners", "duplicate windows popup banner takeover permission"),
        (Page::Alerts, "For how long", "notification duration seconds"),
        (Page::Alerts, "Offer login codes", "otp 2fa sms code"),
        (Page::Alerts, "Screenshots", "snip capture image"),
        (Page::Alerts, "Agents", "t3 code agent"),
        (Page::Keys, "Windows key", "win key shortcut"),
        (Page::Keys, "Alt+Tab", "switcher windows"),
        (Page::Keys, "Volume keys", "sound audio mute keys"),
        (Page::Keys, "Win+V", "clipboard shortcut"),
        (Page::Ai, "Codex", "ai limits usage"),
        (Page::Ai, "How much to show", "ai rings numbers names"),
        (Page::Ai, "Tell me about my limits", "ai warn notify"),
        (Page::Feeds, "Town", "weather city location"),
        (Page::Feeds, "Units", "celsius fahrenheit temperature"),
        (Page::Feeds, "Add a calendar", "ics google outlook calendar"),
        (Page::Feeds, "GitHub", "contributions profile user"),
        (Page::Privacy, "Remember what I copy", "clipboard privacy password"),
        (Page::Privacy, "Your data", "folder storage open"),
        (Page::About, "Look for new versions", "update version github"),
        (Page::About, "Quit", "exit close restore taskbar"),
    ];
    let needle = query.to_lowercase();
    let mut hits: Vec<(Page, &'static str)> = vec![];
    // Put matching page names first so typing "bar" + Enter jumps straight to Bar settings.
    for pg in Page::ALL {
        let name = page(pg).1;
        if name.to_lowercase().contains(&needle) {
            if let Some((_, first, _)) = INDEX.iter().find(|(p, _, _)| *p == pg) {
                hits.push((pg, *first));
            }
        }
    }
    for (pg, title, words) in INDEX {
        let matched = title.to_lowercase().contains(&needle) || tr(title).to_lowercase().contains(&needle) || page(*pg).1.to_lowercase().contains(&needle) || words.contains(&needle);
        if matched && !hits.iter().any(|h| h.0 == *pg && h.1 == *title) {
            hits.push((*pg, *title));
        }
    }
    hits
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        if let Some((target, until)) = &self.ui.st.settings_blink {
            let now = std::time::Instant::now();
            if *until > now && title == target.as_str() {
                let rem = until.duration_since(now).as_secs_f32();
                let pulse = ((rem * 7.5).sin().abs() * 0.72 + 0.28).clamp(0.0, 1.0);
                self.ui.p.fill(r, ROW_RADIUS, c.accent.alpha(pulse * 0.22));
                self.ui.p.stroke(r, ROW_RADIUS, 2.0, c.accent.alpha(pulse));
                if rem > 1.8 {
                    self.ui.out.scroll_to = Some(r);
                }
            }
        }
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Gpu => tr("GPU"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Recent => tr("Screen time (compact)"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Polski" => Lang::Pl));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Show seconds"), tr("Displays live seconds on the taskbar and Home clocks (ticks per second only when enabled)"), cfg.general.clock_seconds, |c| {
                c.general.clock_seconds ^= true
            });
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Instant start at login"), tr("Starts immediately when you sign in using per-user startup (Windows keeps the lock screen isolated)"), cfg.general.fast_start, |c| {
                c.general.fast_start ^= true
            });
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            l.section(tr("Reset"));
            l.button(tr("Reset to default settings"), tr("All changes apply live without Apply/OK; reset asks for confirmation first"), tr("Reset…"), Act::Open(What::ConfirmReset));
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Glass opacity"), &format!("{}% — {}", (cfg.look.tint * 100.0).round() as u32, tr("lower is more transparent")), 280.0) {
                let sw = rect(q.right() - 270.0, q.cy() - 13.0, 42.0, 26.0);
                let norm = (cfg.look.tint - 0.08) / 0.90;
                l.ui.slider_swatch(sw, cfg.look.tint, Swatch::Transparency);
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, norm, None, tr("Glass opacity"), Slide::Tint);
            }
            if let Some(q) = l.row(tr("Blur strength"), &format!("{}% — {}", (cfg.look.blur * 100.0).round() as u32, tr("0% is clear glass; 100% is heavily frosted")), 280.0) {
                let sw = rect(q.right() - 270.0, q.cy() - 13.0, 42.0, 26.0);
                l.ui.slider_swatch(sw, cfg.look.blur, Swatch::Blur);
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, cfg.look.blur, None, tr("Blur strength"), Slide::Blur);
            }
            if let Some(q) = l.row(tr("Quick settings tile size"), &format!("{}%", (cfg.look.quick_scale * 100.0).round() as u32), 280.0) {
                let norm = (cfg.look.quick_scale - 0.80) / 0.45;
                let sw = rect(q.right() - 270.0, q.cy() - 13.0, 42.0, 26.0);
                l.ui.slider_swatch(sw, norm, Swatch::Scale);
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, norm, None, tr("Quick settings tile size"), Slide::QuickScale);
            }
            l.toggle(tr("Music player in Home"), tr("Show the music player inside the Home panel"), cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Side music player above apps"), tr("Show a floating mini player card above apps while music plays"), cfg.look.side_player, |c| c.look.side_player ^= true);
            l.toggle(tr("Low-memory mode"), tr("Reduces RAM, disk cache, icon oversampling and polling for low-end devices"), cfg.look.low_power, |c| c.look.low_power ^= true);
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.toggle(tr("Transition animations"), tr("Smooth switching and movement animations across both the app and the taskbar"), cfg.look.transitions, |c| c.look.transitions ^= true);
            l.toggle(tr("Hover pop-up everywhere"), tr("Icons, buttons and holidays rise gently and show names on hover"), cfg.look.hover_popup, |c| c.look.hover_popup ^= true);
            if cfg.look.hover_popup {
                if let Some(q) = l.row(tr("Pop-up height"), &format!("{:.1} px", cfg.look.hover_lift), 280.0) {
                    let norm = (cfg.look.hover_lift - 1.0) / 9.0;
                    let sw = rect(q.right() - 270.0, q.cy() - 13.0, 42.0, 26.0);
                    l.ui.slider_swatch(sw, norm, Swatch::Lift);
                    let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                    l.ui.slider(r, norm, None, tr("Pop-up height"), Slide::HoverLift);
                }
            }
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Bar style"), tr("Separate floating islands or one continuous connected glass bar"), picks!(cfg.bar.connected, bar.connected; tr("Islands") => false, tr("Single bar") => true));
            l.pick(
                tr("Place on the screen"),
                &format!("{}: {}", tr("Current edge"), if cfg.bar.edge == Edge::Top { tr("Top") } else { tr("Bottom") }),
                picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top),
            );
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            l.toggle(tr("Edge pop-up lighting"), tr("Glow along the screen edge matching your wallpaper when calling the bar"), cfg.bar.edge_glow, |c| c.bar.edge_glow ^= true);
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Islands & placement"));
            l.note(tr("Move each island left or right below, or drag directly on the bar. Each badge shows its side relative to the bar."));
            let len = cfg.bar.order.len();
            let mid = cfg.bar.order.iter().position(|x| *x == Island::Pill).unwrap_or(len / 2);
            for (idx, i) in cfg.bar.order.iter().copied().enumerate() {
                let side_label = if idx < mid {
                    tr("Left")
                } else if idx == mid {
                    tr("Middle")
                } else {
                    tr("Right")
                };
                let edge_label = if cfg.bar.edge == Edge::Top { tr("Top") } else { tr("Bottom") };
                let sub = format!("{side_label} · {edge_label}");
                let fixed = i.fixed();
                if let Some(q) = l.row(island_name(i), &sub, if fixed { 78.0 } else { 126.0 }) {
                    let mut x = q.right();
                    if !fixed {
                        let off = rect(x - 42.0, q.cy() - 12.0, 42.0, 24.0);
                        l.ui.toggle(off, 0.0, 12.0, true, island_name(i), Act::Set(Rc::new(move |c| c.bar.order.retain(|v| *v != i))));
                        x -= 50.0;
                    }
                    let right_btn = rect(x - 30.0, q.cy() - 14.0, 28.0, 28.0);
                    let left_btn = rect(x - 62.0, q.cy() - 14.0, 28.0, 28.0);
                    if idx + 1 < len {
                        l.ui.icon_button(right_btn, g::RIGHT, tr("Move right"), Act::MoveIsland(i, 1)).tip = Some(tr("Move right").into());
                    }
                    if idx > 0 {
                        l.ui.icon_button(left_btn, g::LEFT, tr("Move left"), Act::MoveIsland(i, -1)).tip = Some(tr("Move left").into());
                    }
                }
            }
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && !cfg.bar.order.contains(i)) {
                l.switch(island_name(i), tr("Hidden — stored in Addons"), false, Act::Set(Rc::new(move |c| c.bar.order.push(i))));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Magnify icons"), tr("Smooth zoom with neighbor spacing"), cfg.bar.magnify, |c| c.bar.magnify ^= true);
            if cfg.bar.magnify {
                if let Some(q) = l.row(tr("Magnification size"), &format!("{:.2}x", cfg.bar.magnify_scale), 280.0) {
                    let norm = (cfg.bar.magnify_scale - 1.15) / 0.65;
                    let sw = rect(q.right() - 270.0, q.cy() - 13.0, 42.0, 26.0);
                    l.ui.slider_swatch(sw, norm, Swatch::Scale);
                    let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                    l.ui.slider(r, norm, None, tr("Magnification size"), Slide::Magnify);
                }
            }
            l.button(tr("Addons"), tr("Restore removed Quick settings tiles and hidden taskbar islands"), tr("Open Addons"), Act::Open(What::Addons));
            l.section(tr("Auto open & close"));
            l.toggle(tr("Open when cursor stays on an island"), tr("Automatically opens an island's panel smoothly when the pointer rests on it"), cfg.bar.auto_open, |c| c.bar.auto_open ^= true);
            if cfg.bar.auto_open {
                l.pick(tr("Open delay"), "", picks!(cfg.bar.auto_open_ms, bar.auto_open_ms; "0.3 s" => 300, "0.55 s" => 550, "0.8 s" => 800, "1.2 s" => 1200));
            }
            l.toggle(tr("Close when cursor leaves"), tr("Automatically closes open panels smoothly when the pointer moves away from the bar"), cfg.bar.auto_close, |c| c.bar.auto_close ^= true);
            if cfg.bar.auto_close {
                l.pick(tr("Close delay"), "", picks!(cfg.bar.auto_close_ms, bar.auto_close_ms; "0.2 s" => 200, "0.4 s" => 400, "0.7 s" => 700, "1.2 s" => 1200));
            }
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            l.toggle(tr("Recent apps"), tr("Tracks recently used apps for Start and the Recent apps popup"), cfg.bar.recent_apps, |c| c.bar.recent_apps ^= true);
            if cfg.bar.recent_apps {
                l.pick(tr("Recent apps kept"), "", picks!(cfg.bar.recent_count, bar.recent_count; "4" => 4, "6" => 6, "8" => 8, "12" => 12));
            }
            let st_on = cfg.bar.order.contains(&Island::ScreenTime);
            l.switch(
                tr("Screen time"),
                tr("Shows overall screen time and daily app usage on the taskbar"),
                st_on,
                Act::Set(Rc::new(move |c| {
                    if st_on {
                        c.bar.order.retain(|x| *x != Island::ScreenTime);
                    } else {
                        c.bar.order.push(Island::ScreenTime);
                    }
                })),
            );
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent apps"), "", cfg.bar.recent_apps, |c| c.bar.recent_apps ^= true);
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Top-right corner only"), tr("Shows one single notification in the top-right corner, never duplicated in the pill"), cfg.alerts.top_right, |c| c.alerts.top_right ^= true);
            if !cfg.alerts.top_right {
                l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            }
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            if cfg.alerts.take_banners {
                l.button(tr("Control Windows banners"), tr("Windows bottom-right banners are hidden so only ORBPRISM shows notifications"), tr("Restore Windows"), Act::TakeBanners(false));
            } else {
                l.button(tr("Control Windows banners"), tr("Stop duplicate Windows pop-ups and let ORBPRISM show notifications alone"), tr("Take control…"), Act::Open(What::ConfirmBanners));
            }
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            if st.claude_ready {
                l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
            } else {
                l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("ORBPRISM {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Reset to default settings"), tr("Opens a warning confirmation before restoring defaults"), tr("Reset…"), Act::Open(What::ConfirmReset));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 290.0) else { return };
    let c = l.ui.c;
    let choices = ["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let col = smooth_core::color::Color::parse(hex).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if hex.is_empty() {
            l.ui.center("A", r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = if hex.is_empty() { tr("Automatic") } else { hex };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
