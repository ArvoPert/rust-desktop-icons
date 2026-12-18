use super::{BORDER, cell, fence_of, flagged, read, render, update, view, xy};
use crate::{
    app::App,
    domain::{
        AppBarEdge, Fence, Zone, anim,
        grid::Flow,
        side::{self, Geo, Side},
        zone,
    },
    win::*,
};
use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};

mod extent;

pub(super) use extent::{chrome, margin, tail};
use extent::{fit, floored, length};

const MARGIN: i32 = 16;
const GAP: i32 = 4;
const EDGE: i32 = 8;

fn progress(h: HWND, f: &Fence) -> (f32, bool) {
    view(h, |v| (v.unroll, v.opening)).unwrap_or((if f.rolled { 0. } else { 1. }, false))
}

pub(super) fn bar(h: HWND) -> i32 {
    let (glass, thickness) = super::read(h, |f| (f.look.glass, f.look.bar_thickness)).unwrap_or_default();
    thickness.scale(scale(h, if glass { super::GLASS_TITLE } else { super::TITLE })).max(1)
}

pub(super) fn side(h: HWND) -> Side {
    if read(h, |f| f.compact_bar()) == Some(true) {
        return Side::Top;
    }
    view(h, |v| v.side).unwrap_or_default()
}

pub(super) fn borderless(h: HWND) -> bool {
    read(h, |f| !f.hidden_title() && f.look.borderless && !f.rolled) == Some(true)
}

pub(super) fn geo(h: HWND, size: (i32, i32)) -> Geo {
    let (hidden, compact, edge, icon) = read(h, |f| (f.hidden_title(), f.compact_bar(), f.appbar, f.look.icon)).unwrap_or_default();
    let over = borderless(h);
    let shown = !over || view(h, |v| v.reveal || v.edit.is_some()) == Some(true);
    let vertical = matches!(edge, Some(AppBarEdge::Left | AppBarEdge::Right));
    let bar = if shown && !hidden { bar(h) } else { 0 };
    let icon = scale(h, icon);
    let room = if vertical { size.1 - bar } else { size.0 };
    let top = if compact { scale(h, 2) } else { 0 };
    let lead = if compact { (scale(h, 26) - icon / 2).max(if vertical { top } else { 0 }).min((room - icon).max(0)) } else { 0 };
    Geo {
        side: side(h),
        size,
        bar,
        gap: if compact { 0 } else { scale(h, GAP) },
        head: if compact { 0 } else { super::modes::head(h) },
        over,
        inset: if vertical { (0, lead) } else { (lead, top) },
    }
}

pub(super) fn geo_now(h: HWND) -> Geo {
    let r = client_rect(h);
    geo(h, (r.right, r.bottom))
}

pub(super) fn flow(a: &mut App, h: HWND, w: i32, c: cell::Cell) -> Option<Flow> {
    let (align, compact) = a.fence_of(h).map(|f| (f.look.align, f.compact_bar()))?;
    let width = c.flow_width(w);
    let slots = free_slots(a, h, crate::domain::grid::cols(width, c.w));
    let v = a.view(h)?;
    let align = if compact {
        crate::domain::grid::Align::Left
    } else if v.side == Side::Right {
        align.mirrored()
    } else {
        align
    };
    Some(Flow { w: width, cell: c.h, cw: c.w, n: v.items.len(), align, slots })
}

