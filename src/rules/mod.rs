pub mod age;
mod games;

use crate::{
    app::with, domain::Config, domain::kind::ignored, domain::pins::key, fence, i18n::T, keep, report, shell, shell::hide::Desk, store,
    tray, win::buttons_down,
};
use std::{
    collections::HashSet,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    time::Duration,
};
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::WM_APP};

pub const WM_DESK: u32 = WM_APP + 20;
pub const TIMER: usize = tray::timers::RULES;
const OWN_SHORTCUT: &str = "Rust Desktop Icons.lnk";
const SETTLE: Duration = Duration::from_secs(10);
const RETRY_MS: u32 = 3000;

fn settled(p: &Path) -> bool {
    let Ok(m) = fs::metadata(p) else { return false };
    [m.modified(), m.created()].into_iter().flatten().filter_map(|t| t.elapsed().ok()).all(|age| age >= SETTLE)
}

fn remember(seen: &mut HashSet<String>, now: impl IntoIterator<Item = PathBuf>, pending: &HashSet<String>) {
    seen.retain(|k| PathBuf::from(k).exists());
    for p in now {
        let k = key(&p);
        if !pending.contains(&k) {
            seen.insert(k);
        }
    }
}

fn entries(desks: &[PathBuf]) -> Option<HashSet<PathBuf>> {
    let mut all = HashSet::new();
    for d in desks {
        let list = fs::read_dir(d).map_err(|e| report::log(&format!("auto-sort: cannot list {} ({e})", d.display()))).ok()?;
        all.extend(list.flatten().map(|e| e.path()));
    }
    Some(all)
}

fn keys_of(paths: impl IntoIterator<Item = PathBuf>) -> HashSet<String> {
    paths.into_iter().map(|p| key(&p)).collect()
}

fn movable(p: &Path) -> bool {
    let hidden = fs::metadata(p).is_ok_and(|m| m.file_attributes() & 0x6 != 0);
    !ignored(&store::name(p), hidden, OWN_SHORTCUT)
}

fn put(cfg: &Config, p: &Path, (f, t): (u64, u64), keep: bool) -> Result<bool, String> {
    if keep {
        return keep::place(std::slice::from_ref(&p.to_path_buf()), f, t).into_iter().next().map_or(Ok(true), Err);
    }
    let Some(tab) = cfg.tab(f, t) else { return Ok(false) };
    store::move_into(p, &store::tab_dir(tab)).map(|_| true).map_err(|e| format!("{} ({e})", store::name(p)))
}

pub fn watch(tray: HWND) {
    age::start();
    bind(tray);
}

pub fn bind(tray: HWND) {
    let desks = shell::desktops();
    let Some(desk) = desks.first() else { return report::log("auto-sort: no desktop folder") };
    let (seen, w) = (entries(&desks).map(keys_of), desks.iter().filter_map(|d| shell::Watch::new(tray, d, WM_DESK)).collect::<Vec<_>>());
    if w.is_empty() && with(|a| a.cfg.auto_sort) == Some(true) {
        report::cannot_start(T::AutoSort, &desk.display().to_string());
    }
    with(|a| {
        a.seen = seen.or(a.seen.take());
        a.desk = w;
    });
}

pub fn changed() {
    tray::timers::set(TIMER, Some(2000));
}

pub fn ignore(p: PathBuf) {
    with(|a| a.seen.as_mut().map(|s| s.insert(key(&p))));
}

pub fn uncover(paths: &[PathBuf]) -> bool {
    if paths.is_empty() || !keep::live() {
        return true;
    }
    if buttons_down() {
        return false;
    }
    let Some(d) = Desk::open() else {
        return false;
    };
    d.uncover(paths, &fence::footprints())
}

pub fn run(tray: bool, all: bool) {
    crate::undo::step(|| sort(tray, all));
}

