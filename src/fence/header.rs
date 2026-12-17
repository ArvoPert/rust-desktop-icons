use super::field::{self, Field};
use super::glassbar;
use crate::{
    domain::{Fence, color, grid::Align, side::Geo, vertical},
    layered::{Frame, measure},
    render::{Canvas, blend, blit, flat, premul, rotate_cw},
};
use windows::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, HFONT},
};

pub(super) fn segment(w: i32, n: usize, i: usize) -> (i32, i32) {
    let n = n.max(1) as i32;
    (i as i32 * w / n, (i as i32 + 1) * w / n)
}

pub(super) fn loupe_end(len: i32, f: &Fence, single: bool) -> i32 {
    if single || f.tabs.len() < 2 { len } else { segment(len, f.tabs.len(), f.tab.min(f.tabs.len() - 1)).1 }
}

fn roll_w(len: i32, t: i32, f: &Fence) -> i32 {
    if f.hidden_title() || f.compact_bar() || len < t * 3 { 0 } else { t }
}

/// Right edge reserved for the roll-down button (and loupe when present).
pub(super) fn chrome_end(len: i32, t: i32, f: &Fence, loupe: Option<bool>) -> i32 {
    let end = loupe.map(|single| loupe_end(len, f, single)).unwrap_or(len);
    end - roll_w(len, t, f)
}

pub(super) fn roll_hit(len: i32, t: i32, f: &Fence, loupe: Option<bool>, along: i32) -> bool {
    let w = roll_w(len, t, f);
    if w == 0 {
        return false;
    }
    let end = loupe.map(|single| loupe_end(len, f, single)).unwrap_or(len);
    (end - w..end).contains(&along)
}

pub(super) fn room(len: i32, t: i32, f: &Fence, loupe: Option<bool>) -> impl Fn(i32, i32) -> i32 {
    let stop = chrome_end(len, t, f, loupe);
    let edge_at = loupe.map(|single| loupe_end(len, f, single)).unwrap_or(len);
    move |edge, r| if edge == edge_at || edge == len { r.min(stop) } else { r }
}

fn text_colors(f: &Fence) -> (u32, u32) {
    color::text_on(f.look.bar_color.unwrap_or(f.look.color))
}

fn layers(fr: &mut Frame, f: &Fence, s: &impl Fn(i32) -> i32, rows: (i32, i32)) {
    if f.look.glass {
        let (fg, shade) = color::glass_text(f.look.bar_color.unwrap_or(f.look.color));
        return fr.text_layers_with(fg, shade, s(1), rows);
    }
    let (fg, shade) = text_colors(f);
    fr.text_layers(fg, shade, s(2), rows)
}

pub(super) fn title_align(f: &Fence, hint: Option<&str>) -> DRAW_TEXT_FORMAT {
    match f.look.title_align {
        _ if hint.is_some_and(|h| h.starts_with('←')) => DT_LEFT,
        Align::Left => DT_LEFT,
        Align::Center => DT_CENTER,
        Align::Right => DT_RIGHT,
    }
}

pub(super) fn title_pad(len: i32, pad: i32, upright: bool) -> i32 {
    if upright { pad.min(len.max(0) / 8) } else { pad }
}

fn text(frame: &Frame, font: HFONT, (f, hint): (&Fence, Option<&str>), t: i32, (pad, loupe): (i32, Option<bool>), upright: bool) {
    let (w, n, room) = (frame.w, f.tabs.len(), room(frame.w, t, f, loupe));
    let skip = |title: &str| upright && vertical::has_ideographic(title);
    let flags = DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
    if n == 1 || hint.is_some() {
        let title = hint.unwrap_or(&f.tabs[0].title);
        if skip(title) {
            return;
        }
        let margin = title_pad(w, t / 2, upright);
        return frame.text(font, title, RECT { left: margin, top: 0, right: room(w, w - margin), bottom: t }, flags | title_align(f, hint));
    }
    let flags = flags | DT_CENTER;
    for (i, tab) in f.tabs.iter().enumerate() {
        if skip(&tab.title) {
            continue;
        }
        let (x0, x1) = segment(w, n, i);
        let pad = title_pad(x1 - x0, pad, upright);
        frame.text(font, &tab.title, RECT { left: x0 + pad, top: 0, right: room(x1, x1 - pad), bottom: t }, flags);
    }
}