pub(super) fn free_slots(a: &mut App, h: HWND, cols: i32) -> Option<std::sync::Arc<[(i32, i32)]>> {
    let dir = a.view(h).and_then(|v| v.browse.last().cloned());
    let (free, compact, mode, saved) = {
        let f = a.fence_of(h)?;
        let mode = if f.compact_bar() {
            crate::domain::columns::Mode::Icons
        } else {
            f.mode_at(dir.as_deref())
        };
        let saved: std::collections::HashMap<String, (i32, i32)> =
            f.active().slots_at(dir.as_deref()).iter().map(|s| (s.name.to_lowercase(), (s.col as i32, s.row as i32))).collect();
        (f.active().free, f.compact_bar(), mode, saved)
    };
    if !free || compact || mode != crate::domain::columns::Mode::Icons {
        return None;
    }
    let editing = a.view(h).is_some_and(|v| v.edit.is_some());
    let names: Vec<String> = a.view(h)?.items.iter().map(|it| crate::store::name(&it.path)).collect();
    let wanted: Vec<_> = names.iter().map(|n| saved.get(&n.to_lowercase()).copied()).collect();
    let cells = crate::domain::grid::place(cols, &wanted);
    if !editing
        && wanted.iter().any(|w| w.is_none())
        && let Some(t) = a.fence_of(h).map(|f| f.active_mut())
    {
        let mut slots = t.slots_at(dir.as_deref()).to_vec();
        for (name, &(c, r)) in names.iter().zip(&cells) {
            let (col, row) = (c.clamp(0, u16::MAX as i32) as u16, r.clamp(0, u16::MAX as i32) as u16);
            if let Some(s) = slots.iter_mut().find(|s| s.name.eq_ignore_ascii_case(name)) {
                (s.col, s.row) = (col, row);
            } else {
                slots.push(crate::domain::Slot { name: name.clone(), col, row });
            }
        }
        t.set_slots_at(dir.as_deref(), slots);
        a.save();
    }
    Some(cells.into())
}

fn spot(h: HWND, f: &Fence) -> (i32, (i32, i32)) {
    let t = bar(h);
    let (w, ht) = if f.vertical { (t, length(h, f)) } else { (f.w, t) };
    let r = RECT { left: f.x, top: f.y, right: f.x + w, bottom: f.y + ht };
    let work = if f.appbar.is_some() { super::appbar::monitor(&r).unwrap_or_else(|| work_area(&r)) } else { work_area(&r) };
    if f.vertical { (f.x, (work.left, work.right)) } else { (f.y, (work.top, work.bottom)) }
}

pub(super) fn orient(h: HWND) {
    let Some(f) = fence_of(h) else { return };
    if view(h, |v| if f.rolled { v.unroll > 0. } else { v.unroll < 1. }) == Some(false) {
        reorient(h, &f);
    }
}

pub(super) fn reorient(h: HWND, f: &Fence) {
    let (pos, span) = spot(h, f);
    let far = (f.rolled || f.vertical) && side::far(pos, bar(h), fit(h, f, i32::MAX), span, scale(h, MARGIN));
    view(h, |v| v.side = Side::pick(f.vertical, far));
}

pub(super) fn full(h: HWND, f: &Fence) -> i32 {
    let (pos, (lo, hi)) = spot(h, f);
    let room = if side(h).far() { pos + bar(h) - lo } else { hi - pos };
    floored(h, f, fit(h, f, room - scale(h, MARGIN)), |_| false, |v| &mut v.floor)
}

fn shape(h: HWND, f: &Fence, extent: i32) -> (i32, i32) {
    if f.vertical { (extent, length(h, f)) } else { (f.w, extent) }
}

pub(super) fn open_size(h: HWND, f: &Fence) -> (i32, i32) {
    if let Some(edge) = f.appbar.filter(|_| f.compact_bar()) {
        let r = RECT { left: f.x, top: f.y, right: f.x + 1, bottom: f.y + 1 };
        let available = super::appbar::bounds(h, edge).unwrap_or_else(|| work_area(&r));
        let limit = match edge {
            AppBarEdge::Left | AppBarEdge::Right => available.bottom - available.top,
            AppBarEdge::Top | AppBarEdge::Bottom => available.right - available.left,
        };
        let icon = scale(h, f.look.icon);
        let count = view(h, |v| v.items.len()).unwrap_or(0);
        return compact_size(
            edge,
            count,
            (icon, super::modes::compact_gap(icon), scale(h, 2), scale(h, 26)),
            if f.hidden_title() { 0 } else { bar(h) },
            limit,
        );
    }
    shape(h, f, full(h, f))
}

fn compact_size(edge: AppBarEdge, count: usize, (icon, gap, top, center): (i32, i32, i32, i32), title: i32, limit: i32) -> (i32, i32) {
    let count = count.max(1).min(i32::MAX as usize) as i32;
    let content = count.saturating_mul(icon + gap).saturating_sub(gap);
    let lead = (center - icon / 2).max(0);
    match edge {
        AppBarEdge::Left | AppBarEdge::Right => (icon, content.saturating_add(lead.max(top) + title).min(limit.max(icon + title))),
        AppBarEdge::Top | AppBarEdge::Bottom => (content.saturating_add(lead).min(limit.max(icon)), icon + top + title),
    }
}

