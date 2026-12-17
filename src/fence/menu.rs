use super::{
    TABS, actions, arrange, columns, cursor, desks, edit, fence_of, filter, group, host, items, layout, native, peek, select, system, tabs,
    titlebar, update,
};
use crate::domain::inherit::Field;
use crate::{
    app::with,
    domain::{
        AppBarEdge, Corner, Look,
        grid::Align,
        icons::{self, LabelSize, Spacing},
        system::Sys,
    },
    i18n::{self, T},
    keep,
    layered::glyph as g,
    settings, shell, store,
    win::*,
};
use windows::Win32::Foundation::HWND;

const SYS: usize = 90;
const ALIGN: usize = 67;
const ALIGN_END: usize = ALIGN + Align::ALL.len() - 1;
const SYS_END: usize = SYS + Sys::ALL.len() - 1;
const NAMES: usize = 100;
const NAMES_END: usize = NAMES + LabelSize::ALL.len() - 1;
const SPACING: usize = 105;
const SPACING_END: usize = SPACING + Spacing::ALL.len() - 1;
const CORNER: usize = 240;
const EDIT_NOTE: usize = 218;
const NEW_NOTE: usize = 219;
const CORNER_END: usize = CORNER + Corner::ALL.len() - 1;
const ICON_SIZE: usize = 260;
const ICON_SIZE_END: usize = ICON_SIZE + icons::SIZES.len() - 1;

pub(super) fn context(h: HWND) {
    if super::read(h, |f| f.hidden_title()) == Some(true) && key_down(windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT) {
        return fence_menu(h);
    }
    let p = cursor(h);
    if columns::context(h, p) {
        return;
    }
    if let Some(i) = tabs::at(h, p) {
        tabs::select(h, i);
    }
    if let Some(t) = items::item_at(h, p) {
        return native::show(h, &select::focus(h, &t), cursor_pos());
    }
    fence_menu(h);
}

