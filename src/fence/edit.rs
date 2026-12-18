use super::{cell, label_font, layout, metrics, reload, title_font, update_tab, view};
use crate::domain::side::Side;
use crate::{
    app::{Rename, with},
    domain::names,
    i18n::T,
    report, shell, store,
    win::*,
};
use std::path::PathBuf;
use windows::Win32::{
    Foundation::*,
    Graphics::Gdi::{ClientToScreen, HFONT},
    UI::{
        Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN},
        WindowsAndMessaging::*,
    },
};

fn label_rect(h: HWND, path: &PathBuf) -> Option<RECT> {
    let s = |v| scale(h, v);
    let icon = metrics(h).1;
    let g = layout::geo_now(h);
    let shape = super::shape(h, g.grid_w());
    with(|a| {
        let flow = layout::flow(a, h, g.grid_w(), shape)?;
        let v = a.view(h)?;
        let i = v.items.iter().position(|it| &it.path == path)?;
        let (x, y) = v.edit_pos.filter(|_| v.edit.as_ref().is_some_and(|(_, t)| matches!(t, Rename::Item(p) if p == path))).unwrap_or_else(|| flow.origin(i));
        let origin = g.cell((x, y - v.scroll), (shape.w, shape.h));
        let r = cell::label_at(origin, shape, icon, s);
        Some(RECT { top: r.top - s(2), bottom: r.top + s(22), left: r.left - s(10), right: r.right + s(10) })
    })
    .flatten()
}

pub fn key(msg: &MSG) -> bool {
    let k = msg.wParam.0 as u16;
    if msg.message != WM_KEYDOWN || (k != VK_RETURN.0 && k != VK_ESCAPE.0) {
        return false;
    }
    let found = with(|a| a.views.iter().find(|v| v.edit.as_ref().is_some_and(|e| e.0 == msg.hwnd)).map(|v| v.hwnd));
    let Some(parent) = found.flatten() else { return false };
    finish(parent, k == VK_RETURN.0);
    true
}

fn open(h: HWND, r: RECT, text: &str, font: HFONT, target: Rename, field: Field, pos: Option<(i32, i32)>) {
    let mut p = POINT { x: r.left, y: r.top };
    let _ = unsafe { ClientToScreen(h, &mut p) };
    let at = RECT { left: p.x, top: p.y, right: p.x + r.right - r.left, bottom: p.y + r.bottom - r.top };
    if let Some(e) = edit_popup(h, at, text, font, field) {
        view(h, |v| {
            v.edit = Some((e, target));
            v.edit_pos = pos;
        });
    }
}

pub(super) fn title(h: HWND) {
    let Some((text, tab, font)) = with(|a| {
        let t = a.fence_of(h)?.active();
        let (text, tab) = (t.title.clone(), t.id);
        Some((text, tab, title_font(a, h)))
    })
    .flatten() else {
        return;
    };
    if layout::borderless(h) && view(h, |v| !std::mem::replace(&mut v.reveal, true)) == Some(true) {
        super::render(h);
    }
    let (g, wide) = (layout::geo_now(h), scale(h, 220));
    let pad = scale(h, 5).min(g.bar / 4);
    let (x0, y0, x1, _) = g.bar_rect();
    let (left, right) = match g.side {
        Side::Left => (x0 + pad, x0 + wide),
        Side::Right => (x1 - wide, x1 - pad),
        _ => (x0 + pad, x1 - pad),
    };
    open(h, RECT { left, top: y0 + pad, right, bottom: y0 + g.bar - pad }, &text, font, Rename::Title(tab), Field::Center, None);
}

pub(super) fn item(h: HWND, path: &PathBuf) {
    if crate::domain::system::Sys::of(path).is_some() {
        return;
    }
    let Some((text, font, pos, r)) = with(|a| {
        let s = |v| scale(h, v);
        let icon = metrics(h).1;
        let g = layout::geo_now(h);
        let shape = super::shape(h, g.grid_w());
        let flow = layout::flow(a, h, g.grid_w(), shape)?;
        let v = a.view(h)?;
        let i = v.items.iter().position(|it| &it.path == path)?;
        let pos = flow.origin(i);
        let origin = g.cell((pos.0, pos.1 - v.scroll), (shape.w, shape.h));
        let lab = cell::label_at(origin, shape, icon, s);
        let r = RECT { top: lab.top - s(2), bottom: lab.top + s(22), left: lab.left - s(10), right: lab.right + s(10) };
        Some((String::from_utf16_lossy(&v.items[i].name), label_font(a, h), pos, r))
    })
    .flatten() else {
        return;
    };
    open(h, r, &text, font, Rename::Item(path.clone()), Field::Center, Some(pos));
}

pub(super) fn follow(h: HWND) {
    let Some((e, path)) = with(|a| match a.view(h)?.edit.as_ref() {
        Some((e, Rename::Item(p))) => Some((*e, p.clone())),
        _ => None,
    })
    .flatten() else {
        return;
    };
    let Some(r) = label_rect(h, &path) else { return };
    let mut p = POINT { x: r.left, y: r.top };
    let _ = unsafe { ClientToScreen(h, &mut p) };
    let (w, ht) = (r.right - r.left, r.bottom - r.top);
    let _ = unsafe { SetWindowPos(e, None, p.x, p.y, w, ht, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
}

pub(super) fn finish(h: HWND, commit: bool) {
    crate::undo::step(|| commit_edit(h, commit));
}

fn commit_edit(h: HWND, commit: bool) {
    let Some((e, target)) = with(|a| {
        let v = a.view(h)?;
        v.edit_pos = None;
        v.edit.take()
    })
    .flatten() else {
        return;
    };
    let text = take_text(e);
    if !commit {
        return;
    }
    match target {
        Rename::Title(tab) if !text.trim().is_empty() => {
            update_tab(h, tab, |t| t.title = text.trim().chars().filter(|c| !c.is_control()).take(64).collect())
        }
        Rename::Item(path) => {
            let shown = with(|a| a.view(h)?.items.iter().find(|i| i.path == path).map(|i| String::from_utf16_lossy(&i.name))).flatten();
            let file = store::name(&path);
            if let Some(name) = names::renamed(&file, shown.as_deref().unwrap_or(&file), &text) {
                let dest = path.with_file_name(&name);
                let result = if dest.exists() && !shell::same_path(&dest, &path) {
                    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
                } else {
                    store::rename_new(&path, &dest)
                };
                match result {
                    Ok(()) => {
                        crate::undo::moved(&path, &dest);
                        with(|a| {
                            let v = a.view(h)?;
                            if let Some(it) = v.items.iter_mut().find(|i| i.path == path) {
                                it.path = dest.clone();
                                it.name = name.encode_utf16().collect();
                            }
                            if let Some(f) = v.filter.as_mut()
                                && let Some(it) = f.all.iter_mut().find(|i| i.path == path)
                            {
                                it.path = dest.clone();
                                it.name = name.encode_utf16().collect();
                            }
                            if v.selected.remove(&path) {
                                v.selected.insert(dest.clone());
                            }
                            Some(())
                        });
                        if let Some(tab) = super::read(h, |f| f.active().id) {
                            let dir = super::browse::current(h);
                            update_tab(h, tab, |t| {
                                if dir.is_none() {
                                    crate::domain::order::rename(&mut t.order, &file, &name);
                                }
                                t.rename_slot_at(dir.as_deref(), &file, &name);
                            });
                        }
                        reload(h)
                    }
                    Err(err) => report::alert(T::ErrRename, &format!("{file} → {name} ({err})")),
                }
            }
        }
        Rename::Title(_) => {}
    }
}
