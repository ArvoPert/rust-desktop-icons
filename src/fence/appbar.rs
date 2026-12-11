use super::{fence_of, layout, window};
use crate::{
    domain::{AppBarEdge, Fence},
    i18n::T,
    report,
    win::window_rect,
};
use std::{cell::RefCell, collections::HashMap};
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT, WPARAM},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect},
    UI::{Shell::*, WindowsAndMessaging::*},
};

pub(super) const WM_SYNC: u32 = WM_APP + 100;
pub(super) const WM_CALLBACK: u32 = WM_APP + 101;

#[derive(Clone, Copy)]
struct Bar {
    edge: AppBarEdge,
    rect: Option<RECT>,
    fullscreen: bool,
    dragging: bool,
    target: Option<RECT>,
}

thread_local! {
    static BARS: RefCell<HashMap<isize, Bar>> = RefCell::new(HashMap::new());
}

fn key(h: HWND) -> isize {
    h.0 as isize
}

fn bar(h: HWND) -> Option<Bar> {
    BARS.with(|bars| bars.borrow().get(&key(h)).copied())
}

pub(super) fn is_registered(h: HWND) -> bool {
    bar(h).is_some()
}

pub(super) fn fullscreen(h: HWND) -> bool {
    bar(h).is_some_and(|b| b.fullscreen)
}

fn data(h: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, uCallbackMessage: WM_CALLBACK, ..Default::default() }
}

pub(super) fn monitor(r: &RECT) -> Option<RECT> {
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromRect(r, MONITOR_DEFAULTTONEAREST), &mut mi) }.as_bool().then_some(mi.rcMonitor)
}

pub(super) fn origin(h: HWND, f: &Fence, (w, ht): (i32, i32)) -> Option<(i32, i32)> {
    let b = bar(h)?;
    let r = b.rect?;
    Some(position(b.edge, r, (f.x, f.y), (w, ht)))
}

pub(super) fn bounds(h: HWND, edge: AppBarEdge) -> Option<RECT> {
    bar(h).filter(|b| b.edge == edge)?.rect
}

fn position(edge: AppBarEdge, r: RECT, (x, y): (i32, i32), (w, ht): (i32, i32)) -> (i32, i32) {
    let x = x.clamp(r.left, (r.right - w).max(r.left));
    let y = y.clamp(r.top, (r.bottom - ht).max(r.top));
    match edge {
        AppBarEdge::Left => (r.left, y),
        AppBarEdge::Top => (x, r.top),
        AppBarEdge::Right => (r.right - w, y),
        AppBarEdge::Bottom => (x, r.bottom - ht),
    }
}

fn query(h: HWND, edge: AppBarEdge, screen: RECT, (w, ht): (i32, i32)) -> APPBARDATA {
    let mut abd = data(h);
    abd.uEdge = match edge {
        AppBarEdge::Left => ABE_LEFT,
        AppBarEdge::Top => ABE_TOP,
        AppBarEdge::Right => ABE_RIGHT,
        AppBarEdge::Bottom => ABE_BOTTOM,
    };
    abd.rc = screen;
    unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut abd) };
    match edge {
        AppBarEdge::Left => abd.rc.right = abd.rc.left + w,
        AppBarEdge::Top => abd.rc.bottom = abd.rc.top + ht,
        AppBarEdge::Right => abd.rc.left = abd.rc.right - w,
        AppBarEdge::Bottom => abd.rc.top = abd.rc.bottom - ht,
    }
    abd
}

pub fn initialize(h: HWND) {
    window::raise(h, false);
    schedule(h);
}

pub(super) fn schedule(h: HWND) {
    if !is_registered(h) && super::read(h, |f| f.appbar.is_some()) != Some(true) {
        return;
    }
    let _ = unsafe { PostMessageW(Some(h), WM_SYNC, WPARAM(0), LPARAM(0)) };
}

pub(super) fn remove(h: HWND) {
    if BARS.with(|bars| bars.borrow_mut().remove(&key(h))).is_some() {
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut data(h)) };
    }
}

pub fn shutdown() {
    let handles = BARS.with(|bars| bars.borrow().keys().copied().collect::<Vec<_>>());
    for h in handles {
        remove(HWND(h as *mut _));
    }
}

pub(super) fn activate(h: HWND) {
    if is_registered(h) {
        unsafe { SHAppBarMessage(ABM_ACTIVATE, &mut data(h)) };
    }
}

pub(super) fn moved(h: HWND) {
    if is_registered(h) {
        unsafe { SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut data(h)) };
    }
}

pub(super) fn begin_drag(h: HWND) {
    BARS.with(|bars| {
        if let Some(b) = bars.borrow_mut().get_mut(&key(h)) {
            b.dragging = true;
        }
    });
}

pub(super) fn end_drag(h: HWND) {
    let target = window_rect(h);
    BARS.with(|bars| {
        if let Some(b) = bars.borrow_mut().get_mut(&key(h)) {
            b.dragging = false;
            b.target = Some(target);
        }
    });
}

