//! Notifications that other apps show.
use crate::sqlite::Db;
use crate::Post;
use smooth_core::toast::{face, lines, Face};
use std::collections::HashSet;
use std::ffi::CStr;
use std::path::Path;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;
use windows::core::*;
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    /// Seconds since 1970, UTC.
    pub at: i64,
    pub face: Option<Face>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Windows does not let us read them.
    Denied,
    /// Everything there is, and which of it is new.
    All(Vec<Note>, Vec<u32>),
}
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Look,
    Remove(u32),
    Clear,
}

/// Read them from the list that Windows itself keeps. The official way to the words of a notification brings
/// some builds of Windows 11 down, along with whoever asked, as soon as there are three of them. It also leaves
/// out the pictures. `None` when the list cannot be read or looks different than expected. `known` are those
/// from the last time.
fn read(ids: &[u32], known: &[Note]) -> Option<Vec<Note>> {
    const ONE: &CStr = c"SELECT n.Payload, h.PrimaryId, n.ArrivalTime FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Id = ?1 ORDER BY n.ArrivalTime DESC LIMIT 1";
    let dir = std::env::var_os("LOCALAPPDATA")?;
    let db = Db::open(&Path::new(&dir).join(r"Microsoft\Windows\Notifications\wpndatabase.db"))?;
    let mut out = vec![];
    for id in ids {
        let Some([xml, sender, at]) = db.rows(ONE, *id as i64)?.pop().and_then(|r| <[String; 3]>::try_from(r).ok()) else { continue };
        let mut lines = lines(&xml);
        let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
        out.push(Note {
            id: *id,
            app: known.iter().find(|n| n.aumid == sender).map_or_else(|| crate::apps::sender_name(&sender), |n| n.app.clone()),
            aumid: sender,
            title,
            body: lines.join("\n"),
            at: at.parse::<i64>().unwrap_or(0) / 10_000_000 - 11_644_473_600,
            face: face(&xml),
        });
    }
    Some(out)
}
/// The official way, in case the other one stops working.
fn ask(n: &UserNotification) -> Result<Note> {
    // Windows does not say who sent it when the program was not installed as a package.
    let info = n.AppInfo().ok();
    let mut lines = vec![];
    for b in n.Notification()?.Visual()?.Bindings()? {
        for t in b.GetTextElements()? {
            let t = t.Text()?.to_string();
            if !t.trim().is_empty() {
                lines.push(t.trim().to_string());
            }
        }
    }
    let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
    Ok(Note {
        id: n.Id()?,
        app: info.as_ref().and_then(|i| i.DisplayInfo().ok()?.DisplayName().ok()).map(|s| s.to_string()).unwrap_or_default(),
        aumid: info.and_then(|i| i.AppUserModelId().ok()).map(|s| s.to_string()).unwrap_or_default(),
        title,
        body: lines.join("\n"),
        at: n.CreationTime()?.UniversalTime / 10_000_000 - 11_644_473_600,
        face: None,
    })
}