pub(super) fn strip((w, t): (i32, i32), (flipped, rest): (bool, i32), s: &impl Fn(i32) -> i32) -> (i32, i32, i32, i32) {
    let ext = rest.clamp(0, s(16));
    if flipped { (0, -ext, w, t) } else { (0, 0, w, t + ext) }
}

fn shapes(c: &mut Canvas, f: &Fence, (active, tabs): (Option<usize>, bool), edge: (bool, i32), s: &impl Fn(i32) -> i32) {
    let (w, t, n, body) = (c.w, c.h, f.tabs.len(), f.look.alpha);
    let base = f.look.bar_color.unwrap_or(f.look.color);
    let (tone, ink) = (|k, a: u8| premul(color::shade(base, k), a), color::ink(base));
    let (shape, line) = (strip((w, t), edge, s), if edge.0 { 0 } else { t - 1 });
    let r = f.look.corner.px();
    c.rrect(shape, s(r) as f32, (tone(-20, body.saturating_add(50)), tone(-34, body.saturating_add(60))), (0, t), false);
    let inset = (s(r) - edge.1.clamp(0, s(16))).max(0);
    c.rrect((inset, line, w - inset, line + 1), 0., flat(premul(ink, 34)), (0, t), false);
    if n > 1 && tabs {
        if let Some(i) = active {
            let (x0, x1) = segment(w, n, i.min(n - 1));
            let pad = s(4).min(t / 4);
            c.rrect((x0 + s(4), pad, x1 - s(4), t - pad), s(r.min(6)) as f32, flat(premul(ink, 38)), (0, t), false);
        }
        for i in 1..n {
            let x = segment(w, n, i).0;
            let pad = s(9).min((t - 1).max(0) / 2);
            c.rrect((x, pad, x + 1, t - pad), 0., flat(premul(ink, 40)), (0, t), false);
        }
    }
}

type Column = (String, (i32, i32), Align);

fn columns(len: i32, (f, hint): (&Fence, Option<&str>), (pad, margin): (i32, i32), room: impl Fn(i32, i32) -> i32) -> Vec<Column> {
    let (n, whole) = (f.tabs.len(), (margin, room(len, len - margin)));
    match hint {
        Some(h) if vertical::has_ideographic(h) => {
            let back = h.starts_with('←');
            vec![(h.replace('←', "↑"), whole, if back { Align::Left } else { f.look.title_align })]
        }
        Some(_) => vec![],
        None if n == 1 => {
            let title = &f.tabs[0].title;
            if vertical::has_ideographic(title) { vec![(title.clone(), whole, f.look.title_align)] } else { vec![] }
        }
        None => (f.tabs.iter().enumerate())
            .filter(|(_, tab)| vertical::has_ideographic(&tab.title))
            .map(|(i, tab)| {
                let (y0, y1) = segment(len, n, i);
                (tab.title.clone(), (y0 + pad, room(y1, y1 - pad)), Align::Center)
            })
            .collect(),
    }
}