pub(super) fn size(h: HWND, f: &Fence) -> (i32, i32) {
    sizes(h, f).1
}

pub(super) fn sizes(h: HWND, f: &Fence) -> ((i32, i32), (i32, i32)) {
    if f.compact_bar() {
        let size = open_size(h, f);
        return (size, size);
    }
    let ((p, opening), full) = (progress(h, f), full(h, f));
    if let Some((from, q)) = view(h, |v| v.grow).flatten() {
        return (shape(h, f, full.max(from)), shape(h, f, anim::between(from, full, q)));
    }
    (shape(h, f, full), shape(h, f, anim::height(bar(h), full, p, opening)))
}

pub(super) fn origin(h: HWND, f: &Fence, (w, ht): (i32, i32)) -> (i32, i32) {
    if let Some(pos) = super::appbar::origin(h, f, (w, ht)) {
        return pos;
    }
    let t = bar(h);
    match side(h) {
        Side::Bottom => (f.x, f.y + t - ht),
        Side::Right => (f.x + t - w, f.y),
        _ => (f.x, f.y),
    }
}

pub(super) fn area(h: HWND, f: &Fence, (w, ht): (i32, i32)) -> (i32, i32, i32, i32) {
    let (x, y) = origin(h, f, (w, ht));
    (x, y, w, ht)
}

pub(super) fn footprint(h: HWND) -> Option<RECT> {
    let f = fence_of(h)?;
    let (x, y, w, ht) = area(h, &f, open_size(h, &f));
    Some(RECT { left: x, top: y, right: x + w, bottom: y + ht })
}

pub(super) fn cover(h: HWND) -> Option<RECT> {
    let f = fence_of(h)?;
    let (x, y, w, ht) = area(h, &f, size(h, &f));
    Some(RECT { left: x, top: y, right: x + w, bottom: y + ht })
}

pub(super) fn crop(h: HWND, open: (i32, i32), size: (i32, i32)) -> (i32, i32) {
    if side(h).far() { (open.0 - size.0, open.1 - size.1) } else { (0, 0) }
}

pub(super) fn self_sized(h: HWND, f: impl FnOnce()) {
    flagged(h, |v| &mut v.sizing, f);
}

pub(super) fn sizing(h: HWND) -> bool {
    view(h, |v| v.sizing) == Some(true)
}

pub(super) fn resize(h: HWND, f: &Fence) {
    let (w, ht) = size(h, f);
    let (x, y) = origin(h, f, (w, ht));
    self_sized(h, || {
        let _ = unsafe { SetWindowPos(h, None, x, y, w, ht, SWP_NOZORDER | SWP_NOACTIVATE) };
    });
}

pub(super) fn apply(h: HWND) {
    let Some(f) = fence_of(h) else { return };
    if side(h).far() && !super::anim::animating(h) {
        let size = size(h, &f);
        let pos = origin(h, &f, size);
        let mut shown = false;
        self_sized(h, || shown = super::paint::render_at(h, pos, size));
        if shown {
            return;
        }
    }
    resize(h, &f);
    render(h);
}

pub(super) fn persist(h: HWND) {
    let (r, t) = (window_rect(h), bar(h));
    if read(h, |f| f.compact_bar()) == Some(true) {
        update(h, |f| {
            (f.x, f.y) = (r.left, r.top);
        });
        return;
    }
    let (x, y) = match side(h) {
        Side::Bottom => (r.left, r.bottom - t),
        Side::Right => (r.right - t, r.top),
        _ => (r.left, r.top),
    };
    let (w, ht) = (r.right - r.left, r.bottom - r.top);
    let folded = view(h, |v| v.unroll < 1.).unwrap_or(true);
    let fitted_width = fence_of(h).filter(|f| f.vertical && f.auto_height()).map(|f| fit(h, &f, i32::MAX));
    update(h, |f| {
        (f.x, f.y) = (x, y);
        let keep = (f.rolled && folded) || (f.auto_height() && !f.vertical);
        let (along, across) = if f.vertical { (&mut f.h, &mut f.w) } else { (&mut f.w, &mut f.h) };
        let (len, ext) = if f.vertical { (ht, w) } else { (w, ht) };
        *along = len;
        if !keep && fitted_width != Some(ext) {
            *across = ext;
        }
    });
    orient(h);
    apply(h);
}

