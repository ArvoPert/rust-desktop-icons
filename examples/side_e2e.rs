mod support;

use serde_json::{Value, json};
use std::{env, fs, thread, time::Duration};
use support::dump::dump;
use support::{app, drag, fence_cfg, fences, point, quit, rect, scale, wait, wheel, windows, work};
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    UI::WindowsAndMessaging::*,
};

fn hit(h: HWND, (x, y): (i32, i32)) -> u32 {
    let lp = ((y as u32 & 0xFFFF) << 16 | (x as u32 & 0xFFFF)) as isize;
    unsafe { SendMessageW(h, WM_NCHITTEST, None, Some(LPARAM(lp))) }.0 as u32
}

fn main() {
    let w = work();
    let root = env::temp_dir().join(format!("rdi-side-{}", std::process::id()));
    let (data, shots) = (root.join("RustDesktopIcons"), root.join("dumps"));
    fs::create_dir_all(&shots).unwrap();
    for id in [1, 2, 3, 4u64] {
        let dir = data.join("fences").join(id.to_string());
        fs::create_dir_all(&dir).unwrap();
        for i in 1..=9 {
            fs::write(dir.join(format!("A rather long file name {i}.txt")), "x").unwrap();
        }
    }
    let cell = scale(104);
    let side = |id: u64, x: i32, auto: bool, h: i32| {
        json!({"id": id, "x": w.left + x, "y": w.top + scale(40), "w": scale(4 + 10) + 3 * cell, "h": h, "vertical": true,
            "borderless": true, "auto_height": auto, "custom": ["Borderless", "AutoHeight"], "tabs": [{"id": id, "title": format!("Side {id}")}]})
    };
    let gap = scale(30) + 3 * cell;
    let (low, (gone, empty)) = (w.top + scale(80) + 3 * cell, (root.join("gone"), root.join("empty")));
    fs::create_dir_all(&empty).unwrap();
    let flat = |id: u64, x: i32, extra: Value| {
        let mut f = json!({"id": id, "x": w.left + x, "y": low, "w": scale(200), "h": scale(150), "auto_height": false, "custom": ["AutoHeight"],
            "tabs": [{"id": id, "title": "Flat"}]});
        f.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        f
    };
    let mut right = side(4, 0, true, scale(200));
    right.as_object_mut().unwrap().extend(
        json!({"x": w.right - scale(40), "y": low, "w": scale(60) + 3 * cell, "borderless": false, "custom": ["AutoHeight"]})
            .as_object()
            .unwrap()
            .clone(),
    );
    let portal = |p: &std::path::Path| json!({"tabs": [{"id": 0, "title": "Portal", "portal": p}]});
    let (mut p7, mut p8) = (portal(&gone), portal(&empty));
    (p7["tabs"][0]["id"], p8["tabs"][0]["id"]) = (json!(7), json!(8));
    let cfg = json!({"lang": "en", "auto_update": false, "auto_sort": false, "version": env!("CARGO_PKG_VERSION"), "peek_key": null, "search_key": null,
        "fences": [side(1, scale(20), true, scale(200)), side(2, scale(20) + gap, false, 3 * cell), side(3, scale(20) + 2 * gap, false, 2 * cell + scale(20)),
            right, flat(5, scale(20), json!({"locked": true})), flat(6, scale(240), json!({"auto_height": true})),
            flat(7, scale(460), p7), flat(8, scale(680), p8)]});
    fs::write(data.join("config.json"), serde_json::to_vec_pretty(&cfg).unwrap()).unwrap();
    let mut child = app(&root, &[("RDI_TOP", "1"), ("RDI_DUMP", shots.to_str().unwrap())], &[]);
    let pid = child.id();
    let mut fails = vec![];
    let mut check = |ok: bool, what: &str| support::verdict(ok, what, &mut fails);
    check(wait(10, || fences(pid).len() == 8), "eight fences shown");
    thread::sleep(Duration::from_millis(1500));
    let hwnd = |id: u64| {
        let f: Value = fence_cfg(&data, id);
        let (x, y) = (f["x"].as_i64().unwrap_or(0) as i32, f["y"].as_i64().unwrap_or(0) as i32);
        let near = |h: &HWND| {
            (rect(*h).top - y).abs() < scale(20) && ((rect(*h).left - x).abs() < scale(20) || (rect(*h).right - x).abs() < scale(60))
        };
        windows(pid, "RustDesktopIcons.Fence").into_iter().find(near).unwrap_or_default()
    };
    let away = || point((w.right - scale(10), w.top + scale(10)));
    let rows = |r: RECT, n: i32| (r.bottom - r.top) > (n - 1) * cell && (r.bottom - r.top) <= n * cell + scale(10);

    let a = hwnd(1);
    let r = rect(a);
    let mid = (r.top + r.bottom) / 2;
    check(rows(r, 3), &format!("auto height: 9 items in 3 columns give 3 rows ({} px)", r.bottom - r.top));
    check(hit(a, (r.left + 1, mid)) == HTLEFT && hit(a, (r.right - 2, mid)) == HTRIGHT, "auto height: left and right edges resize");
    away();
    thread::sleep(Duration::from_millis(600));
    let plain = dump(&shots, 1);
    point((r.left + 1, mid));
    check(wait(3, || dump(&shots, 1) != plain), "no title area on a side bar: touching the bar edge shows the bar");
    away();
    check(wait(3, || dump(&shots, 1) == plain), "and it hides again when the mouse leaves");
    let cx = (r.left + r.right) / 2;
    check(
        ![HTTOP, HTBOTTOM].contains(&hit(a, (cx, r.top + 1))) && hit(a, (cx, r.bottom - 2)) != HTBOTTOM,
        "auto height: top and bottom edges do not",
    );
    drag((r.right - 2, mid), (r.right - 2 + 2 * cell, mid));
    thread::sleep(Duration::from_millis(800));
    let wide = rect(a);
    check(wide.right - wide.left > r.right - r.left + cell && rows(wide, 2), "auto height: a wider fence gets fewer rows");
    check(
        wait(4, || fence_cfg(&data, 1)["w"].as_i64() == Some((wide.right - wide.left) as i64)),
        "auto height: the dragged width is saved",
    );

    let wheeled = |id: u64| {
        let r = rect(hwnd(id));
        point(((r.left + r.right) / 2, (r.top + r.bottom) / 2));
        thread::sleep(Duration::from_millis(600));
        let before = dump(&shots, id);
        for _ in 0..3 {
            wheel(false);
        }
        thread::sleep(Duration::from_millis(600));
        before.is_some() && dump(&shots, id) != before
    };
    check(!wheeled(2), "a fence exactly 3 rows tall does not scroll");
    check(wheeled(3), "a fence shorter than its rows still scrolls");

    let b = hwnd(4);
    let r = rect(b);
    let mid = (r.top + r.bottom) / 2;
    check(
        r.right > w.right - scale(40) && r.left < w.right - scale(40) - 2 * cell && rows(r, 3),
        &format!("a side bar at the screen edge opens to the left ({r:?})"),
    );
    check(
        hit(b, (r.right - scale(12), mid)) == HTCAPTION && hit(b, (r.left + 1, mid)) == HTLEFT,
        "its bar moves it and its far edge resizes",
    );
    drag((r.left + 1, mid), (r.left + 1 - cell, mid));
    thread::sleep(Duration::from_millis(800));
    let moved = rect(b);
    check((moved.right - r.right).abs() <= 2 && moved.left < r.left - cell / 2, "widening it keeps the bar where it was");

    let (l, a) = (rect(hwnd(5)), rect(hwnd(6)));
    let edges = [HTLEFT, HTRIGHT, HTTOP, HTBOTTOM, HTBOTTOMRIGHT];
    let (ly, lx) = ((l.top + l.bottom) / 2, (l.left + l.right) / 2);
    let locked = [(l.left + 1, ly), (l.right - 2, ly), (lx, l.bottom - 2), (l.right - 2, l.bottom - 2)].map(|p| hit(hwnd(5), p));
    check(locked.iter().all(|z| !edges.contains(z)), "a locked fence offers no edge to resize");
    let (ay, ax) = ((a.top + a.bottom) / 2, (a.left + a.right) / 2);
    check(
        hit(hwnd(6), (a.left + 1, ay)) == HTLEFT
            && hit(hwnd(6), (a.right - 2, ay)) == HTRIGHT
            && hit(hwnd(6), (ax, a.bottom - 2)) != HTBOTTOM,
        "a fence with automatic height resizes only its width",
    );

    support::double_click((ax, a.top + scale(10)));
    check(wait(3, || fence_cfg(&data, 6)["rolled"] == true), "a double click on the title bar rolls the fence up");

    away();
    thread::sleep(Duration::from_millis(600));
    check(dump(&shots, 7).is_some() && dump(&shots, 7) != dump(&shots, 8), "a portal whose folder is missing says so");
    fs::create_dir_all(&gone).unwrap();
    check(wait(20, || dump(&shots, 7) == dump(&shots, 8)), "and shows the folder once it is back");

    quit(&mut child);
    let _ = fs::remove_dir_all(&root);
    if fails.is_empty() {
        println!("SIDE E2E OK");
    } else {
        println!("{} check(s) failed", fails.len());
        std::process::exit(1);
    }
}
