use super::{Config, Tab};

mod doc;
mod edit;
pub mod fonts;
pub mod links;
pub mod sync;
mod wrap;

pub use doc::{Block, Doc, Line, Style};
pub use edit::{Editor, Flag, Pos};
pub use wrap::{Layout, Metrics, Row, Shape, layout};

pub const MAX: usize = 20_000;

pub fn clean(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).take(MAX).collect::<String>().trim_end_matches('\n').to_string()
}

pub fn max_scroll(content: i32, view: i32) -> i32 {
    (content - view).max(0)
}

impl Tab {
    pub fn files(&self) -> bool {
        self.portal.is_none() && self.note.is_none()
    }

    pub fn note(id: u64, title: &str) -> Tab {
        Tab { id, title: title.into(), note: Some(String::new()), ..Tab::default() }
    }
}

impl Config {
    pub(super) fn sanitize_notes(&mut self) {
        for t in self.fences.iter_mut().flat_map(|f| f.tabs.iter_mut()) {
            t.note = t.note.take().filter(|_| t.portal.is_none()).map(|n| clean(&n));
            if t.note.is_some() {
                (t.kinds, t.pins, t.system, t.expire) = (vec![], vec![], vec![], None);
            }
            if t.note.is_none() {
                t.trilium = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Fence, Look};

    #[test]
    fn notes_keep_their_lines_and_drop_control_characters() {
        assert_eq!(clean("a\r\nb\rc\u{7}\td  \n\n"), "a\nb\nc\td  ");
        assert_eq!(clean("- \n"), "- ");
        assert_eq!(clean(&"x".repeat(MAX + 5)).len(), MAX);
        assert_eq!((max_scroll(500, 200), max_scroll(100, 200)), (300, 0));
    }

    #[test]
    fn a_note_tab_holds_no_files() {
        let n = Tab::note(4, "Note");
        assert!(!n.files() && Tab::default().files() && !Tab { portal: Some("/x".into()), ..Tab::default() }.files());
        let mut f = Fence::new(1, "A", (0, 0, 300, 200), Look::default());
        f.tabs.push(Tab { kinds: vec![crate::domain::kind::Kind::Apps], note: Some("hi\r\n".into()), ..Tab::note(2, "N") });
        f.tabs.push(Tab { id: 3, portal: Some("/p".into()), note: Some("x".into()), ..Tab::default() });
        let c = Config { fences: vec![f], ..Config::default() }.sanitized();
        let t = &c.fences[0].tabs;
        assert_eq!((t[1].note.as_deref(), t[1].kinds.len(), t[2].note.as_deref()), (Some("hi"), 0, None));
        assert_eq!(c.rule_for(&[crate::domain::kind::Kind::Apps]), None);
        assert!(c.targets().iter().all(|(_, tab, _)| *tab != 2) && c.move_targets(None).iter().all(|(_, t, _)| t.note.is_none()));
        assert_eq!(c.clone().sanitized(), c);
    }

    #[test]
    fn note_links_survive_restart_but_never_turn_file_tabs_into_remote_notes() {
        let binding = sync::Binding {
            note_id: "abc123".into(),
            server: "https://notes.example.com".into(),
            base: Some(sync::Base { local: "**saved**".into(), remote_hash: "remote-version".into() }),
            paused: true,
        };
        let mut f = Fence::new(1, "Notes", (0, 0, 300, 200), Look::default());
        f.tabs = vec![Tab { trilium: Some(binding.clone()), ..Tab::note(1, "Note") }];
        f.tabs.push(Tab { id: 2, trilium: Some(binding.clone()), ..Tab::default() });
        let cfg = Config { fences: vec![f], ..Config::default() }.sanitized();
        let saved = serde_json::to_vec(&cfg).unwrap();
        let restored = Config::parse(&saved).unwrap().sanitized();
        assert_eq!(restored.fences[0].tabs[0].trilium, Some(binding));
        assert!(restored.fences[0].tabs[1].trilium.is_none());
    }
}
