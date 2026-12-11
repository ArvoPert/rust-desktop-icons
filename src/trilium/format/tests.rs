use super::{from_html, to_html};
use crate::domain::note::{Block, Doc, Line, Style, fonts};

fn line(block: Block, text: &str, style: Style) -> Line {
    Line { block, text: text.chars().collect(), styles: vec![style; text.chars().count()] }
}

#[test]
fn round_trip_all_blocks_styles_and_document_defaults() {
    let style =
        Style { bold: true, italic: true, underline: true, color: Some(0x563412), font: Some(fonts::id("Ink Free")), size: Some(20) };
    let doc = Doc {
        font: Some(fonts::id("Georgia")),
        size: Some(14),
        lines: vec![
            line(Block::Title, "<Title & >", style),
            line(Block::Subtitle, "Sub", Style::default()),
            line(Block::Title, "", style),
            line(Block::Subtitle, "", style),
            line(Block::Text, "  plain  text ", Style::default()),
            line(Block::Text, "", style),
            line(Block::Bullet, "bullet", style),
            line(Block::Bullet, "", style),
            line(Block::Number, "one", style),
            line(Block::Number, "two", Style::default()),
            line(Block::Task(true), "done", style),
            line(Block::Task(false), "", style),
        ],
    };
    let html = to_html(&doc).unwrap();
    assert!(html.contains("color:#123456"));
    assert_eq!(from_html(&html).unwrap(), doc);
}

#[test]
fn document_style_survives_removed_wrapper_attribute() {
    let doc = Doc {
        font: Some(fonts::id("Georgia")),
        size: Some(14),
        lines: vec![
            line(Block::Text, "  plain  ", Style::default()),
            line(Block::Text, "override", Style { font: Some(fonts::id("Consolas")), size: Some(9), ..Style::default() }),
            Line::default(),
        ],
    };
    let html = to_html(&doc).unwrap().replace(" data-ottv-document=\"1\"", "");
    assert_eq!(from_html(&html).unwrap(), doc);
    let imported = from_html(r#"<div style="font-family:Georgia;font-size:14pt;font-weight:bold"><p>x</p></div>"#).unwrap();
    assert_eq!((imported.font, imported.size), (doc.font, doc.size));
    assert!(imported.lines[0].styles[0].bold);
    assert!(from_html(r#"<div style="font-family:Georgia;background:red"><p>x</p></div>"#).is_err());
}

#[test]
fn imports_ckeditor_html() {
    let html = r#"<h1>Heading</h1><p>Hello <strong>bold</strong><br>next <span style="color:hsl(0, 100%, 50%);font-family:'Georgia';font-size:14pt">red</span></p><ul><li>one</li><li><p>two</p></li></ul><ol><li>three</li></ol><ul class="todo-list"><li><label class="todo-list__label"><input type="checkbox" checked="checked"><span class="todo-list__label__description">Done</span></label></li><li><label class="todo-list__label"><input type="checkbox"><span class="todo-list__label__description">Todo</span></label></li></ul>"#;
    let doc = from_html(html).unwrap();
    assert_eq!(
        doc.lines.iter().map(|l| l.block).collect::<Vec<_>>(),
        vec![Block::Title, Block::Text, Block::Text, Block::Bullet, Block::Bullet, Block::Number, Block::Task(true), Block::Task(false)]
    );
    assert!(doc.lines[1].styles[6].bold);
    let red = doc.lines[2].styles[5];
    assert_eq!((red.color, red.font, red.size), (Some(0x0000ff), Some(fonts::id("Georgia")), Some(14)));
    assert_eq!(from_html(&to_html(&doc).unwrap()).unwrap(), doc);
}

#[test]
fn refuses_unrepresentable_markup_and_styles() {
    for html in [
        "<table><tr><td>data</td></tr></table>",
        "<p><img src=x></p>",
        "<p><a href=x>link</a></p>",
        "<ul><li>x<ul><li>nested</li></ul></li></ul>",
        "<p style=\"background:red\">x</p>",
        "<p style=\"font-size:15px\">x</p>",
        "<p><script>alert(1)</script></p>",
        "<ol start=\"4\"><li>x</li></ol>",
        "<p class=\"unknown\">x</p>",
        "<p><input type=checkbox></p>",
        "<p style=\"color:transparent\">x</p>",
        "<h1>a<br>b</h1>",
        "<ol><li>a</li></ol><ol><li>b</li></ol>",
        "<span style=\"font-family:'\">x</span>",
    ] {
        assert!(from_html(html).is_err(), "accepted {html}");
    }
}

#[test]
fn imports_plain_checkboxes_and_exact_pixel_sizes() {
    let doc =
        from_html(r#"<ul><li><input type="checkbox" checked>Done</li><li>Bullet</li></ul><p><span style="font-size:16px">x</span></p>"#)
            .unwrap();
    assert_eq!(doc.lines.iter().map(|l| l.block).collect::<Vec<_>>(), vec![Block::Task(true), Block::Bullet, Block::Text]);
    assert_eq!(doc.lines[2].styles[0].size, Some(12));
}

#[test]
fn imports_ckeditor_list_item_ids() {
    let unchecked = r#"<ul class="todo-list"><li data-list-item-id="ec027bd1c962f3d9775d1cb68c4dd6eb9"><label class="todo-list__label"><input type="checkbox" disabled="disabled"><span class="todo-list__label__description">Example</span></label></li></ul>"#;
    let checked = unchecked.replace(r#"disabled="disabled""#, r#"disabled="disabled" checked="checked""#);
    for (html, state) in [(unchecked, false), (checked.as_str(), true)] {
        let doc = from_html(html).unwrap();
        assert_eq!(doc.lines, vec![line(Block::Task(state), "Example", Style::default())]);
        let exported = to_html(&doc).unwrap();
        assert!(exported.contains(r#"<input type="checkbox" disabled="disabled""#));
        assert_eq!(from_html(&exported).unwrap(), doc);
    }

    let html = r#"<ul><li data-list-item-id="a">Example</li></ul><ol><li data-list-item-id="b">Example</li></ol>"#;
    let doc = from_html(html).unwrap();
    assert_eq!(doc.lines, vec![line(Block::Bullet, "Example", Style::default()), line(Block::Number, "Example", Style::default())]);
    for html in [
        r#"<p data-list-item-id="a">Example</p>"#,
        r#"<ul><li data-list-item-id="a" data-other="x">Example</li></ul>"#,
        r#"<ul><li data-list-item-id="a" style="background:red">Example</li></ul>"#,
        r#"<ul><li data-list-item-id="a"><a href="x">Example</a></li></ul>"#,
    ] {
        assert!(from_html(html).is_err(), "accepted {html}");
    }
}

#[test]
fn rejects_invalid_models() {
    let mut doc = Doc::default();
    doc.lines[0].text.push('x');
    assert!(to_html(&doc).is_err());
    doc.lines[0].styles.push(Style { color: Some(0x1000000), ..Style::default() });
    assert!(to_html(&doc).is_err());
    doc.lines.clear();
    assert!(to_html(&doc).is_err());
}

#[test]
fn rejects_excessive_nesting() {
    let html = format!("<p>{}x{}</p>", "<span>".repeat(140), "</span>".repeat(140));
    assert!(from_html(&html).is_err());
}
