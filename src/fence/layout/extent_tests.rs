use super::*;
use crate::{
    app::{Item, with_test_fence},
    domain::{Look, columns::Mode, grid::Align},
    fence::{fence_of, items, layout},
};
use windows::{Win32::UI::WindowsAndMessaging::*, core::w};

struct Window(HWND);

impl Drop for Window {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

fn window() -> Window {
    Window(unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), WS_POPUP, 100, 100, 100, 100, None, None, Some(inst()), None).unwrap()
    })
}

fn item(n: usize) -> Item {
    Item { path: format!("item-{n}").into(), name: "Icon".encode_utf16().collect(), icon: 0, thumb: None, info: None }
}

#[test]
fn title_bar_thickness_changes_geometry_on_all_sides() {
    use crate::domain::BarThickness;
    let window = window();
    let h = window.0;
    let f = Fence::new(1, "Title", (100, 100, scale(h, 400), scale(h, 300)), Look::default());
    with_test_fence(h, f, vec![item(0)], || {
        for glass in [false, true] {
            for thickness in BarThickness::ALL {
                with(|a| {
                    let look = &mut a.fence_of(h).unwrap().look;
                    look.glass = glass;
                    look.bar_thickness = thickness;
                });
                let expected = thickness.scale(scale(h, if glass { 40 } else { 34 }));
                assert_eq!(layout::bar(h), expected);
                for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
                    with(|a| a.view(h).unwrap().side = side);
                    let geo = layout::geo(h, (scale(h, 400), scale(h, 300)));
                    assert_eq!(geo.bar, expected);
                    let (x0, y0, x1, y1) = geo.bar_rect();
                    assert_eq!(if side.vertical() { x1 - x0 } else { y1 - y0 }, expected);
                }
            }
        }
    });
}

#[test]
fn vertical_auto_size_removes_unused_columns_and_preserves_wrapping() {
    let window = window();
    let h = window.0;
    let mut f = Fence::new(1, "Side", (100, 100, scale(h, 400), scale(h, 300)), Look::default());
    f.vertical = true;
    with_test_fence(h, f, vec![item(0)], || {
        layout::orient(h);
        let cell = metrics(h).0;
        let chrome = chrome(h, true);
        let cap = chrome + 3 * cell;
        with(|a| a.fence_of(h).unwrap().w = cap);
        for count in [1, 2, 4, 0, 1] {
            with(|a| a.view(h).unwrap().items = (0..count).map(item).collect());
            let f = fence_of(h).unwrap();
            let size = layout::open_size(h, &f);
            assert_eq!(size.0, chrome + (count.clamp(1, 3) as i32) * cell);
            assert_eq!(f.w, cap);
            layout::resize(h, &f);
            assert_eq!((client_rect(h).right, client_rect(h).bottom), size);
            for side in [Side::Left, Side::Right] {
                with(|a| a.view(h).unwrap().side = side);
                let g = layout::geo_now(h);
                assert_eq!(grid::cols(g.grid_w(), cell), count.clamp(1, 3) as i32);
                for align in Align::ALL {
                    with(|a| a.fence_of(h).unwrap().look.align = align);
                    let c = crate::fence::shape(h, g.grid_w());
                    let flow = with(|a| layout::flow(a, h, g.grid_w(), c)).flatten().unwrap();
                    for i in 0..count {
                        let (x, y) = flow.origin(i);
                        let (x, y) = g.cell((x, y), (c.w, c.h));
                        assert_eq!(items::index_at(h, (x + c.w / 2, y + c.h / 2)), Some(i));
                    }
                    if count == 4 {
                        assert_eq!(flow.origin(3).1, cell);
                        assert!(g.view_h() > cell);
                    }
                }
            }
        }
    });
}

#[test]
fn vertical_auto_width_is_opt_in_and_does_not_change_other_views() {
    let window = window();
    let h = window.0;
    let mut f = Fence::new(1, "Side", (100, 100, scale(h, 600), scale(h, 300)), Look::default());
    f.vertical = true;
    with_test_fence(h, f, vec![item(0)], || {
        let width = |h| {
            let f = fence_of(h).unwrap();
            fit(h, &f, i32::MAX)
        };
        let original = fence_of(h).unwrap().w;
        assert!(width(h) < original);
        with(|a| a.fence_of(h).unwrap().look.auto_height = false);
        assert_eq!(width(h), original);
        with(|a| {
            let f = a.fence_of(h).unwrap();
            f.look.auto_height = true;
            f.active_mut().view = Some(Mode::List);
        });
        assert_eq!(width(h), original);
        with(|a| {
            let f = a.fence_of(h).unwrap();
            f.active_mut().view = Some(Mode::Icons);
            f.active_mut().note = Some(String::new());
        });
        assert_eq!(width(h), original);
        with(|a| {
            let f = a.fence_of(h).unwrap();
            f.active_mut().note = None;
            f.vertical = false;
        });
        assert_eq!(layout::open_size(h, &fence_of(h).unwrap()).0, original);
    });
}

#[test]
fn vertical_auto_height_follows_icon_size_instead_of_the_manual_minimum() {
    let window = window();
    let h = window.0;
    let mut f = Fence::new(1, &"W".repeat(100), (100, 100, scale(h, 600), scale(h, 300)), Look::default());
    f.vertical = true;
    with_test_fence(h, f, vec![item(0)], || {
        layout::orient(h);
        let mut previous = 0;
        for size in [12, 14, 16, 24, 48] {
            with(|a| {
                let f = a.fence_of(h).unwrap();
                f.look.icon = size;
                f.look.labels = false;
            });
            let f = fence_of(h).unwrap();
            let size = layout::open_size(h, &f);
            assert_eq!(size.1, scale(h, cell::TOP + f.look.icon + GAP + cell::TOP - EDGE));
            assert!(size.1 > previous);
            previous = size.1;
            layout::resize(h, &f);
            assert_eq!(client_rect(h).bottom, size.1);
            with(|a| a.fence_of(h).unwrap().active_mut().title = "Short".into());
            assert_eq!(layout::open_size(h, &fence_of(h).unwrap()), size);
            with(|a| a.fence_of(h).unwrap().look.labels = true);
            let labelled = layout::open_size(h, &fence_of(h).unwrap());
            assert!(labelled.1 > size.1);
            assert!(labelled.1 < scale(h, Fence::MIN.0));
        }
    });
}

#[test]
fn rolled_cover_is_only_the_bar_not_the_open_body() {
    let window = window();
    let h = window.0;
    let mut f = Fence::new(1, "Rolled", (200, 200, scale(h, 400), scale(h, 300)), Look::default());
    f.rolled = true;
    with_test_fence(h, f, vec![item(0)], || {
        let f = fence_of(h).unwrap();
        let open = layout::footprint(h).unwrap();
        let cover = layout::cover(h).unwrap();
        assert_eq!((open.right - open.left, open.bottom - open.top), layout::open_size(h, &f));
        assert_eq!((cover.right - cover.left, cover.bottom - cover.top), layout::size(h, &f));
        assert!(cover.bottom - cover.top < open.bottom - open.top);
        assert_eq!(cover.bottom - cover.top, layout::bar(h));
        let mid = (open.left + open.right) / 2;
        let body = (open.top + open.bottom) / 2;
        assert!(body >= cover.bottom || body < cover.top);
        assert!(mid >= cover.left && mid < cover.right);
    });
}
