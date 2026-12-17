use super::{mid, refresh, rows};
use crate::{
    app::{change, with},
    domain::Look,
    fence,
    win::*,
};
use windows::Win32::{
    Foundation::HWND,
    UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
};

fn track(h: HWND) -> (i32, i32) {
    let s = |v| scale(h, v);
    let w = client_rect(h).right;
    let pad = s(16);
    (mid(h) + s(32), w - pad - s(14))
}

fn percent(h: HWND, x: i32) -> u32 {
    let (x0, x1) = track(h);
    let t = ((x - x0) as f32 / (x1 - x0).max(1) as f32).clamp(0., 1.);
    let raw = 10. + t * 90.;
    Look::PERCENTS.into_iter().min_by_key(|p| (*p as i32 - raw as i32).unsigned_abs()).unwrap_or(50)
}

pub(super) fn begin(h: HWND, i: usize, x: i32) -> bool {
    let is_slider = with(|a| {
        let page = a.panel.as_ref().map(|p| p.page).unwrap_or(0);
        matches!(rows::build(a, page).get(i).map(|r| &r.ctl), Some(rows::Ctl::Slider(_)))
    }) == Some(true);
    if !is_slider {
        return false;
    }
    with(|a| a.panel.as_mut().map(|p| p.slide = Some(i)));
    unsafe { SetCapture(h) };
    apply(h, x);
    true
}

pub(super) fn drag(h: HWND, x: i32) -> bool {
    if with(|a| a.panel.as_ref().map(|p| p.slide.is_some())).flatten() != Some(true) {
        return false;
    }
    apply(h, x);
    true
}

pub(super) fn end(_h: HWND) -> bool {
    let was = with(|a| a.panel.as_mut().and_then(|p| p.slide.take())).flatten().is_some();
    if was {
        unsafe { ReleaseCapture().ok() };
    }
    was
}

fn apply(h: HWND, x: i32) {
    let pct = percent(h, x);
    let cur = with(|a| a.cfg.look.percent()).unwrap_or(50);
    if pct == cur {
        return;
    }
    change(|c| {
        c.look.alpha = Look::alpha_for(pct);
        c.inherit();
    });
    fence::restyle_all();
    refresh();
}
