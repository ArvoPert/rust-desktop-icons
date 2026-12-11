use super::css;
use crate::domain::note::{Block, Line, Style};
use scraper::{ElementRef, node::Node};

pub(super) fn attrs(el: ElementRef<'_>, allowed_class: Option<&str>, extra: &[&str]) -> Result<(), String> {
    for (name, value) in el.value().attrs() {
        match name {
            "style" => {}
            "class" if allowed_class == Some(value) => {}
            n if extra.contains(&n) => {}
            _ => return Err(format!("unsupported attribute {name} on <{}>", el.value().name())),
        }
    }
    Ok(())
}

pub(super) fn styled(el: ElementRef<'_>, mut st: Style, class: Option<&str>, extra: &[&str]) -> Result<Style, String> {
    attrs(el, class, extra)?;
    if let Some(css) = el.value().attr("style") {
        css::declarations(css, &mut st, false)?;
    }
    Ok(st)
}

pub(super) struct Flow {
    pub lines: Vec<Line>,
    line: Line,
    pending: Option<Style>,
    pub check: Option<bool>,
    pre: bool,
    breaks: usize,
}

impl Flow {
    pub fn new(block: Block, pre: bool) -> Self {
        Self { lines: vec![], line: Line { block, ..Line::default() }, pending: None, check: None, pre, breaks: 0 }
    }

    fn push(&mut self, c: char, st: Style) {
        self.line.text.push(c);
        self.line.styles.push(st);
    }

    pub fn text(&mut self, text: &str, st: Style) -> Result<(), String> {
        for c in text.chars() {
            if matches!(self.line.block, Block::Title | Block::Subtitle)
                && self.breaks > 0
                && (self.pre || !matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0c'))
            {
                return Err("line break inside heading".into());
            }
            if self.pre {
                if c.is_control() {
                    return Err("unsupported control character in text".into());
                }
                self.push(c, st);
            } else if matches!(c, ' ' | '\t' | '\r' | '\n' | '\x0c') {
                if !self.line.is_empty() && self.pending.is_none() {
                    self.pending = Some(st);
                }
            } else {
                if c.is_control() {
                    return Err("unsupported control character in text".into());
                }
                if let Some(s) = self.pending.take() {
                    self.push(' ', s);
                }
                self.push(c, st);
            }
        }
        Ok(())
    }

    fn line_break(&mut self) -> Result<(), String> {
        if matches!(self.line.block, Block::Title | Block::Subtitle) && (!self.line.is_empty() || self.breaks > 0) {
            return Err("line break inside heading".into());
        }
        if self.line.block.listed() {
            // A break in an item is not another list item in HTML.
            if !self.line.is_empty() || self.breaks > 0 {
                return Err("line break inside list item".into());
            }
        }
        self.pending = None;
        self.breaks += 1;
        let block = self.line.block;
        self.lines.push(std::mem::replace(&mut self.line, Line { block, ..Line::default() }));
        Ok(())
    }

    pub fn children(&mut self, el: ElementRef<'_>, st: Style, task: bool) -> Result<(), String> {
        for child in el.children() {
            match child.value() {
                Node::Text(t) => self.text(t, st)?,
                Node::Element(_) => self.element(ElementRef::wrap(child).unwrap(), st, task)?,
                Node::Comment(_) => return Err("HTML comments are not supported".into()),
                _ => return Err("unsupported HTML node".into()),
            }
        }
        Ok(())
    }

    pub fn element(&mut self, el: ElementRef<'_>, mut st: Style, task: bool) -> Result<(), String> {
        let tag = el.value().name();
        match tag {
            "br" => {
                attrs(el, None, &[])?;
                if el.value().attr("style").is_some() {
                    return Err("styled line break".into());
                }
                self.line_break()
            }
            "input" if task => {
                attrs(el, None, &["type", "checked", "disabled"])?;
                if el.value().attr("style").is_some()
                    || el.value().attr("type") != Some("checkbox")
                    || self.check.is_some()
                    || !self.line.is_empty()
                    || !self.lines.is_empty()
                {
                    return Err("unsupported checkbox".into());
                }
                self.check = Some(el.value().attr("checked").is_some());
                Ok(())
            }
            "strong" | "b" | "em" | "i" | "u" | "span" | "label" => {
                let class = match tag {
                    "span" if task => Some("todo-list__label__description"),
                    "label" if task => Some("todo-list__label"),
                    _ => None,
                };
                if tag == "label" && !task {
                    return Err("label outside checklist".into());
                }
                match tag {
                    "strong" | "b" => st.bold = true,
                    "em" | "i" => st.italic = true,
                    "u" => st.underline = true,
                    _ => {}
                }
                st = styled(el, st, class, &[])?;
                self.children(el, st, task)
            }
            _ => Err(format!("unsupported inline element <{tag}>")),
        }
    }

    pub fn finish(mut self) -> Vec<Line> {
        // CKEditor uses one BR as the placeholder for an empty block.
        if self.breaks == 1 && self.line.is_empty() && self.lines.len() == 1 && self.lines[0].is_empty() {
            return self.lines;
        }
        self.lines.push(self.line);
        self.lines
    }
}