pub(super) fn fence_menu(h: HWND) {
    let Some(f) = fence_of(h) else { return };
    let Some((m, rtl)) = with(|a| {
        let m = menu();
        let (o, sizes, tint, look, behave, tabs, sys) = (menu(), menu(), menu(), menu(), menu(), menu(), menu());
        for (k, &pct) in Look::PERCENTS.iter().enumerate() {
            item(o, 20 + k, &Look::label(pct), f.look.alpha == Look::alpha_for(pct));
        }
        for (k, &px) in icons::SIZES.iter().enumerate() {
            item(sizes, ICON_SIZE + k, &icons::label(px), f.look.icon == px);
        }
        item(tint, 50, a.t(T::None), f.look.tint.is_none());
        item(tint, 51, a.t(T::Color), f.look.tint.is_some());
        for (k, s) in Sys::ALL.iter().enumerate() {
            item(sys, SYS + k, &shell::system::name(*s), f.active().system.contains(s));
        }
        if crate::undo::available() {
            a.entry(m, 57, T::Undo, false, g::UNDO);
            separator(m);
        }
        let note = f.active().note.is_some();
        if note {
            a.entry(m, EDIT_NOTE, T::EditNote, false, g::NOTE);
        }
        a.entry(m, 10, T::Rename, false, g::RENAME);
        if !note {
            a.entry(m, 212, T::FilterFence, false, g::SEARCH);
            arrange::submenus(a, m, h, (f.active(), f.look.list));
            a.sub(m, T::SystemIcons, sys, g::PC);
            let folders = menu();
            item(folders, 63, a.t(T::InFence), f.look.browse);
            item(folders, 56, a.t(T::InExplorer), !f.look.browse);
            separator(folders);
            item(folders, 213, a.t(T::Home), f.look.home);
            a.sub(m, T::OpenFolders, folders, g::FOLDER);
            a.entry(m, 13, T::OpenFolder, false, g::FOLDER);
        }
        separator(m);
        let styles = menu();
        item(styles, 214, a.t(T::StyleDefault), !f.look.glass);
        item(styles, 215, a.t(T::StyleGlass), f.look.glass);
        a.sub(look, T::Style, styles, g::TINT);
        a.entry(look, 11, T::Color, false, g::COLOR);
        a.sub(look, T::Opacity, o, g::OPACITY);
        a.entry(look, 209, T::Wallpaper, f.look.wallpaper, g::PICTURE);
        let corners = menu();
        for (k, c) in Corner::ALL.iter().enumerate() {
            item(corners, CORNER + k, &c.label(a.t(T::CornerSquare)), f.look.corner == *c);
        }
        a.sub(look, T::Corners, corners, g::CORNER);
        a.sub(look, T::IconSize, sizes, g::SIZE);
        a.sub(look, T::Tint, tint, g::TINT);
        a.entry(look, 65, T::Labels, f.look.labels, g::LABEL);
        a.entry(look, 210, T::Thumbs, f.look.thumbs, g::IMAGE);
        let (names, spacing, label_color) = (menu(), menu(), menu());
        for (k, s) in LabelSize::ALL.iter().enumerate() {
            item(names, NAMES + k, a.t(i18n::label_size(*s)), f.look.label_size == *s);
        }
        a.sub(look, T::LabelSize, names, g::RENAME);
        item(label_color, 103, a.t(T::Auto), f.look.label_color.is_none());
        item(label_color, 104, a.t(T::Color), f.look.label_color.is_some());
        a.sub(look, T::LabelColor, label_color, g::COLOR);
        for (k, s) in Spacing::ALL.iter().enumerate() {
            item(spacing, SPACING + k, a.t(i18n::spacing(*s)), f.look.spacing == *s);
        }
        a.sub(look, T::Spacing, spacing, g::HEIGHT);
        let align = menu();
        for (k, al) in Align::ALL.iter().enumerate() {
            item(align, ALIGN + k, a.t(i18n::align(*al)), f.look.align == *al);
        }
        a.sub(look, T::Align, align, g::ALIGN);
        a.entry(look, 16, T::Chameleon, f.look.chameleon, g::EYE);
        titlebar::submenu(a, look, &f);
        if f.customized() {
            separator(look);
            a.entry(look, 66, T::ResetDefault, false, g::REFRESH);
        }
        a.sub(m, T::LookMenu, look, g::COLOR);
        if !f.hidden_title() && !f.compact_bar() {
            a.entry(m, 12, T::Roll, f.rolled, g::ROLL);
            a.entry(behave, 12, T::Roll, f.rolled, g::ROLL);
        }
        a.entry(behave, 18, T::AutoHeight, f.look.auto_height, g::HEIGHT);
        a.entry(behave, 64, T::Vertical, f.vertical, g::TAB);
        a.entry(behave, 19, T::Lock, f.locked, g::LOCK);
        item(behave, 220, "Stay on top", f.stay_on_top);
        let bar = menu();
        item(bar, 221, a.t(T::None), f.appbar.is_none());
        for (id, label, edge) in [
            (222, "Left", AppBarEdge::Left),
            (223, "Top", AppBarEdge::Top),
            (224, "Right", AppBarEdge::Right),
            (225, "Bottom", AppBarEdge::Bottom),
        ] {
            item(bar, id, label, f.appbar == Some(edge));
        }
        if f.appbar.is_some() {
            separator(bar);
            item(bar, 226, "Hide title bar", f.appbar_hide_title);
            item(bar, 227, "Compact icons", f.appbar_compact);
            item(bar, 228, "Open with one click", f.appbar_single_click);
        }
        submenu(behave, "Reserve screen edge (AppBar)", bar);
        separator(behave);
        group::submenu(a, behave, f.id);
        desks::submenu(a, behave, f.desktop.as_deref());
        a.sub(m, T::Behavior, behave, g::SETTINGS);
        if f.tabs.len() < TABS {
            a.entry(tabs, 60, T::NewTab, false, g::TAB);
            a.entry(tabs, 61, T::NewPortal, false, g::PORTAL);
            a.entry(tabs, NEW_NOTE, T::NewNoteTab, false, g::NOTE);
        }
        if !note {
            a.entry(tabs, 58, T::FilterFiles, !f.active().filter.is_empty(), g::FILTER);
        }
        if note {
            separator(tabs);
            item(tabs, 280, "Trilium: connect existing note...", f.active().trilium.is_some());
            if let Some(link) = &f.active().trilium {
                item(tabs, 281, if link.paused { "Trilium: resume synchronization" } else { "Trilium: synchronize now" }, false);
                item(tabs, 282, "Trilium: disconnect (keep both notes)", false);
            }
        }
        if f.tabs.len() > 1 {
            a.entry(tabs, 62, T::DeleteTab, false, g::CLOSE);
        }
        a.sub(m, T::Tabs, tabs, g::TAB);
        separator(m);
        a.entry(m, 15, T::NewFence, false, g::ADD);
        a.entry(m, 59, T::Duplicate, false, g::TAB);
        a.entry(m, 14, T::DeleteFence, false, g::DELETE);
        a.entry(m, 17, T::Settings, false, g::SETTINGS);
        (m, a.rtl())
    }) else {
        return;
    };
    let id = popup(host::for_menu(h), m, rtl);
    if arrange::handle(h, id) || group::handle(h, id) || desks::handle(h, id) || titlebar::handle(h, id) {
        return;
    }
    match id {
        10 => edit::title(h),
        EDIT_NOTE => super::note::begin(h),
        NEW_NOTE => tabs::new_note(h),
        280 => {
            super::note::finish(h);
            crate::trilium::connect(h, f.active().id);
        }
        281 => {
            super::note::finish(h);
            crate::trilium::resume(f.active().id);
        }
        282 => crate::trilium::disconnect(f.active().id),
        11 => actions::color(h),
        12 => peek::toggle(h),
        13 if keep::on() && f.active().portal.is_none() => shell::desktop().iter().for_each(|d| shell::open(d)),
        13 => shell::open(&store::tab_dir(f.active())),
        14 => actions::delete(h),
        15 => crate::app::new_fence(),
        59 => crate::app::duplicate(f.id),
        16 => {
            update(h, |f| f.set(Field::Chameleon, |l| l.chameleon ^= true));
            super::anim::start(h);
        }
        17 => settings::open(),
        18 => update(h, |f| f.set(Field::AutoHeight, |l| l.auto_height ^= true)),
        65 => update(h, |f| f.set(Field::Labels, |l| l.labels ^= true)),
        209 => update(h, |f| f.set(Field::Wallpaper, |l| l.wallpaper ^= true)),
        k @ 214..=215 => update(h, |f| f.set(Field::Glass, |l| l.glass = k == 215)),
        212 => filter::toggle(h),
        213 => update(h, |f| f.set(Field::Home, |l| l.home ^= true)),
        210 => {
            update(h, |f| f.set(Field::Thumbs, |l| l.thumbs ^= true));
            items::reload(h);
        }
        66 => actions::reset_look(h),
        k @ ALIGN..=ALIGN_END => update(h, |f| f.set(Field::Align, |l| l.align = Align::ALL[k - ALIGN])),
        19 => update(h, |f| f.locked ^= true),
        220 => {
            update(h, |f| f.stay_on_top ^= true);
            super::window::raise(h, false);
        }
        221..=225 => {
            let edge = match id {
                222 => Some(AppBarEdge::Left),
                223 => Some(AppBarEdge::Top),
                224 => Some(AppBarEdge::Right),
                225 => Some(AppBarEdge::Bottom),
                _ => None,
            };
            update(h, |f| f.appbar = edge);
            super::appbar::schedule(h);
        }
        226 => {
            update(h, |f| {
                f.appbar_hide_title ^= true;
                if f.appbar_hide_title {
                    f.rolled = false;
                }
            });
            super::anim::start(h);
            super::appbar::schedule(h);
        }
        227 => {
            update(h, |f| {
                f.appbar_compact ^= true;
                if f.appbar_compact {
                    f.rolled = false;
                }
            });
            super::anim::start(h);
            super::appbar::schedule(h);
        }
        228 => update(h, |f| f.appbar_single_click ^= true),
        63 | 56 => update(h, |f| f.set(Field::Browse, |l| l.browse = id == 63)),
        k @ 20..=29 => update(h, |f| f.set(Field::Alpha, |l| l.alpha = Look::alpha_for(Look::PERCENTS[k - 20]))),
        k @ ICON_SIZE..=ICON_SIZE_END => items::set_icon(h, icons::SIZES[k - ICON_SIZE]),
        50 => update(h, |f| f.set(Field::Tint, |l| l.tint = None)),
        103 => update(h, |f| f.set(Field::LabelColor, |l| l.label_color = None)),
        104 => actions::label_color(h),
        k @ NAMES..=NAMES_END => update(h, |f| f.set(Field::LabelSize, |l| l.label_size = LabelSize::ALL[k - NAMES])),
        k @ SPACING..=SPACING_END => update(h, |f| f.set(Field::Spacing, |l| l.spacing = Spacing::ALL[k - SPACING])),
        k @ CORNER..=CORNER_END => update(h, |f| f.set(Field::Corner, |l| l.corner = Corner::ALL[k - CORNER])),
        51 => actions::tint(h),
        60 => tabs::new_tab(h),
        61 => tabs::new_portal(h),
        58 => tabs::filter(h),
        57 => crate::undo::undo(),
        62 => tabs::remove(h),
        k @ SYS..=SYS_END => system::toggle(h, Sys::ALL[k - SYS]),
        64 => {
            crate::app::edit(|a| a.fence_of(h).map(|f| f.vertical ^= true));
            if let Some(f) = fence_of(h) {
                layout::reorient(h, &f);
            }
            layout::apply(h);
        }
        _ => {}
    }
}
