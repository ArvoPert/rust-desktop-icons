use crate::domain::note::{Style, fonts};

pub(super) fn family(value: &str) -> Result<String, String> {
    let value = value.trim();
    let name =
        if value.len() >= 2 && ((value.starts_with('"') && value.ends_with('"')) || (value.starts_with('\'') && value.ends_with('\''))) {
            &value[1..value.len() - 1]
        } else {
            value
        };
    if name.is_empty()
        || !name.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        || fonts::clean(name).as_deref() != Some(name)
    {
        return Err(format!("unsupported font family: {value}"));
    }
    Ok(name.to_owned())
}

pub(super) fn color(value: &str) -> Result<u32, String> {
    let v = value.trim().to_ascii_lowercase();
    let rgb = if let Some(hex) = v.strip_prefix('#') {
        match hex.len() {
            3 if hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let mut n = 0;
                for c in hex.chars() {
                    let x = c.to_digit(16).unwrap();
                    n = (n << 8) | (x * 17);
                }
                n
            }
            6 => u32::from_str_radix(hex, 16).map_err(|_| format!("unsupported color: {value}"))?,
            _ => return Err(format!("unsupported color: {value}")),
        }
    } else if let Some(args) = v.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<_> = args.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            return Err(format!("unsupported color: {value}"));
        }
        let mut n = 0;
        for p in parts {
            n = (n << 8) | u32::from(p.parse::<u8>().map_err(|_| format!("unsupported color: {value}"))?);
        }
        n
    } else if let Some(args) = v.strip_prefix("hsl(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<_> = args.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            return Err(format!("unsupported color: {value}"));
        }
        let num = |s: &str| s.parse::<f64>().map_err(|_| format!("unsupported color: {value}"));
        let h = num(parts[0])?;
        let s = num(parts[1].strip_suffix('%').ok_or_else(|| format!("unsupported color: {value}"))?)?;
        let l = num(parts[2].strip_suffix('%').ok_or_else(|| format!("unsupported color: {value}"))?)?;
        if !h.is_finite() || !(0.0..=100.0).contains(&s) || !(0.0..=100.0).contains(&l) {
            return Err(format!("unsupported color: {value}"));
        }
        let (s, l) = (s / 100.0, l / 100.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let h = h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = if h < 1.0 {
            (c, x, 0.0)
        } else if h < 2.0 {
            (x, c, 0.0)
        } else if h < 3.0 {
            (0.0, c, x)
        } else if h < 4.0 {
            (0.0, x, c)
        } else if h < 5.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        let m = l - c / 2.0;
        let byte = |v: f64| ((v + m) * 255.0).round() as u32;
        (byte(r) << 16) | (byte(g) << 8) | byte(b)
    } else {
        match v.as_str() {
            "black" => 0,
            "white" => 0xffffff,
            "red" => 0xff0000,
            "green" => 0x008000,
            "blue" => 0x0000ff,
            "yellow" => 0xffff00,
            "gray" | "grey" => 0x808080,
            _ => return Err(format!("unsupported color: {value}")),
        }
    };
    // The note model uses Windows COLORREF (BGR), not CSS RGB.
    Ok((rgb & 0xff) << 16 | (rgb & 0xff00) | (rgb >> 16))
}

pub(super) fn declarations(raw: &str, st: &mut Style, document: bool) -> Result<bool, String> {
    let mut pre = false;
    for item in raw.split(';').filter(|s| !s.trim().is_empty()) {
        let (key, value) = item.split_once(':').ok_or_else(|| format!("invalid CSS declaration: {item}"))?;
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        let lower = value.to_ascii_lowercase();
        match key.as_str() {
            "font-family" => st.font = Some(fonts::id(&family(value)?)),
            "font-size" => {
                let pt = lower
                    .strip_suffix("pt")
                    .and_then(fonts::size)
                    .or_else(|| {
                        let px = lower.strip_suffix("px")?.trim().parse::<f64>().ok()?;
                        let pt = px * 0.75;
                        if pt.is_finite() && pt.fract() == 0.0 && pt >= f64::from(fonts::MIN_PT) && pt <= f64::from(fonts::MAX_PT) {
                            Some(pt as u8)
                        } else {
                            None
                        }
                    })
                    .ok_or_else(|| format!("unsupported font size: {value}"))?;
                st.size = Some(pt);
            }
            "white-space" if document && lower == "pre-wrap" => pre = true,
            "font-weight" if !document && matches!(lower.as_str(), "bold" | "700") => st.bold = true,
            "font-weight" if !document && matches!(lower.as_str(), "normal" | "400") => st.bold = false,
            "font-style" if !document && lower == "italic" => st.italic = true,
            "font-style" if !document && lower == "normal" => st.italic = false,
            "text-decoration" | "text-decoration-line" if !document && lower == "underline" => st.underline = true,
            "text-decoration" | "text-decoration-line" if !document && lower == "none" => st.underline = false,
            "color" if !document => st.color = Some(color(value)?),
            _ => return Err(format!("unsupported CSS: {key}: {value}")),
        }
    }
    Ok(pre)
}
