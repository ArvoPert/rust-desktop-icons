use super::super::{cell, label_font, metrics, view};
use super::{EDGE, GAP, MARGIN, bar, borderless};
use crate::{
    app::{App, View, with},
    domain::{
        Fence,
        columns::Mode,
        grid,
        side::{Geo, Side},
    },
    win::*,
};
use windows::Win32::Foundation::*;

pub(in crate::fence) fn chrome(h: HWND, vertical: bool) -> i32 {
    let hidden = super::super::read(h, |f| f.hidden_title()) == Some(true);
    (if borderless(h) || hidden { 0 } else { bar(h) }) + scale(h, GAP + if vertical { 4 } else { EDGE })
}

pub(in crate::fence) fn tail(a: &mut App, h: HWND, w: i32, (cell, icon): (i32, i32)) -> i32 {
    let s = |v| scale(h, v);
    if a.fence_of(h).is_some_and(|f| f.compact_bar()) {
        return icon;
    }
    if a.fence_of(h).is_some_and(|f| f.mode() != Mode::Icons) {
        return cell + margin(a, h);
    }
    let font = a.fence_of(h).is_some_and(|f| f.look.labels).then(|| label_font(a, h));
    let square = cell::Cell::square(cell);
    let width = cell::label_width(square, s);
    let row = span_flow(a, h, w, cell).map_or(vec![], |f| f.last_row());
    let names: Vec<i32> = a.view(h).map_or(vec![], |v| {
        row.iter()
            .filter_map(|&i| v.items.get(i))
            .map(|it| font.map_or(0, |f| crate::layered::measure(f, &it.name, width, cell::LABEL)))
            .collect()
    });
    cell::content(square, icon, names.into_iter(), s) + margin(a, h)
}

/// Sequential or free grid over a `span` wide row of `cell` sized squares, as used by the extent helpers.
fn span_flow(a: &mut App, h: HWND, span: i32, cell: i32) -> Option<grid::Flow> {
    let slots = super::free_slots(a, h, grid::cols(span, cell));
    let n = a.view(h)?.items.len();
    Some(grid::Flow { w: span, cell, cw: cell, n, align: grid::Align::Left, slots })
}

pub(in crate::fence) fn margin(a: &mut App, h: HWND) -> i32 {
    if a.fence_of(h).is_some_and(|f| f.compact_bar()) {
        return 0;
    }
    scale(h, if a.fence_of(h).is_some_and(|f| f.mode() != Mode::Icons) { GAP } else { GAP + cell::TOP - EDGE })
}

pub(super) fn fit(h: HWND, f: &Fence, max: i32) -> i32 {
    match (f.vertical, f.auto_height()) {
        (true, true) if f.active().note.is_none() && !f.compact_bar() => {
            let g = Geo { side: Side::Left, ..super::geo(h, (f.w, f.h)) };
            let cell = metrics(h).0;
            let cols = grid::cols(g.grid_w(), cell);
            let used = with(|a| span_flow(a, h, cols * cell, cell).map(|f| f.used_cols())).flatten().unwrap_or(0);
            let count = used.max(1).min(cols as usize) as i32;
            (f.w - g.grid_w() + count * cell + scale(h, 4)).min(f.w)
        }
        (true, _) => f.w,
        (false, false) => f.h,
        (false, true) => {
            let chrome = chrome(h, false) + super::super::modes::head(h);
            rows_fit(h, f.w, chrome, (scale(h, Fence::MIN.1), max))
        }
    }
}

fn rows_fit(h: HWND, w: i32, chrome: i32, range: (i32, i32)) -> i32 {
    if let Some(n) = super::super::note::height(h, w) {
        return (n + chrome).min(range.1).max(range.0);
    }
    let m = metrics(h);
    let span = super::super::shape(h, w).span(w);
    let n = with(|a| span_flow(a, h, span, m.0).map(|f| f.span_n())).flatten().unwrap_or(0);
    let tail = with(|a| tail(a, h, w, m)).unwrap_or(m.0);
    grid::fit(n, span, (m.0, tail), chrome, range)
}

pub(super) fn length(h: HWND, f: &Fence) -> i32 {
    if !(f.vertical && f.auto_height()) {
        return f.h;
    }
    let open = Geo {
        side: Side::Left,
        size: (fit(h, f, i32::MAX), f.h),
        bar: if f.hidden_title() { 0 } else { bar(h) },
        gap: scale(h, GAP),
        head: 0,
        over: borderless(h),
        inset: (0, 0),
    };
    let r = RECT { left: f.x, top: f.y, right: f.x + bar(h), bottom: f.y + f.h };
    let work = if f.appbar.is_some() { super::super::appbar::monitor(&r).unwrap_or_else(|| work_area(&r)) } else { work_area(&r) };
    let min = if f.active().note.is_none() { 1 } else { scale(h, Fence::MIN.0) };
    let fit = rows_fit(h, open.grid_w(), 0, (min, work.bottom - f.y - scale(h, MARGIN)));
    floored(h, f, fit, |v| v.inside, |v| &mut v.reach)
}

#[cfg(test)]
#[path = "extent_tests.rs"]
mod tests;

pub(super) fn floored(h: HWND, f: &Fence, fit: i32, hold: fn(&View) -> bool, floor: fn(&mut View) -> &mut i32) -> i32 {
    view(h, |v| {
        let keep = hold(v) || (f.rolled && v.unroll > 0.);
        grid::floored(keep, floor(v), fit)
    })
    .unwrap_or(fit)
}
