mod client;
mod credentials;
mod format;
mod worker;

use crate::{
    app::{self, with},
    domain::note::{
        Doc, clean,
        sync::{Base, Binding},
    },
    fence, mail, report, tray,
    win::msgbox,
};
use std::{
    cell::Cell,
    sync::atomic::{AtomicU64, Ordering},
};
use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
use worker::{Job, Outcome, Reply};

pub const WM_RESULT: u32 = WM_APP + 120;
static EPOCH: AtomicU64 = AtomicU64::new(0);

fn epoch() -> u64 {
    EPOCH.load(Ordering::Acquire)
}
thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

pub fn init() {
    tray::timers::set(tray::timers::TRILIUM, Some(15_000));
    tick();
}

pub fn canonical(text: &str) -> String {
    clean(&Doc::parse(text).text())
}

fn editing(tab: u64) -> bool {
    with(|a| a.views.iter().any(|v| v.note.as_ref().is_some_and(|n| n.tab == tab))).unwrap_or(false)
}

pub fn tick() {
    if BUSY.with(Cell::get) {
        return;
    }
    let Some(h) = tray::hwnd() else { return };
    let jobs = with(|a| {
        a.cfg
            .fences
            .iter()
            .flat_map(|f| &f.tabs)
            .filter_map(|tab| {
                let binding = tab.trilium.as_ref().filter(|b| !b.paused)?;
                let text = tab.note.as_ref()?;
                let editor = a.views.iter().filter_map(|v| v.note.as_ref()).find(|n| n.tab == tab.id);
                if editor.is_some_and(|n| canonical(&n.ed.doc.text()) != canonical(text)) {
                    return None;
                }
                Some(Job { tab: tab.id, binding: binding.clone(), local: canonical(text), editing: editor.is_some(), epoch: epoch() })
            })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    if jobs.is_empty() {
        return;
    }
    BUSY.with(|b| b.set(true));
    let hwnd = h.0 as isize;
    std::thread::spawn(move || {
        let replies = worker::run(jobs);
        mail::post(HWND(hwnd as _), WM_RESULT, replies);
    });
}

pub fn connect(h: HWND, tab: u64) {
    let old = with(|a| a.cfg.fences.iter().flat_map(|f| &f.tabs).find(|t| t.id == tab)?.trilium.clone()).flatten();
    if msgbox(
        Some(h),
        "Enter the Trilium server HTTPS address in the next field, then press Enter.\nExample: https://notes.example.com\n\nPress Escape to cancel.",
        MB_OKCANCEL | MB_ICONINFORMATION,
        false,
    ) != IDOK
    {
        return;
    }
    let initial = old.as_ref().map_or_else(String::new, |b| b.server.clone());
    crate::prompt::ask_any(&initial, move |input| {
        let server = match client::server_url(&input) {
            Ok(server) => server,
            Err(e) => return error(h, &e),
        };
        let exists = with(|a| a.cfg.fences.iter().flat_map(|f| &f.tabs).any(|t| t.id == tab && t.note.is_some())).unwrap_or(false);
        if !exists {
            return;
        }
        finish_connect(h, tab, server, old.as_ref().map_or("", |b| b.note_id.as_str()));
    });
}

fn finish_connect(h: HWND, tab: u64, server: String, initial_id: &str) {
    match credentials::ask(h, &server, initial_id) {
        Ok(Some(note_id)) => {
            EPOCH.fetch_add(1, Ordering::AcqRel);
            app::edit(|a| {
                if let Some(t) = a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == tab && t.note.is_some()) {
                    t.trilium = Some(Binding { note_id, server, ..Binding::default() });
                }
            });
            tick();
        }
        Ok(None) => {}
        Err(e) => error(h, &e),
    }
}

pub fn disconnect(tab: u64) {
    EPOCH.fetch_add(1, Ordering::AcqRel);
    app::edit(|a| {
        if let Some(t) = a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == tab) {
            t.trilium = None;
        }
    });
}

pub fn resume(tab: u64) {
    EPOCH.fetch_add(1, Ordering::AcqRel);
    app::edit(|a| {
        if let Some(b) = a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == tab).and_then(|t| t.trilium.as_mut()) {
            b.paused = false;
        }
    });
    tick();
}

fn current(job: &Job) -> bool {
    if job.epoch != epoch() {
        return false;
    }
    with(|a| {
        a.cfg
            .fences
            .iter()
            .flat_map(|f| &f.tabs)
            .find(|t| t.id == job.tab)
            .is_some_and(|t| t.note.is_some() && t.trilium.as_ref() == Some(&job.binding))
    })
    .unwrap_or(false)
}

pub fn received(lp: LPARAM) {
    let Some(replies) = mail::take::<Vec<Reply>>(lp) else { return };
    for Reply { job, outcome } in replies {
        if !current(&job) {
            continue;
        }
        match outcome {
            Ok(Outcome::Ready { base, pull }) => {
                if pull.is_some() && editing(job.tab) {
                    continue;
                }
                app::edit(|a| {
                    let Some(t) = a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == job.tab) else { return };
                    if pull.is_some() && t.note.as_ref().is_none_or(|n| canonical(n) != job.local) {
                        return;
                    }
                    if let Some(text) = pull {
                        t.note = Some(text);
                    }
                    if let Some(b) = &mut t.trilium {
                        b.base = Some(base);
                    }
                });
                fence::restyle_all();
            }
            Ok(Outcome::Conflict(remote)) if !editing(job.tab) => {
                let choice = msgbox(
                    tray::hwnd(),
                    &format!(
                        "Trilium: both versions differ (note {}).\n\nYes: keep the desktop version and upload it.\nNo: replace the desktop version with Trilium.\nCancel: pause this note.\n\nA Trilium revision is created before upload.",
                        job.binding.note_id
                    ),
                    MB_YESNOCANCEL | MB_ICONWARNING | MB_DEFBUTTON3,
                    false,
                );
                if !current(&job) {
                    continue;
                }
                app::edit(|a| {
                    let Some(t) = a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == job.tab) else { return };
                    let local = t.note.as_ref().map(|n| canonical(n));
                    let Some(b) = t.trilium.as_mut() else { return };
                    match choice {
                        IDYES => b.base = Some(Base { local: remote.local, remote_hash: remote.hash }),
                        IDNO => b.base = local.map(|local| Base { local, remote_hash: String::new() }),
                        _ => b.paused = true,
                    }
                });
            }
            Ok(Outcome::Conflict(_) | Outcome::Deferred) => {}
            Err(e) => {
                app::edit(|a| {
                    if let Some(b) =
                        a.cfg.fences.iter_mut().flat_map(|f| &mut f.tabs).find(|t| t.id == job.tab).and_then(|t| t.trilium.as_mut())
                    {
                        b.paused = true;
                    }
                });
                error(
                    tray::hwnd().unwrap_or_default(),
                    &format!(
                        "Synchronization paused for note {}.\n{e}\nUse Trilium: resume in the note menu after resolving the problem.",
                        job.binding.note_id
                    ),
                );
            }
        }
    }
    BUSY.with(|b| b.set(false));
}

fn error(h: HWND, message: &str) {
    report::log(&format!("Trilium: {message}"));
    msgbox(Some(h), &format!("Trilium\n\n{message}"), MB_OK | MB_ICONWARNING, false);
}