pub fn start(post: Post<Event>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("notifications", move || {
        let Ok(l) = UserNotificationListener::Current() else { return post(Event::Denied) };
        let allowed = |s: Result<UserNotificationListenerAccessStatus>| s.is_ok_and(|s| s == UserNotificationListenerAccessStatus::Allowed);
        if !allowed(l.GetAccessStatus()) && !allowed(l.RequestAccessAsync().and_then(|a| a.join())) {
            post(Event::Denied);
        }
        let mut last: Vec<Note> = vec![];
        // What there was at the last look, words or not.
        let (mut looked, mut late): (Vec<u32>, u32) = (vec![], 0);
        let mut seen: Option<HashSet<u32>> = None;
        loop {
            // The change event only works for packaged apps, so look every now and then.
            // One look costs well under a millisecond when nothing changed.
            match rx.recv_timeout(Duration::from_millis(1500)) {
                Ok(Cmd::Remove(id)) => {
                    let _ = l.RemoveNotification(id);
                }
                Ok(Cmd::Clear) => {
                    let _ = l.ClearNotifications();
                }
                Ok(Cmd::Look) | Err(RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
            if !allowed(l.GetAccessStatus()) {
                continue;
            }
            let Ok(list) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else { continue };
            let ids: Vec<u32> = (&list).into_iter().filter_map(|n| n.Id().ok()).collect();
            if seen.is_some() && ids.len() == looked.len() && ids.iter().all(|i| looked.contains(i)) {
                continue;
            }
            let mut now = match read(&ids, &last) {
                Some(v) => v,
                None if late < 5 => {
                    late += 1;
                    continue;
                }
                None => list.into_iter().filter_map(|n| ask(&n).ok()).collect(),
            };
            // One that is not written down yet is there the next time. If it never is, that is that.
            late = if now.len() < ids.len() && late < 5 { late + 1 } else { 0 };
            looked = if late == 0 { ids } else { vec![] };
            now.retain(|n| !n.title.is_empty() || !n.body.is_empty());
            now.sort_by_key(|n| std::cmp::Reverse(n.at));
            let ids: HashSet<u32> = now.iter().map(|n| n.id).collect();
            // What was there before we started is not news.
            let new = seen.as_ref().map_or(vec![], |s| ids.difference(s).copied().collect());
            seen = Some(ids);
            if now != last {
                last = now.clone();
                post(Event::All(now, new));
            }
        }
    });
    tx
}

const SETTINGS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
static BACKUP_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn banner_backup_file() -> std::path::PathBuf {
    crate::util::data_dir().join("banners-backup.txt")
}

fn load_banner_backup() -> std::collections::BTreeMap<String, Option<u32>> {
    let Ok(text) = std::fs::read_to_string(banner_backup_file()) else { return Default::default() };
    text.lines()
        .filter_map(|line| {
            let (app, val) = line.split_once('\t')?;
            let orig = if val.is_empty() { None } else { val.parse::<u32>().ok() };
            Some((app.to_string(), orig))
        })
        .collect()
}

fn save_banner_backup(map: &std::collections::BTreeMap<String, Option<u32>>) -> bool {
    let mut out = String::new();
    for (app, orig) in map {
        out.push_str(app);
        out.push('\t');
        if let Some(v) = orig {
            out.push_str(&v.to_string());
        }
        out.push('\n');
    }
    smooth_core::store::write_atomic(&banner_backup_file(), out.as_bytes()).is_ok()
}

/// Keep critical Windows security and maintenance alerts visible even during banner takeover.
fn is_critical_system_alert(aumid: &str) -> bool {
    let low = aumid.to_ascii_lowercase();
    low.starts_with("windows.systemtoast.security") || low.starts_with("windows.defender") || low.contains("securitycenter") || low.contains("windowsupdate") || low.contains("bitlocker")
}

/// Suppress Windows' native bottom-right banner for one app while keeping `ShowInActionCenter = 1`
/// so notifications still reach Notification Center and ORBPRISM.
pub fn suppress_app_banner(aumid: &str) {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    if aumid.is_empty() || aumid.contains('\\') || is_critical_system_alert(aumid) {
        return;
    }
    let _g = BACKUP_LOCK.lock().ok();
    let path = format!(r"{SETTINGS_KEY}\{aumid}");
    let mut backup = load_banner_backup();
    if !backup.contains_key(aumid) {
        backup.insert(aumid.to_string(), crate::util::reg_u32(HKEY_CURRENT_USER, &path, "ShowBanner"));
        if !save_banner_backup(&backup) {
            return;
        }
    }
    let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, &path, "ShowBanner", 0);
    let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, &path, "ShowInActionCenter", 1);
}

/// Suppress Windows' native bottom-right banners for every registered app under
/// `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings`,
/// saving each app's original `ShowBanner` value in `banners-backup.txt` before modifying anything.
pub fn take_over_banners() -> usize {
    use windows::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ};
    let mut root = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(SETTINGS_KEY), Some(0), KEY_READ, &mut root) }.is_err() {
        return 0;
    }
    let mut apps = vec![];
    let mut idx = 0u32;
    let mut buf = [0u16; 512];
    loop {
        let mut len = buf.len() as u32;
        let ok = unsafe { RegEnumKeyExW(root, idx, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None) };
        if ok.is_err() {
            break;
        }
        let name = String::from_utf16_lossy(&buf[..len as usize]);
        if !name.is_empty() && !is_critical_system_alert(&name) {
            apps.push(name);
        }
        idx += 1;
    }
    unsafe {
        let _ = RegCloseKey(root);
    }
    let _g = BACKUP_LOCK.lock().ok();
    let mut backup = load_banner_backup();
    let mut dirty = false;
    for app in &apps {
        if !backup.contains_key(app) {
            let path = format!(r"{SETTINGS_KEY}\{app}");
            backup.insert(app.clone(), crate::util::reg_u32(HKEY_CURRENT_USER, &path, "ShowBanner"));
            dirty = true;
        }
    }
    // Never overwrite user notification settings if the backup could not be saved first.
    if dirty && !save_banner_backup(&backup) {
        return 0;
    }
    let mut count = 0usize;
    for app in apps {
        let path = format!(r"{SETTINGS_KEY}\{app}");
        let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, &path, "ShowBanner", 0);
        let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, &path, "ShowInActionCenter", 1);
        count += 1;
    }
    count
}

/// Restore every app's original `ShowBanner` setting saved before takeover.
pub fn restore_banners() {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    let _g = BACKUP_LOCK.lock().ok();
    let backup = load_banner_backup();
    for (app, orig) in backup {
        let path = format!(r"{SETTINGS_KEY}\{app}");
        match orig {
            Some(v) => {
                let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, &path, "ShowBanner", v);
            }
            None => crate::util::reg_delete(HKEY_CURRENT_USER, &path, "ShowBanner"),
        }
    }
    let _ = std::fs::remove_file(banner_backup_file());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn critical_windows_security_alerts_are_never_silenced() {
        assert!(is_critical_system_alert("Windows.SystemToast.SecurityAndMaintenance"));
        assert!(is_critical_system_alert("Windows.Defender.SecurityCenter"));
        assert!(is_critical_system_alert("Microsoft.WindowsUpdate.Notification"));
        assert!(!is_critical_system_alert("com.spotify.client"));
        assert!(!is_critical_system_alert("Microsoft.VisualStudioCode"));
    }
}
