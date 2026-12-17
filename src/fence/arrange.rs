use super::{read, reload, update, view};
use crate::{
    app::{App, change},
    domain::{Kind, Slot, Sort, Tab, columns::Mode, grid, order},
    i18n::{self, T},
    layered::glyph as g,
    store,
    win::*,
};
use std::path::PathBuf;
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::HMENU};

const SORT: usize = 70;
const RULE: usize = 80;
const MODE: usize = 250;
const FREE: usize = 290;

pub(super) fn submenus(a: &mut App, m: HMENU, h: HWND, (t, list): (&Tab, bool)) {
    let view = t.mode_at(super::browse::current(h).as_deref(), list);
    let modes = menu();
    for (k, md) in Mode::ALL.iter().enumerate() {
        item(modes, MODE + k, a.t(i18n::mode(*md)), view == *md);
    }
    a.sub(m, T::ViewMode, modes, g::VIEW);
    let sorts = menu();
    for (k, s) in Sort::ALL.iter().enumerate() {
        item(sorts, SORT + k, a.t(i18n::sort(*s)), t.sort == *s);
    }
    if view == Mode::Icons {
        separator(sorts);
        item(sorts, FREE, "Free placement (drag to any cell)", t.free);
    }
    a.sub(m, T::SortBy, sorts, g::SORT);
    if t.portal.is_none() {
        let rules = menu();
        for (k, kind) in Kind::ALL.iter().enumerate() {
            item(rules, RULE + k, a.t(i18n::kind(*kind)), t.kinds.contains(kind));
        }
        a.sub(m, T::Rules, rules, g::SYNC);
    }
}

fn names(h: HWND) -> Option<Vec<String>> {
    view(h, |v| v.browse.is_empty().then(|| v.all().iter().map(|i| store::name(&i.path)).collect())).flatten()
}

fn set_order(h: HWND, sort: Sort, order: Option<Vec<String>>) {
    update(h, |f| {
        let t = f.active_mut();
        (t.sort, t.desc) = (sort, false);
        if let Some(order) = order {
            t.order = order;
        }
    });
    reload(h);
}

pub(super) fn handle(h: HWND, id: usize) -> bool {
    match id {
        k if (MODE..MODE + Mode::ALL.len()).contains(&k) => {
            let dir = super::browse::current(h);
            update(h, |f| f.active_mut().set_view_at(dir.as_deref(), Mode::ALL[k - MODE]));
            reload(h);
        }
        k if (SORT..SORT + Sort::ALL.len()).contains(&k) => set_order(h, Sort::ALL[k - SORT], names(h)),
        FREE => toggle_free(h),
        k if (RULE..RULE + Kind::ALL.len()).contains(&k) => {
            let kind = Kind::ALL[k - RULE];
            if let Some((fence, tab)) = read(h, |f| (f.id, f.active().id)) {
                change(|c| c.toggle_rule(fence, tab, kind));
            }
        }
        _ => return false,
    }
    true
}

pub(super) fn move_within(h: HWND, moved: &[PathBuf], pt: (i32, i32)) {
    if let Some((target, pos, cols)) = super::items::free_cell_at(h, pt) {
        return place_free(h, moved, target, (pos, cols));
    }
    if super::browse::current(h).is_some() {
        return;
    }
    let before = super::items::item_at(h, pt);
    let Some(all) = names(h) else { return };
    let moved: Vec<String> = moved.iter().map(|p| store::name(p)).collect();
    let before = before.as_deref().map(store::name);
    set_order(h, Sort::Custom, Some(order::reorder(&all, &moved, before.as_deref())));
}

fn place_free(h: HWND, moved: &[PathBuf], target: (i32, i32), (pos, cols): (Vec<(i32, i32)>, i32)) {
    let Some(shown) = view(h, |v| v.items.iter().map(|i| i.path.clone()).collect::<Vec<_>>()) else { return };
    if shown.len() != pos.len() {
        return;
    }
    let dir = super::browse::current(h);
    let names: Vec<String> = shown.iter().map(|p| store::name(p)).collect();
    let picked: Vec<usize> =
        moved.iter().map(|m| store::name(m)).filter_map(|m| names.iter().position(|n| n.eq_ignore_ascii_case(&m))).collect();
    let cells = grid::drop_at(&pos, &picked, target, cols);
    update(h, |f| {
        let t = f.active_mut();
        let mut slots: Vec<Slot> = t
            .slots_at(dir.as_deref())
            .iter()
            .filter(|s| !names.iter().any(|n| n.eq_ignore_ascii_case(&s.name)))
            .cloned()
            .collect();
        slots.extend(names.iter().zip(&cells).map(|(n, &(c, r))| Slot {
            name: n.clone(),
            col: c.clamp(0, u16::MAX as i32) as u16,
            row: r.clamp(0, u16::MAX as i32) as u16,
        }));
        t.set_slots_at(dir.as_deref(), slots);
    });
    super::layout::apply(h);
    super::render(h);
}

pub(super) fn toggle_free(h: HWND) {
    update(h, |f| f.active_mut().free ^= true);
    super::layout::apply(h);
    super::render(h);
}
