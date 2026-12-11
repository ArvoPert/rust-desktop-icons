use super::*;
use windows::Win32::Graphics::Gdi::{DEFAULT_GUI_FONT, DT_MODIFYSTRING, DT_NOPREFIX, DrawTextW, GetStockObject, SelectObject};

#[test]
fn short_vertical_headers_show_a_long_title_with_an_ellipsis() {
    let font = HFONT(unsafe { GetStockObject(DEFAULT_GUI_FONT) }.0);
    let mut f = Fence::new(1, &"W".repeat(100), (0, 0, 100, 100), Default::default());
    for len in [28, 64, 100] {
        for glass in [false, true] {
            let t = if glass { 40 } else { 34 };
            let mut actual = Frame::new(len, t).unwrap();
            let mut expected = Frame::new(len, t).unwrap();
            let margin = title_pad(len, if glass { 16 } else { t / 2 }, true);
            let mut r = RECT { left: margin, top: 0, right: len - margin, bottom: t };
            let mut title: Vec<u16> = f.active().title.encode_utf16().chain([0; 4]).collect();
            unsafe {
                SelectObject(expected.dc(), font.into());
                DrawTextW(
                    expected.dc(),
                    &mut title,
                    &mut r,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_MODIFYSTRING | DT_NOPREFIX,
                );
            }
            let shown = String::from_utf16_lossy(&title[..title.iter().position(|&c| c == 0).unwrap()]);
            assert!(shown.ends_with("..."), "{shown}");
            f.look.title_align = Align::Center;
            if glass {
                glassbar::text(&actual, font, (&f, None), None, true, &|v| v);
            } else {
                text(&actual, font, (&f, None), t, (8, None), true);
            }
            actual.flush();
            expected.flush();
            assert!(actual.mask.px().iter().any(|&p| p != 0));
            assert_eq!(actual.mask.px(), expected.mask.px());
        }
    }
}
