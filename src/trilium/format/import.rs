use super::{
    css,
    inline::{Flow, attrs, styled},
};
use crate::domain::note::{Block, Doc, Line, Style};
use scraper::{ElementRef, Html, node::Node};

fn block(el: ElementRef<'_>, block: Block, st: Style, pre: bool) -> Result<Vec<Line>, String> {
    let st = styled(el, st, None, &[])?;
    let mut flow = Flow::new(block, pre);
    flow.children(el, st, false)?;
    Ok(flow.finish())
}

fn list(el: ElementRef<'_>, st: Style, pre: bool) -> Result<Vec<Line>, String> {
    let tag = el.value().name();
    let task = el.value().attr("class") == Some("todo-list");
    if task && tag != "ul" {
        return Err("checklist must use ul".into());
    }
    let st = styled(el, st, if task { Some("todo-list") } else { None }, &[])?;
    let mut lines = vec![];
    for node in el.children() {
        match node.value() {
            Node::Text(t) if t.trim().is_empty() => continue,
            Node::Element(e) if e.name() == "li" => {
                let li = ElementRef::wrap(node).unwrap();
                let st = styled(li, st, None, &["data-list-item-id"])?;
                let mut flow = Flow::new(if tag == "ol" { Block::Number } else { Block::Bullet }, pre);
                // CKEditor sometimes wraps the sole item body in a paragraph.
                let children: Vec<_> = li.children().filter(|n| !matches!(n.value(), Node::Text(t) if t.trim().is_empty())).collect();
                if children.len() == 1 && matches!(children[0].value(), Node::Element(e) if e.name() == "p") {
                    let p = ElementRef::wrap(children[0]).unwrap();
                    let st = styled(p, st, None, &[])?;
                    flow.children(p, st, tag == "ul")?;
                } else {
                    flow.children(li, st, tag == "ul")?;
                }
                let checked = flow.check;
                let mut item = flow.finish();
                if item.len() != 1 {
                    return Err("multiple lines inside list item".into());
                }
                if let Some(checked) = checked {
                    item[0].block = Block::Task(checked);
                } else if task {
                    return Err("checklist item has no checkbox".into());
                }
                lines.extend(item);
            }
            _ => return Err("unsupported content in list".into()),
        }
    }
    if lines.is_empty() {
        return Err("empty list is not representable".into());
    }
    Ok(lines)
}

fn container(el: ElementRef<'_>, st: Style, pre: bool, out: &mut Vec<Line>) -> Result<(), String> {
    let mut flow: Option<Flow> = None;
    for node in el.children() {
        match node.value() {
            Node::Text(t) if flow.is_none() && t.trim().is_empty() => {}
            Node::Text(t) => flow.get_or_insert_with(|| Flow::new(Block::Text, pre)).text(t, st)?,
            Node::Element(e) => {
                let child = ElementRef::wrap(node).unwrap();
                let name = e.name();
                if matches!(name, "p" | "h1" | "h2" | "ul" | "ol" | "div") {
                    if let Some(f) = flow.take() {
                        out.extend(f.finish());
                    }
                    match name {
                        "p" => out.extend(block(child, Block::Text, st, pre)?),
                        "h1" => out.extend(block(child, Block::Title, st, pre)?),
                        "h2" => out.extend(block(child, Block::Subtitle, st, pre)?),
                        "ul" | "ol" => {
                            let items = list(child, st, pre)?;
                            if out.last().is_some_and(|l| l.block == Block::Number)
                                && items.first().is_some_and(|l| l.block == Block::Number)
                            {
                                return Err("adjacent numbered lists restart numbering".into());
                            }
                            out.extend(items);
                        }
                        "div" => {
                            let next = styled(child, st, None, &[])?;
                            let before = out.len();
                            container(child, next, pre, out)?;
                            if out.len() == before {
                                out.push(Line::default());
                            }
                        }
                        _ => unreachable!(),
                    }
                } else {
                    flow.get_or_insert_with(|| Flow::new(Block::Text, pre)).element(child, st, false)?;
                }
            }
            Node::Comment(_) => return Err("HTML comments are not supported".into()),
            _ => return Err("unsupported HTML node".into()),
        }
    }
    if let Some(f) = flow {
        out.extend(f.finish());
    }
    Ok(())
}

pub(super) fn read(html: &str) -> Result<Doc, String> {
    let parsed = Html::parse_fragment(html);
    if !parsed.errors.is_empty() {
        return Err(format!("invalid HTML: {}", parsed.errors[0]));
    }
    let root = parsed.root_element();
    for node in root.descendants() {
        if node.ancestors().take(130).count() >= 130 {
            return Err("HTML nesting is too deep".into());
        }
    }
    let mut doc = Doc { lines: vec![], font: None, size: None };
    let meaningful: Vec<_> = root.children().filter(|n| !matches!(n.value(), Node::Text(t) if t.trim().is_empty())).collect();
    if meaningful.len() == 1
        && let Some(wrapper) = ElementRef::wrap(meaningful[0])
    {
        let marker = wrapper.value().attr("data-ottv-document");
        let style = wrapper.value().attr("style").unwrap_or("");
        let document_style = style.split(';').any(|item| {
            item.split_once(':')
                .is_some_and(|(key, _)| matches!(key.trim().to_ascii_lowercase().as_str(), "font-family" | "font-size" | "white-space"))
        });
        if marker.is_some() || (wrapper.value().name() == "div" && document_style) {
            if wrapper.value().name() != "div" || marker.is_some_and(|v| v != "1") {
                return Err("invalid document wrapper".into());
            }
            attrs(wrapper, None, &["data-ottv-document"])?;
            let (mut defaults, mut inherited, mut pre) = (Style::default(), Style::default(), false);
            for item in style.split(';').filter(|s| !s.trim().is_empty()) {
                let key = item.split_once(':').map(|(key, _)| key.trim().to_ascii_lowercase()).unwrap_or_default();
                if marker.is_some() || matches!(key.as_str(), "font-family" | "font-size" | "white-space") {
                    pre |= css::declarations(item, &mut defaults, true)?;
                } else {
                    css::declarations(item, &mut inherited, false)?;
                }
            }
            doc.font = defaults.font;
            doc.size = defaults.size;
            container(wrapper, inherited, pre, &mut doc.lines)?;
            if doc.lines.is_empty() {
                doc.lines.push(Line::default());
            }
            return Ok(doc);
        }
    }
    container(root, Style::default(), false, &mut doc.lines)?;
    if doc.lines.is_empty() {
        doc.lines.push(Line::default());
    }
    Ok(doc)
}