fn sort(tray: bool, all: bool) {
    if tray {
        tray::timers::set(TIMER, None);
    }
    keep::reconcile();
    let (desks, user) = (shell::desktops(), shell::desktop());
    let Some((cfg, seen)) = with(|a| (a.cfg.clone(), a.seen.clone())) else { return };
    let (mut moved, mut errors, mut pending) = (0, vec![], HashSet::new());
    let (pinned, keep) = (cfg.pin_keys(), cfg.keep_on_desktop && keep::live());
    let Some(listed) = entries(&desks) else { return };
    let reach = |p: &Path| keep || p.parent() == user.as_deref();
    let loose: Vec<PathBuf> = listed.into_iter().filter(|p| reach(p) && movable(p) && !pinned.contains(&key(p))).collect();
    let fresh: Vec<PathBuf> = seen.map_or(vec![], |seen| loose.iter().filter(|p| !seen.contains(&key(p))).cloned().collect());
    if all || cfg.auto_sort {
        let known = games::Known::new();
        for p in if all { loose } else { fresh.clone() } {
            if !all && !settled(&p) {
                pending.insert(key(&p));
                continue;
            }
            let kinds = games::kinds(&p, &known);
            match cfg.target_for(&store::name(&p), &kinds).map(|ft| put(&cfg, &p, ft, keep)) {
                Some(Ok(true)) => moved += 1,
                Some(Err(e)) => errors.push(e),
                Some(Ok(false)) => {}
                None => games::wait(&p, &kinds),
            }
        }
    }
    let left: Vec<PathBuf> = fresh.into_iter().filter(|p| p.exists() && with(|a| a.cfg.is_pinned(p)) == Some(false)).collect();
    let (ready, wait): (Vec<_>, Vec<_>) = left.into_iter().partition(|p| settled(p));
    pending.extend(wait.iter().map(|p| key(p)));
    if !uncover(&ready) {
        pending.extend(ready.iter().map(|p| key(p)));
    }
    if let Some(now) = entries(&desks) {
        with(|a| {
            let mut seen = a.seen.take().unwrap_or_default();
            remember(&mut seen, now, &pending);
            a.seen = Some(seen);
        });
    }
    if tray && !pending.is_empty() {
        tray::timers::set(TIMER, Some(RETRY_MS));
    }
    if moved > 0 {
        fence::reload_all();
    }
    report::failures(T::ErrMove, &errors);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{File, FileTimes},
        os::windows::fs::{FileTimesExt, OpenOptionsExt},
        time::SystemTime,
    };

    #[test]
    fn files_wait_until_written_and_hidden_ones_stay() {
        let d = std::env::temp_dir().join(format!("rdi-rules-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let (new, old, copied) = (d.join("new.txt"), d.join("old.txt"), d.join("copied.txt"));
        for p in [&new, &old, &copied] {
            fs::write(p, "x").unwrap();
        }
        let past = SystemTime::now() - Duration::from_secs(60);
        let open = |p: &Path| File::options().write(true).custom_flags(0x0200_0000).open(p).unwrap();
        open(&old).set_times(FileTimes::new().set_modified(past).set_created(past)).unwrap();
        open(&copied).set_times(FileTimes::new().set_modified(past)).unwrap();
        assert!(!settled(&new) && settled(&old) && !settled(&copied) && !settled(&d.join("missing")));
        let hidden = d.join("hidden.txt");
        fs::write(&hidden, "h").unwrap();
        std::process::Command::new("attrib").arg("+h").arg(&hidden).status().unwrap();
        assert!(movable(&old) && !movable(&hidden) && !movable(&d.join("a.crdownload")) && !movable(&d.join(OWN_SHORTCUT)));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn remember_keeps_omitted_existing_files() {
        let d = std::env::temp_dir().join(format!("rdi-seen-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let (orig, paste, gone) = (d.join("orig.txt"), d.join("paste.txt"), d.join("gone.txt"));
        fs::write(&orig, "a").unwrap();
        fs::write(&paste, "b").unwrap();
        fs::write(&gone, "c").unwrap();
        let mut seen = HashSet::from([key(&orig), key(&gone)]);
        let pending = HashSet::from([key(&paste)]);
        fs::remove_file(&gone).unwrap();
        let other_case = PathBuf::from(key(&orig).to_uppercase());
        remember(&mut seen, [paste.clone(), other_case], &pending);
        assert!(seen.contains(&key(&orig)), "incomplete listing must not drop the original");
        assert!(seen.contains(&key(&orig).to_lowercase()));
        assert!(!seen.contains(&key(&paste)), "pending paste stays fresh");
        assert!(!seen.contains(&key(&gone)), "deleted path is forgotten");
        fs::remove_dir_all(d).unwrap();
    }
}