fn upright(
    turned: &[u32],
    (t, len): (i32, i32),
    font: HFONT,
    (f, hint): (&Fence, Option<&str>),
    loupe: Option<bool>,
    s: &impl Fn(i32) -> i32,
) -> Option<Frame> {
    let glass = f.look.glass;
    let (pad, margin) = if glass { (s(10), s(16)) } else { (s(8), t / 2) };
    let gaps = (title_pad(len / f.tabs.len().max(1) as i32, pad, true), title_pad(len, margin, true));
    let columns = columns(len, (f, hint), gaps, room(len, t, f, loupe));
    if columns.is_empty() {
        return None;
    }
    let mut col = Frame::new(t, len)?;
    col.canvas.px().copy_from_slice(turned);
    let probe: Vec<u16> = "国Ag".encode_utf16().collect();
    let line = measure(font, &probe, t, DT_SINGLELINE | DT_CENTER).max(1);
    for (title, range, align) in columns {
        for (ch, y) in vertical::column(&title, line, range, align).into_iter().filter(|(c, _)| *c != ' ') {
            col.text(font, &ch.to_string(), RECT { left: 0, top: y, right: t, bottom: y + line }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
    col.flush();
    layers(&mut col, f, s, (0, len));
    Some(col)
}

pub(super) fn paint(
    main: &mut Frame,
    g: &Geo,
    (font, plain, glyphs, loupe): (HFONT, HFONT, HFONT, Option<bool>),
    (f, hint): (&Fence, Option<&str>),
    active: Option<usize>,
    field: Option<&Field>,
    s: impl Fn(i32) -> i32,
) {
    let fg = text_colors(f).0;
    let (len, t) = (g.length(), g.bar);
    let side_bar = g.side.vertical();
    let Some(mut bar) = Frame::new(len, t) else { return };
    let glass = f.look.glass.then_some(font);
    match (field, glass) {
        (Some(fl), _) => field::text(&bar, (plain, glyphs), fl, t, &s),
        (None, Some(font)) => glassbar::text(&bar, font, (f, hint), loupe, side_bar, &s),
        (None, None) => text(&bar, font, (f, hint), t, (s(8), loupe), side_bar),
    }
    if field.is_none() {
        let end = loupe.map(|single| loupe_end(len, f, single)).unwrap_or(len);
        let roll = roll_w(len, t, f);
        if loupe.is_some() {
            let left = end - t - roll;
            let r = RECT { left, top: 0, right: left + t - s(4), bottom: t };
            bar.text(glyphs, &crate::layered::glyph::SEARCH.to_string(), r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        if roll > 0 {
            let glyph = if f.rolled { crate::layered::glyph::DOWN } else { crate::layered::glyph::UP };
            let r = RECT { left: end - roll, top: 0, right: end - s(4), bottom: t };
            bar.text(glyphs, &glyph.to_string(), r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
    bar.flush();
    let (bx0, by0, bx1, by1) = g.body();
    let rest = if side_bar { bx1 - bx0 } else { by1 - by0 };
    let plain_bar = hint.is_none() && field.is_none();
    let edge = (g.side.flipped(), rest);
    match glass {
        Some(_) => glassbar::shapes(&mut bar.canvas(), f, (active, plain_bar), edge, &s),
        None => shapes(&mut bar.canvas(), f, (active, plain_bar), edge, &s),
    }
    if let Some(fl) = field {
        field::dim_hint(&mut bar, fl, t, &s);
        field::shapes(&mut bar, color::ink(f.look.bar_color.unwrap_or(f.look.color)), t, &s);
    }
    layers(&mut bar, f, &s, (0, t));
    if let Some(fl) = field {
        field::caret(&mut bar, plain, fl, fg, t, &s);
    }
    let (x0, y0, _, _) = g.bar_rect();
    let put = if glass.is_some() { blend } else { blit };
    if !side_bar {
        let c = main.canvas();
        return put(c.px, c.w, bar.canvas.px(), len, (x0, y0));
    }
    let turned = rotate_cw(bar.canvas.px(), len, t);
    let mut col = field.is_none().then(|| upright(&turned, (t, len), font, (f, hint), loupe, &s)).flatten();
    let c = main.canvas();
    put(c.px, c.w, col.as_mut().map_or(&turned[..], |col| &*col.canvas.px()), t, (x0, y0));
}

#[cfg(test)]
#[path = "header_tests.rs"]
mod tests;