pub(super) fn hit(h: HWND, lp: LPARAM) -> u32 {
    let (r, (x, y)) = (window_rect(h), xy(lp));
    if read(h, |f| f.hidden_title() && !f.locked) == Some(true) && held(windows::Win32::UI::Input::KeyboardAndMouse::VK_MENU) {
        return HTCAPTION;
    }
    if read(h, |f| f.compact_bar()) == Some(true) {
        return HTCLIENT;
    }
    let g = geo(h, (r.right - r.left, r.bottom - r.top));
    let (size, p) = g.canonical((x - r.left, y - r.top));
    let f = read(h, |f| (f.locked, f.auto_height().then_some(f.vertical), f.rolled));
    let folded = f.is_some_and(|(_, _, rolled)| view(h, |v| v.unroll).unwrap_or(if rolled { 0. } else { 1. }) < 1.);
    let z = zone(size, p, scale(h, BORDER), g.bar, folded);
    let z = match f {
        Some((true, _, _)) => z.fixed(),
        Some((_, Some(true), _)) => match z.across_only() {
            Zone::Client if z != Zone::Client && (folded || p.1 < g.bar) => Zone::Caption,
            a => a,
        },
        Some((_, Some(false), _)) => z.width_only(),
        _ => z,
    };
    match g.side.zone(z) {
        Zone::Client => HTCLIENT,
        Zone::Caption => HTCAPTION,
        Zone::Left => HTLEFT,
        Zone::Right => HTRIGHT,
        Zone::Top => HTTOP,
        Zone::Bottom => HTBOTTOM,
        Zone::TopLeft => HTTOPLEFT,
        Zone::TopRight => HTTOPRIGHT,
        Zone::BottomLeft => HTBOTTOMLEFT,
        Zone::BottomRight => HTBOTTOMRIGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_bar_fits_its_icons_and_caps_overflow_at_the_screen_edge() {
        assert_eq!(compact_size(AppBarEdge::Top, 3, (12, 4, 2, 26), 0, 1000), (64, 14));
        assert_eq!(compact_size(AppBarEdge::Bottom, 3, (14, 5, 2, 26), 34, 1000), (71, 50));
        assert_eq!(compact_size(AppBarEdge::Left, 3, (16, 5, 2, 26), 0, 1000), (16, 76));
        assert_eq!(compact_size(AppBarEdge::Right, 3, (24, 8, 2, 26), 34, 1000), (24, 136));
        assert_eq!(compact_size(AppBarEdge::Top, 0, (12, 4, 2, 26), 0, 1000), (32, 14));
        assert_eq!(compact_size(AppBarEdge::Top, 100, (12, 4, 2, 26), 0, 100), (100, 14));
        assert_eq!(compact_size(AppBarEdge::Left, 100, (12, 4, 2, 26), 0, 100), (12, 100));
    }

    #[test]
    fn compact_bar_geometry_and_icon_hits_match_on_horizontal_and_vertical_edges() {
        use crate::app::Item;
        use windows::core::w;

        struct Window(HWND);
        impl Drop for Window {
            fn drop(&mut self) {
                let _ = unsafe { DestroyWindow(self.0) };
            }
        }
        let h = unsafe {
            CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), WS_POPUP, 100, 100, 100, 100, None, None, Some(inst()), None)
        }
        .unwrap();
        let _window = Window(h);
        let icon = scale(h, 24);
        let gap = super::super::modes::compact_gap(icon);
        let top = scale(h, 2);
        let lead = scale(h, 26) - icon / 2;
        let length = lead + 3 * icon + 2 * gap;
        let mut f = Fence::new(1, "Quick", (100, 100, icon * 5, icon * 5), crate::domain::Look::default());
        f.look.icon = 24;
        f.look.borderless = true;
        f.look.thumbs = true;
        f.look.tint = None;
        f.appbar = Some(AppBarEdge::Top);
        f.appbar_hide_title = true;
        f.appbar_compact = true;
        let items = (0..3)
            .map(|n| Item {
                path: format!("item-{n}").into(),
                name: vec![],
                icon: 0,
                thumb: Some(crate::shell::thumb::Thumb { w: 1, h: 1, px: vec![0xFFFF00FF] }),
                info: None,
            })
            .collect();
        crate::app::with_test_fence(h, f, items, || {
            assert!(unsafe { SetWindowPos(h, None, 100, 100, length, icon + top, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok());
            let f = fence_of(h).unwrap();
            let g = geo_now(h);
            assert_eq!(open_size(h, &f), (length, icon + top));
            assert_eq!((g.bar, g.gap, g.grid_w(), g.view_h(), g.inset), (0, 0, length - lead, icon, (lead, top)));
            assert_eq!(lead + icon / 2, scale(h, 26));
            assert_eq!(super::super::items::index_at(h, (lead - 1, top + icon / 2)), None);
            assert_eq!(super::super::items::index_at(h, (lead + icon / 2, top - 1)), None);
            assert_eq!(super::super::items::index_at(h, (lead + icon / 2, top + icon / 2)), Some(0));
            assert_eq!(super::super::items::index_at(h, (lead + icon, top + icon / 2)), None);
            assert_eq!(super::super::items::index_at(h, (lead + icon + gap + icon / 2, top + icon / 2)), Some(1));
            let (mut frame, _) = super::super::paint::draw(h, (length, icon + top)).unwrap();
            let pixels = frame.canvas.px();
            let pixel = |x: i32, y: i32| pixels[(y * length + x) as usize];
            assert_eq!(pixel(lead + icon / 2, top + icon / 2), 0xFFFF00FF);
            assert_ne!(pixel(lead + icon / 2, top - 1), 0xFFFF00FF);
            assert_ne!(pixel(lead - 1, top + icon / 2), 0xFFFF00FF);
            assert_ne!(pixel(lead + icon, top + icon / 2), 0xFFFF00FF);
            assert_eq!(pixel(length - 1, top + icon / 2), 0xFFFF00FF);
            let shape = super::super::shape(h, g.grid_w());
            assert_eq!((shape.w, shape.h), (icon + gap, icon));
            let flow = crate::app::with(|a| flow(a, h, g.grid_w(), shape)).flatten().unwrap();
            assert_eq!(flow.origin(1), (icon + gap, 0));
            assert!(flow.in_rect_sized((icon, 0, icon + gap, icon), (icon, icon)).is_empty());
            for size in [12, 14, 16, 20, 24, 32, 48, 64] {
                crate::app::with(|a| a.fence_of(h).unwrap().look.icon = size);
                let center = geo_now(h).inset.0 + scale(h, size) / 2;
                assert_eq!(center, scale(h, 26).max(scale(h, size) / 2));
                let f = fence_of(h).unwrap();
                let px = scale(h, size);
                let gap = super::super::modes::compact_gap(px);
                assert_eq!(open_size(h, &f), (3 * px + 2 * gap + (scale(h, 26) - px / 2).max(0), px + top));
                resize(h, &f);
                let client = client_rect(h);
                assert_eq!((client.right, client.bottom), open_size(h, &f));
                let shape = super::super::shape(h, geo_now(h).grid_w());
                assert_eq!((shape.w, shape.h), (px + gap, px));
            }
            crate::app::with(|a| a.fence_of(h).unwrap().look.icon = 24);
            let last = crate::app::with(|a| a.view(h).unwrap().items.pop()).flatten().unwrap();
            let f = fence_of(h).unwrap();
            resize(h, &f);
            assert_eq!(client_rect(h).right, length - icon - gap);
            crate::app::with(|a| a.view(h).unwrap().items.push(last));
            resize(h, &f);
            assert_eq!(client_rect(h).right, length);
            assert!(unsafe { SetWindowPos(h, None, 100, 100, lead + 2 * icon + gap, icon + top, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok());
            use windows::Win32::UI::Input::KeyboardAndMouse::VK_RIGHT;
            for _ in 0..3 {
                assert!(super::super::nav::key(h, VK_RIGHT, false));
            }
            assert_eq!(crate::app::with(|a| (a.view(h).unwrap().cursor, a.view(h).unwrap().scroll)), Some((Some(2), icon)));
            assert_eq!(super::super::items::index_at(h, (lead + icon / 2, top + icon / 2)), Some(2));
            crate::app::with(|a| a.view(h).unwrap().scroll = 0);
            crate::app::with(|a| a.fence_of(h).unwrap().appbar = Some(AppBarEdge::Bottom));
            assert_eq!(geo_now(h).inset, (lead, top));
            crate::app::with(|a| a.fence_of(h).unwrap().appbar = Some(AppBarEdge::Left));
            assert!(unsafe { SetWindowPos(h, None, 100, 100, icon, length, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok());
            let f = fence_of(h).unwrap();
            let g = geo_now(h);
            assert_eq!(open_size(h, &f), (icon, length));
            assert_eq!((g.bar, g.gap, g.grid_w(), g.view_h(), g.inset), (0, 0, icon, length - lead, (0, lead)));
            assert_eq!(super::super::items::index_at(h, (icon / 2, lead - 1)), None);
            assert_eq!(super::super::items::index_at(h, (icon / 2, lead + icon)), None);
            assert_eq!(super::super::items::index_at(h, (icon / 2, lead + icon + gap + icon / 2)), Some(1));
            let short = lead + 2 * icon + gap;
            assert!(unsafe { SetWindowPos(h, None, 100, 100, icon, short, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok());
            crate::app::with(|a| a.view(h).unwrap().scroll = icon / 2);
            let (mut frame, _) = super::super::paint::draw(h, (icon, short)).unwrap();
            let pixels = frame.canvas.px();
            let pixel = |x: i32, y: i32| pixels[(y * icon + x) as usize];
            assert_ne!(pixel(icon / 2, lead - 1), 0xFFFF00FF);
            assert_eq!(pixel(icon / 2, lead), 0xFFFF00FF);
            crate::app::with(|a| a.view(h).unwrap().scroll = icon + gap);
            assert_eq!(super::super::items::index_at(h, (icon / 2, lead + icon / 2)), Some(1));
            crate::app::with(|a| a.fence_of(h).unwrap().appbar = Some(AppBarEdge::Right));
            assert_eq!(geo_now(h).inset, (0, lead));
            for edge in [AppBarEdge::Top, AppBarEdge::Bottom, AppBarEdge::Left, AppBarEdge::Right] {
                for size in [12, 14, 16] {
                    crate::app::with(|a| {
                        let f = a.fence_of(h).unwrap();
                        f.look.icon = size;
                        f.appbar = Some(edge);
                        a.view(h).unwrap().scroll = 0;
                    });
                    let f = fence_of(h).unwrap();
                    resize(h, &f);
                    let px = scale(h, size);
                    let gap = super::super::modes::compact_gap(px);
                    let lead = scale(h, 26) - px / 2;
                    let len = lead + 3 * px + 2 * gap;
                    let vertical = matches!(edge, AppBarEdge::Left | AppBarEdge::Right);
                    let expected = if vertical { (px, len) } else { (len, px + top) };
                    assert_eq!(open_size(h, &f), expected);
                    assert_eq!((client_rect(h).right, client_rect(h).bottom), expected);
                    let last = lead + 2 * (px + gap) + px / 2;
                    let point = if vertical { (px / 2, last) } else { (last, top + px / 2) };
                    assert_eq!(super::super::items::index_at(h, point), Some(2));
                    crate::app::with(|a| a.fence_of(h).unwrap().appbar_hide_title = false);
                    let titled = fence_of(h).unwrap();
                    let titled_size = open_size(h, &titled);
                    assert_eq!(titled_size, (expected.0, expected.1 + bar(h)));
                    crate::app::with(|a| a.fence_of(h).unwrap().appbar_hide_title = true);
                }
            }
            crate::app::with(|a| a.fence_of(h).unwrap().look.icon = 24);
            assert!(unsafe { SetWindowPos(h, None, 100, 100, icon, icon, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok());
            assert_eq!(geo_now(h).inset, (0, 0));
        });
    }
}
