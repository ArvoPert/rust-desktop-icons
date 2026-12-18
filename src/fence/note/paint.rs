use super::shape::Body;
use crate::{
    app::Note,
    domain::note::{Block, Style, links},
    layered::{ACCENT, Frame, glyph},
    render::{Canvas, flat, premul},
};
use windows::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{DT_CENTER, DT_NOCLIP, DT_RIGHT, DT_SINGLELINE, DT_VCENTER},
};

type Rect = (i32, i32, i32, i32);

pub(in crate::fence) const LINK: u32 = 0x00_DA_69_09;

fn ink(st: Style, linked: bool) -> Option<u32> {
    st.color.or(linked.then_some(LINK))
}

fn moved(b: &Body, scroll: i32, (x0, y0, x1, y1): Rect) -> Rect {
    let (ox, oy) = (b.origin.0, b.origin.1 - scroll);
    (x0 + ox, y0 + oy, x1 + ox, y1 + oy)
}

fn rect((x0, y0, x1, y1): Rect) -> RECT {
    RECT { left: x0, top: y0, right: x1, bottom: y1 }
}

pub(in crate::fence) fn text(frame: &Frame, b: &Body, scroll: i32, color: Option<u32>, s: &impl Fn(i32) -> i32) {
    for r in b.layout.rows.iter().filter(|r| r.y - scroll < frame.h && r.y + r.h - scroll > -b.origin.1) {
        let l = &b.doc.lines[r.line];
        let urls = links::spans(&l.text);
        let linked = |i: usize| urls.iter().any(|(a, z, _)| (*a..*z).contains(&i));
        for (a, z, st) in l.runs(r.start, r.end) {
            let mut i = a;
            while i < z {
                let on = linked(i);
                let mut j = i + 1;
                while j < z && linked(j) == on {
                    j += 1;
                }
                if ink(st, on) == color {
                    let (x, y) = (r.x + r.xs[i - r.start], r.y + r.base - b.ascent(l, st));
                    let mut t = b.wide(l, (i, j));
                    frame.text_w(b.font(l, st), &mut t, &mut rect(moved(b, scroll, (x, y, x + 100_000, r.y + r.h))), DT_SINGLELINE | DT_NOCLIP);
                }
                i = j;
            }
        }
        if color.is_some() || r.start != 0 {
            continue;
        }
        let mark = match l.block {
            Block::Bullet => "•".to_string(),
            Block::Number => format!("{}.", b.numbers[r.line]),
            _ => continue,
        };
        let flags = if l.block == Block::Bullet { DT_CENTER } else { DT_RIGHT };
        let y = r.y + r.base - b.ascent(l, Default::default());
        let area = moved(b, scroll, (0, y, b.indent - s(6), r.y + r.h));
        frame.text(b.font(l, Default::default()), &mark, rect(area), flags | DT_SINGLELINE);
    }
}

pub(in crate::fence) fn colors(b: &Body) -> Vec<u32> {
    let mut out: Vec<u32> = vec![];
    for c in b.doc.lines.iter().flat_map(|l| l.styles.iter().filter_map(|s| s.color)) {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    let auto_link = b.doc.lines.iter().any(|l| {
        links::spans(&l.text).iter().any(|(a, z, _)| (*a..*z).any(|i| l.styles.get(i).is_none_or(|s| s.color.is_none())))
    });
    if auto_link && !out.contains(&LINK) {
        out.push(LINK);
    }
    out
}

fn tasks(b: &Body) -> impl Iterator<Item = (&crate::domain::note::Row, bool)> {
    b.layout.rows.iter().filter(|r| r.start == 0).filter_map(|r| match b.doc.lines[r.line].block {
        Block::Task(done) => Some((r, done)),
        _ => None,
    })
}

pub(in crate::fence) fn done(b: &Body, scroll: i32) -> Vec<Rect> {
    let rows = b.layout.rows.iter().filter(|r| b.doc.lines[r.line].block == Block::Task(true));
    rows.map(|r| moved(b, scroll, (r.x, r.y, r.x + r.xs.last().copied().unwrap_or(0) + 4, r.y + r.h))).collect()
}

pub(in crate::fence) fn under(c: &mut Canvas, b: &Body, scroll: i32, edit: Option<&Note>, (ink, glass): (u32, bool), rows: (i32, i32)) {
    let s3 = (b.line_h / 6).max(2);
    if let Some(n) = edit.filter(|n| n.ed.selecting()) {
        for r in b.layout.spans(n.ed.range(), b.line_h / 3) {
            c.rrect(moved(b, scroll, r), 2., flat(premul(ACCENT, if glass { 70 } else { 110 })), rows, false);
        }
    }
    for (r, done) in tasks(b) {
        let bx = moved(b, scroll, b.check_box(r));
        if done {
            c.rrect(bx, s3 as f32, flat(premul(ACCENT, 255)), rows, false);
        } else {
            c.rrect(bx, s3 as f32, flat(premul(ink, 26)), rows, false);
            c.rrect(bx, s3 as f32, flat(premul(ink, 160)), rows, true);
        }
    }
}

pub(in crate::fence) fn checks(frame: &Frame, b: &Body, scroll: i32) -> bool {
    let mut any = false;
    for (r, _) in tasks(b).filter(|t| t.1) {
        frame.text(b.glyphs, &glyph::CHECK.to_string(), rect(moved(b, scroll, b.check_box(r))), DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        any = true;
    }
    any
}

pub(in crate::fence) fn caret(c: &mut Canvas, b: &Body, scroll: i32, n: &Note, fg: u32, rows: (i32, i32)) {
    if !n.caret || n.ed.selecting() {
        return;
    }
    let (x, y, h) = b.layout.caret(n.ed.caret);
    let (x, y) = (x + b.origin.0, y + b.origin.1 - scroll);
    c.rrect((x, y, x + (b.line_h / 14).max(1), y + h), 0., flat(premul(fg, 255)), rows, false);
}