pub(super) fn sync(h: HWND) {
    if bar(h).is_some_and(|b| b.dragging) {
        return;
    }
    let edge = fence_of(h).and_then(|f| f.appbar).filter(|_| unsafe { IsWindowVisible(h) }.as_bool());
    let Some(edge) = edge else {
        if is_registered(h) {
            remove(h);
            window::raise(h, false);
            layout::apply(h);
        }
        return;
    };
    if !is_registered(h) {
        if unsafe { SHAppBarMessage(ABM_NEW, &mut data(h)) } == 0 {
            report::alert(T::ErrFenceWindow, "Windows AppBar registration failed");
            crate::app::edit(|a| a.fence_of(h).map(|f| f.appbar = None));
            return;
        }
        BARS.with(|bars| bars.borrow_mut().insert(key(h), Bar { edge, rect: None, fullscreen: false, dragging: false, target: None }));
        window::raise(h, false);
    }
    let target = bar(h).and_then(|b| b.target).unwrap_or_else(|| window_rect(h));
    let Some(screen) = monitor(&target) else {
        remove(h);
        crate::app::edit(|a| a.fence_of(h).map(|f| f.appbar = None));
        window::raise(h, false);
        report::alert(T::ErrFenceWindow, "Windows AppBar: could not find a monitor");
        return;
    };
    let Some(f) = fence_of(h) else { return };
    let (w, ht) = layout::size(h, &f);
    let mut abd = query(h, edge, screen, (w, ht));
    if bar(h).is_some_and(|b| b.edge == edge && b.rect == Some(abd.rc)) {
        BARS.with(|bars| {
            if let Some(b) = bars.borrow_mut().get_mut(&key(h)) {
                b.target = None;
            }
        });
        return;
    }
    unsafe { SHAppBarMessage(ABM_SETPOS, &mut abd) };
    BARS.with(|bars| {
        if let Some(b) = bars.borrow_mut().get_mut(&key(h)) {
            b.edge = edge;
            b.rect = Some(abd.rc);
            b.target = None;
        }
    });
    layout::apply(h);
}

pub(super) fn notify(h: HWND, wp: WPARAM, lp: LPARAM) {
    match wp.0 as u32 {
        ABN_POSCHANGED => schedule(h),
        ABN_FULLSCREENAPP => {
            let fullscreen = lp.0 != 0;
            BARS.with(|bars| {
                if let Some(b) = bars.borrow_mut().get_mut(&key(h)) {
                    b.fullscreen = fullscreen;
                }
            });
            let after = if fullscreen { HWND_BOTTOM } else { HWND_TOPMOST };
            let _ = unsafe { SetWindowPos(h, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::LRESULT;
    use windows::core::w;

    #[test]
    fn docked_window_keeps_its_length_and_stays_within_the_available_edge() {
        let r = RECT { left: -1920, top: 40, right: 0, bottom: 1040 };
        assert_eq!(position(AppBarEdge::Top, r, (-1000, 100), (300, 80)), (-1000, 40));
        assert_eq!(position(AppBarEdge::Bottom, r, (100, 100), (300, 80)), (-300, 960));
        assert_eq!(position(AppBarEdge::Left, r, (-1000, -50), (100, 300)), (-1920, 40));
        assert_eq!(position(AppBarEdge::Right, r, (-1000, 900), (100, 300)), (-100, 740));
    }

    #[test]
    #[ignore = "changes the active desktop work area"]
    fn windows_reserves_and_releases_work_area() {
        unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, wp, lp) }
        }
        struct TestWindow(HWND);
        impl Drop for TestWindow {
            fn drop(&mut self) {
                unsafe {
                    SHAppBarMessage(ABM_REMOVE, &mut data(self.0));
                    let _ = DestroyWindow(self.0);
                }
            }
        }
        let class = w!("RDI.AppBarTest");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: crate::win::inst().into(), lpszClassName: class, ..Default::default() };
        assert_ne!(unsafe { RegisterClassW(&wc) }, 0);
        let h = unsafe {
            CreateWindowExW(WS_EX_TOOLWINDOW, class, w!(""), WS_POPUP, 0, 0, 200, 30, None, None, Some(crate::win::inst()), None)
        }
        .unwrap();
        let window = TestWindow(h);
        let info = || {
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            assert!(unsafe { GetMonitorInfoW(MonitorFromRect(&window_rect(h), MONITOR_DEFAULTTONEAREST), &mut mi) }.as_bool());
            mi
        };
        let before = info();
        assert_ne!(unsafe { SHAppBarMessage(ABM_NEW, &mut data(h)) }, 0, "AppBar registration failed");
        for edge in [AppBarEdge::Top, AppBarEdge::Left, AppBarEdge::Bottom, AppBarEdge::Right] {
            let mut abd = query(h, edge, before.rcMonitor, (30, 30));
            unsafe { SHAppBarMessage(ABM_SETPOS, &mut abd) };
            let mut expected = before.rcWork;
            match edge {
                AppBarEdge::Top => expected.top += 30,
                AppBarEdge::Left => expected.left += 30,
                AppBarEdge::Bottom => expected.bottom -= 30,
                AppBarEdge::Right => expected.right -= 30,
            }
            assert_eq!(info().rcWork, expected, "AppBar did not reserve the expected work area for {edge:?}");
        }
        drop(window);
        let mut after = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        assert!(unsafe { GetMonitorInfoW(MonitorFromRect(&before.rcMonitor, MONITOR_DEFAULTTONEAREST), &mut after) }.as_bool());
        assert_eq!(after.rcWork, before.rcWork, "Work area was not restored");
    }
}
