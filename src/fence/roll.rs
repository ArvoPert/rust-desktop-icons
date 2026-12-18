use super::{header, layout, peek, to_client};
use windows::Win32::Foundation::HWND;

pub(super) fn bar_click(h: HWND, screen: (i32, i32)) -> bool {
    let g = layout::geo_now(h);
    let single = super::browse::current(h).is_some();
    let Some(along) = g.along_bar(to_client(h, screen)) else { return false };
    let hit = super::read(h, |f| {
        let loupe = (f.active().portal.is_some() || super::filter::active(h)).then_some(single);
        header::roll_hit(g.length(), g.bar, f, loupe, along)
    }) == Some(true);
    if hit {
        crate::undo::step(|| peek::toggle(h));
    }
    hit
}
