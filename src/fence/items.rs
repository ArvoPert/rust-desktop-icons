use super::{fence_of, layout, loader, render, update, view};
use crate::app::with;
use crate::domain::inherit::Field;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;

pub fn reload(h: HWND) {
    if let Some(f) = fence_of(h) {
        loader::request(h, f.tabs);
    }
}

pub(super) fn refresh(h: HWND) {
    let dirty = view(h, |v| std::mem::take(&mut v.dirty)).unwrap_or_default();
    if let Some(f) = fence_of(h) {
        loader::request(h, f.tabs.into_iter().enumerate().filter(|(i, _)| dirty.contains(i)).map(|(_, t)| t).collect());
    }
}

pub fn windows() -> Vec<HWND> {
    with(|a| a.views.iter().map(|v| v.hwnd).collect()).unwrap_or_default()
}

pub fn reload_all() {
    windows().into_iter().for_each(reload);
}

pub(super) fn set_icon(h: HWND, px: i32) {
    update(h, |f| f.set(Field::Icon, |l| l.icon = px));
    reload(h);
}

pub(super) fn index_at(h: HWND, (x, y): (i32, i32)) -> Option<usize> {
    let g = layout::geo_now(h);
    let shape = super::shape(h, g.grid_w());
    let icon = super::metrics(h).1;
    let (x0, y0, x1, y1) = g.rows();
    let (cx, cy) = g.to_content((x, y));
    with(|a| {
        let flow = layout::flow(a, h, g.grid_w(), shape)?;
        let v = a.view(h)?;
        if !(x0..x1).contains(&x) || !(y0..y1).contains(&y) || cy < 0 {
            return None;
        }
        let pos = (cx, cy + v.scroll);
        let i = flow.index_at(pos)?;
        if shape.compact {
            let (ix, iy) = flow.origin(i);
            if !(ix..ix + icon).contains(&pos.0) || !(iy..iy + icon).contains(&pos.1) {
                return None;
            }
        }
        Some(i)
    })
    .flatten()
}

pub(super) fn item_at(h: HWND, p: (i32, i32)) -> Option<PathBuf> {
    let i = index_at(h, p)?;
    with(|a| a.view(h)?.items.get(i).map(|it| it.path.clone())).flatten()
}

type FreeCell = ((i32, i32), Vec<(i32, i32)>, i32);

/// Free-grid cell under a window point, with the current cell of every shown item.
pub(super) fn free_cell_at(h: HWND, (x, y): (i32, i32)) -> Option<FreeCell> {
    let g = layout::geo_now(h);
    let shape = super::shape(h, g.grid_w());
    let (cx, cy) = g.to_content((x, y));
    with(|a| {
        let flow = layout::flow(a, h, g.grid_w(), shape)?;
        let slots = flow.slots.clone()?;
        let scroll = a.view(h)?.scroll;
        let at = flow.slot_at((cx.max(0), cy.max(0) + scroll))?;
        Some((at, slots.to_vec(), flow.cols()))
    })
    .flatten()
}

pub(super) fn hover(h: HWND, i: Option<usize>) {
    if view(h, |v| std::mem::replace(&mut v.hover, i) != i) == Some(true) {
        render(h);
    }
}
