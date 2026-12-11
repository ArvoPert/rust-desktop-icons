use super::css;
use crate::domain::note::{Block, Doc, Line, Style, fonts};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn font(id: u16) -> Result<String, String> {
    let name = fonts::name(id);
    if fonts::id(&name) != id {
        return Err(format!("unknown font id: {id}"));
    }
    css::family(&name)?;
    Ok(name)
}

fn size(pt: u8) -> Result<u8, String> {
    if !(fonts::MIN_PT..=fonts::MAX_PT).contains(&pt) {
        return Err(format!("unsupported font size: {pt}"));
    }
    Ok(pt)
}

fn style(s: Style) -> Result<String, String> {
    let mut css = String::new();
    if s.bold {
        css.push_str("font-weight:bold;");
    }
    if s.italic {
        css.push_str("font-style:italic;");
    }
    if s.underline {
        css.push_str("text-decoration:underline;");
    }
    if let Some(c) = s.color {
        if c > 0xffffff {
            return Err(format!("invalid text color: {c}"));
        }
        let rgb = (c & 0xff) << 16 | (c & 0xff00) | (c >> 16);
        css.push_str(&format!("color:#{rgb:06x};"));
    }
    if let Some(f) = s.font {
        css.push_str(&format!("font-family:'{}';", font(f)?));
    }
    if let Some(pt) = s.size {
        css.push_str(&format!("font-size:{}pt;", size(pt)?));
    }
    Ok(css)
}

fn line(out: &mut String, l: &Line) -> Result<(), String> {
    if l.text.len() != l.styles.len() {
        return Err("line text/style length mismatch".into());
    }
    if l.text.iter().any(|c| c.is_control()) {
        return Err("control characters inside a line are not representable".into());
    }
    for (a, b, st) in l.runs(0, l.len()) {
        let text: String = l.text[a..b].iter().collect();
        let css = style(st)?;
        if css.is_empty() {
            out.push_str(&escape(&text));
        } else {
            out.push_str(&format!("<span style=\"{}\">{}</span>", escape(&css), escape(&text)));
        }
    }
    if l.is_empty() {
        out.push_str("<br>");
    }
    Ok(())
}

pub(super) fn write(doc: &Doc) -> Result<String, String> {
    if doc.lines.is_empty() {
        return Err("document must contain at least one line".into());
    }
    let mut root = String::from("white-space:pre-wrap;");
    if let Some(f) = doc.font {
        root.push_str(&format!("font-family:'{}';", font(f)?));
    }
    if let Some(pt) = doc.size {
        root.push_str(&format!("font-size:{}pt;", size(pt)?));
    }
    let mut out = format!("<div data-ottv-document=\"1\" style=\"{}\">", escape(&root));
    let mut list = None;
    for l in &doc.lines {
        let kind = match l.block {
            Block::Bullet => Some("ul"),
            Block::Number => Some("ol"),
            Block::Task(_) => Some("task"),
            _ => None,
        };
        if list != kind {
            if let Some(old) = list {
                out.push_str(if old == "ol" { "</ol>" } else { "</ul>" });
            }
            if let Some(new) = kind {
                out.push_str(match new {
                    "ol" => "<ol>",
                    "task" => "<ul class=\"todo-list\">",
                    _ => "<ul>",
                });
            }
            list = kind;
        }
        match l.block {
            Block::Text => out.push_str("<p>"),
            Block::Title => out.push_str("<h1>"),
            Block::Subtitle => out.push_str("<h2>"),
            Block::Bullet | Block::Number => out.push_str("<li>"),
            Block::Task(checked) => {
                out.push_str("<li><label class=\"todo-list__label\"><input type=\"checkbox\" disabled=\"disabled\"");
                if checked {
                    out.push_str(" checked");
                }
                out.push_str("><span class=\"todo-list__label__description\">");
            }
        }
        line(&mut out, l)?;
        out.push_str(match l.block {
            Block::Text => "</p>",
            Block::Title => "</h1>",
            Block::Subtitle => "</h2>",
            Block::Task(_) => "</span></label></li>",
            _ => "</li>",
        });
    }
    if let Some(old) = list {
        out.push_str(if old == "ol" { "</ol>" } else { "</ul>" });
    }
    out.push_str("</div>");
    Ok(out)
}
