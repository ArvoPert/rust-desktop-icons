use super::data;
use std::path::PathBuf;
use windows::{
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            Com::STGMEDIUM,
            DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::{DROPEFFECT_COPY, DROPEFFECT_MOVE, OleGetClipboard, OleSetClipboard, ReleaseStgMedium},
        },
    },
    core::w,
};

fn effect_format() -> u16 {
    unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) as u16 }
}

pub fn set(paths: &[PathBuf], cut: bool) -> bool {
    let Some(obj) = data::object(paths) else { return false };
    let effect = if cut { DROPEFFECT_MOVE.0 } else { DROPEFFECT_COPY.0 };
    data::set_global(&obj, effect_format(), &effect.to_le_bytes()) && unsafe { OleSetClipboard(&obj).is_ok() }
}

pub fn get() -> Option<(Vec<PathBuf>, bool)> {
    unsafe {
        let obj = OleGetClipboard().ok()?;
        let files = data::files(&obj);
        let cut = obj.GetData(&data::format(effect_format())).ok().is_some_and(|mut m: STGMEDIUM| {
            let g: HGLOBAL = m.u.hGlobal;
            let p = GlobalLock(g) as *const u32;
            let v = !p.is_null() && *p & DROPEFFECT_MOVE.0 != 0;
            let _ = GlobalUnlock(g);
            ReleaseStgMedium(&mut m);
            v
        });
        (!files.is_empty()).then_some((files, cut))
    }
}

const UNICODE: u32 = 13;

fn note_format() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("RustDesktopIcons.NoteMarkup")) }
}

fn global_wide(text: &str) -> Option<HGLOBAL> {
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).ok()?;
        let p = GlobalLock(g) as *mut u16;
        if p.is_null() {
            let _ = GlobalFree(Some(g));
            return None;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
        let _ = GlobalUnlock(g);
        Some(g)
    }
}

fn read_wide(g: HGLOBAL) -> Option<String> {
    unsafe {
        let p = GlobalLock(g) as *const u16;
        let s = (!p.is_null()).then(|| {
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
        });
        let _ = GlobalUnlock(g);
        s
    }
}

fn set_formats(h: HWND, parts: &[(u32, &str)]) -> bool {
    let mut globals = Vec::with_capacity(parts.len());
    for &(_, text) in parts {
        let Some(g) = global_wide(text) else {
            for g in globals {
                unsafe {
                    let _ = GlobalFree(Some(g));
                }
            }
            return false;
        };
        globals.push(g);
    }
    unsafe {
        let done = OpenClipboard(Some(h)).is_ok() && {
            let set = EmptyClipboard().is_ok()
                && parts.iter().zip(&globals).all(|(&(fmt, _), g)| SetClipboardData(fmt, Some(HANDLE(g.0))).is_ok());
            let _ = CloseClipboard();
            set
        };
        if !done {
            for g in globals {
                let _ = GlobalFree(Some(g));
            }
        }
        done
    }
}

pub fn set_text(h: HWND, text: &str) -> bool {
    set_formats(h, &[(UNICODE, text)])
}

pub fn set_note(h: HWND, plain: &str, markup: &str) -> bool {
    set_formats(h, &[(UNICODE, plain), (note_format(), markup)])
}

pub fn text(h: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(h)).ok()?;
        let out = GetClipboardData(UNICODE).ok().and_then(|d| read_wide(HGLOBAL(d.0)));
        let _ = CloseClipboard();
        out
    }
}

pub fn note(h: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(h)).ok()?;
        let out = GetClipboardData(note_format()).ok().and_then(|d| read_wide(HGLOBAL(d.0)));
        let _ = CloseClipboard();
        out
    }
}
