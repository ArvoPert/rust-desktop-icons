use super::{
    Look,
    columns::{self, Column, Mode},
    compat,
    inherit::Field,
    kind::Kind,
    matching::Expire,
    order::Sort,
    pins::Pin,
    screens::Rect,
    system::Sys,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AppBarEdge {
    Left,
    Top,
    Right,
    Bottom,
}

pub(super) fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(64).collect()
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tab {
    pub id: u64,
    #[serde(deserialize_with = "compat::text")]
    pub title: String,
    pub portal: Option<PathBuf>,
    #[serde(deserialize_with = "compat::known")]
    pub kinds: Vec<Kind>,
    #[serde(deserialize_with = "compat::or_default")]
    pub sort: Sort,
    pub order: Vec<String>,
    #[serde(skip_serializing)]
    pub recycle: bool,
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "compat::known")]
    pub system: Vec<Sys>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pins: Vec<Pin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire: Option<Expire>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub filter: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub desc: bool,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "compat::or_default")]
    pub view: Option<Mode>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub folder_views: BTreeMap<String, Mode>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "compat::some_known")]
    pub columns: Option<Vec<Column>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "compat::or_default")]
    pub trilium: Option<super::note::sync::Binding>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub free: bool,
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "compat::known")]
    pub slots: Vec<Slot>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub folder_slots: BTreeMap<String, Vec<Slot>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub name: String,
    pub col: u16,
    pub row: u16,
}

impl Slot {
    pub fn rename(slots: &mut [Slot], from: &str, to: &str) {
        if from.eq_ignore_ascii_case(to) {
            return;
        }
        for s in slots.iter_mut().filter(|s| s.name.eq_ignore_ascii_case(from)) {
            s.name = to.to_string();
        }
    }

    /// When a folder listing replaces one name with another (create then rename, or
    /// Explorer rename), keep the cell. Returns true if slots changed.
    pub fn reconcile(slots: &mut Vec<Slot>, before: &[String], after: &[String]) -> bool {
        let has = |list: &[String], n: &str| list.iter().any(|m| m.eq_ignore_ascii_case(n));
        let gone: Vec<&str> = before.iter().map(String::as_str).filter(|n| !has(after, n)).collect();
        let came: Vec<&str> = after.iter().map(String::as_str).filter(|n| !has(before, n)).collect();
        if gone.len() == 1 && came.len() == 1 {
            let (from, to) = (gone[0], came[0]);
            if slots.iter().any(|s| s.name.eq_ignore_ascii_case(from)) {
                Self::rename(slots, from, to);
                return true;
            }
        }
        let n = slots.len();
        slots.retain(|s| has(after, &s.name));
        slots.len() != n
    }
}

fn view_key(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

impl Tab {
    pub fn mode(&self, list: bool) -> Mode {
        self.view.unwrap_or(if list { Mode::List } else { Mode::Icons })
    }

    pub fn mode_at(&self, dir: Option<&Path>, list: bool) -> Mode {
        match dir {
            Some(p) => self.folder_views.get(&view_key(p)).copied().unwrap_or_else(|| self.mode(list)),
            None => self.mode(list),
        }
    }

    pub fn set_view_at(&mut self, dir: Option<&Path>, mode: Mode) {
        match dir {
            Some(p) => {
                self.folder_views.insert(view_key(p), mode);
            }
            None => self.view = Some(mode),
        }
    }

    pub fn slots_at(&self, dir: Option<&Path>) -> &[Slot] {
        match dir {
            Some(p) => self.folder_slots.get(&view_key(p)).map_or(&[], Vec::as_slice),
            None => &self.slots,
        }
    }

    pub fn set_slots_at(&mut self, dir: Option<&Path>, slots: Vec<Slot>) {
        match dir {
            Some(p) => {
                if slots.is_empty() {
                    self.folder_slots.remove(&view_key(p));
                } else {
                    self.folder_slots.insert(view_key(p), slots);
                }
            }
            None => self.slots = slots,
        }
    }

    pub fn rename_slot_at(&mut self, dir: Option<&Path>, from: &str, to: &str) {
        match dir {
            Some(p) => {
                if let Some(slots) = self.folder_slots.get_mut(&view_key(p)) {
                    Slot::rename(slots, from, to);
                }
            }
            None => Slot::rename(&mut self.slots, from, to),
        }
    }

    pub fn columns(&self) -> Vec<Column> {
        self.columns.clone().unwrap_or_else(columns::defaults)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fence {
    pub id: u64,
    #[serde(skip_serializing_if = "String::is_empty", deserialize_with = "compat::text")]
    pub title: String,
    #[serde(deserialize_with = "compat::int")]
    pub x: i32,
    #[serde(deserialize_with = "compat::int")]
    pub y: i32,
    #[serde(deserialize_with = "compat::int")]
    pub w: i32,
    #[serde(deserialize_with = "compat::int")]
    pub h: i32,
    pub rolled: bool,
    pub locked: bool,
    pub stay_on_top: bool,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "compat::or_default")]
    pub appbar: Option<AppBarEdge>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub appbar_hide_title: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub appbar_compact: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub appbar_single_click: bool,
    pub vertical: bool,
    #[serde(flatten)]
    pub look: Look,
    pub tabs: Vec<Tab>,
    #[serde(deserialize_with = "compat::index")]
    pub tab: usize,
    #[serde(default, deserialize_with = "compat::some_known")]
    pub custom: Option<Vec<Field>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop: Option<String>,
}

impl Default for Fence {
    fn default() -> Self {
        Self {
            id: 0,
            title: String::new(),
            x: 100,
            y: 100,
            w: 360,
            h: 240,
            rolled: false,
            locked: false,
            stay_on_top: false,
            appbar: None,
            appbar_hide_title: false,
            appbar_compact: false,
            appbar_single_click: false,
            vertical: false,
            look: Look::default(),
            tabs: vec![],
            tab: 0,
            custom: None,
            group: None,
            desktop: None,
        }
    }
}

pub const TABS: usize = 64;

impl Fence {
    pub const MIN: (i32, i32) = (120, 80);

    pub fn hidden_title(&self) -> bool {
        self.appbar.is_some() && self.appbar_hide_title
    }

    pub fn compact_bar(&self) -> bool {
        self.appbar.is_some()
            && self.appbar_compact
            && self.tabs.get(self.tab.min(self.tabs.len().saturating_sub(1))).is_some_and(|t| t.note.is_none())
    }

    pub fn single_click(&self) -> bool {
        self.appbar.is_some() && self.appbar_single_click
    }

    pub fn bounded([x, y, w, h]: Rect) -> Rect {
        [x.clamp(-20_000, 20_000), y.clamp(-20_000, 20_000), w.clamp(Self::MIN.0, 10_000), h.clamp(Self::MIN.1, 10_000)]
    }

    pub fn add_tab(&mut self, tab: Tab) -> bool {
        if self.tabs.len() >= TABS {
            return false;
        }
        self.tabs.push(tab);
        self.tab = self.tabs.len() - 1;
        true
    }

    pub fn new(id: u64, title: &str, (x, y, w, h): (i32, i32, i32, i32), look: Look) -> Self {
        let view = Some(if look.list { Mode::List } else { Mode::Icons });
        let tabs = vec![Tab { id, title: title.into(), view, ..Tab::default() }];
        Self { id, x, y, w, h, look, tabs, custom: Some(vec![]), ..Self::default() }
    }

    pub fn active(&self) -> &Tab {
        &self.tabs[self.tab.min(self.tabs.len() - 1)]
    }

    pub fn mode(&self) -> Mode {
        self.active().mode(self.look.list)
    }

    pub fn mode_at(&self, dir: Option<&Path>) -> Mode {
        self.active().mode_at(dir, self.look.list)
    }

    pub fn auto_height(&self) -> bool {
        self.look.auto_height && (!self.vertical || self.mode() == Mode::Icons)
    }

    pub fn active_mut(&mut self) -> &mut Tab {
        let i = self.tab.min(self.tabs.len() - 1);
        &mut self.tabs[i]
    }

    pub(super) fn sanitized(mut self) -> Self {
        [self.x, self.y, self.w, self.h] = Self::bounded([self.x, self.y, self.w, self.h]);
        self.look = self.look.sanitized();
        if self.tabs.is_empty() {
            self.tabs.push(Tab { id: self.id, title: std::mem::take(&mut self.title), ..Tab::default() });
        }
        self.title.clear();
        for t in &mut self.tabs {
            t.title = clean(&t.title);
            t.kinds.dedup();
            t.columns = t.columns.take().map(columns::sanitized);
        }
        self.tab = self.tab.min(self.tabs.len() - 1);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appbar_edge_survives_serialization_and_unknown_edges_are_ignored() {
        let f = Fence { appbar: Some(AppBarEdge::Right), ..Fence::default() };
        let restored: Fence = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        assert_eq!(restored.appbar, Some(AppBarEdge::Right));
        let old: Fence = serde_json::from_str(r#"{"appbar":"Unknown"}"#).unwrap();
        assert_eq!(old.appbar, None);
    }

    #[test]
    fn appbar_options_persist_and_only_apply_to_docked_fences() {
        let mut f = Fence::new(1, "Quick", (0, 0, 300, 200), Look::default());
        f.appbar_hide_title = true;
        f.appbar_compact = true;
        f.appbar_single_click = true;
        assert!(!f.hidden_title() && !f.compact_bar() && !f.single_click());
        f.appbar = Some(AppBarEdge::Left);
        let mut restored: Fence = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        assert!(restored.hidden_title() && restored.compact_bar() && restored.single_click());
        restored.tabs.push(Tab { id: 2, note: Some("Note".into()), ..Tab::default() });
        restored.tab = 1;
        assert!(!restored.compact_bar() && restored.hidden_title());
        restored.appbar = None;
        assert!(!restored.hidden_title() && !restored.compact_bar() && !restored.single_click());
    }

    #[test]
    fn a_stale_active_tab_falls_back_to_the_last_one() {
        let mut f = Fence::new(1, "A", (0, 0, 300, 200), Look::default());
        f.tabs.push(Tab { id: 2, title: "B".into(), ..Tab::default() });
        f.tab = 7;
        assert_eq!(f.active().id, 2);
        f.active_mut().title = "Bis".into();
        assert_eq!((f.tabs[1].title.as_str(), f.tabs[0].title.as_str()), ("Bis", "A"));
        let f = f.sanitized();
        assert_eq!((f.tab, f.active().id), (1, 2));
        let g = Fence { id: 3, title: "Old\ttitle".into(), w: 5, h: 5, x: 99_999, ..Fence::default() }.sanitized();
        assert_eq!((g.tabs.len(), g.tabs[0].id, g.tabs[0].title.as_str(), g.title.as_str()), (1, 3, "Oldtitle", ""));
        assert_eq!((g.w, g.h, g.x), (Fence::MIN.0, Fence::MIN.1, 20_000));
        let t = &g.tabs[0];
        assert_eq!((t.mode(false), t.mode(true), t.columns()), (Mode::Icons, Mode::List, columns::defaults()));
        let t = Tab { view: Some(Mode::Details), columns: Some(vec![]), ..Tab::default() };
        assert_eq!((t.mode(true), t.columns()), (Mode::Details, vec![]));
        let mut t = Tab { view: Some(Mode::Icons), ..Tab::default() };
        t.set_view_at(Some(Path::new(r"C:\Docs")), Mode::Details);
        assert_eq!(t.mode_at(Some(Path::new(r"c:\docs")), false), Mode::Details);
        assert_eq!(t.mode_at(None, false), Mode::Icons);
        assert_eq!(t.mode_at(Some(Path::new(r"C:\Other")), false), Mode::Icons);
        let round: Tab = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(round.folder_views.get(r"c:\docs"), Some(&Mode::Details));
        t.set_slots_at(Some(Path::new(r"C:\Docs")), vec![Slot { name: "a.txt".into(), col: 2, row: 1 }]);
        assert_eq!(t.slots_at(Some(Path::new(r"c:\docs")))[0].col, 2);
        assert!(t.slots_at(None).is_empty());
        t.rename_slot_at(Some(Path::new(r"C:\Docs")), "a.txt", "b.txt");
        assert_eq!(t.slots_at(Some(Path::new(r"c:\docs")))[0].name, "b.txt");
        let json = r#"{"id":1,"view":"Gallery","columns":[{"col":"Size","w":90},{"col":"Rating","w":50},{"col":"Size","w":3}]}"#;
        let f: Fence = serde_json::from_str(&format!(r#"{{"id":1,"tabs":[{json}]}}"#)).unwrap();
        let t = &f.sanitized().tabs[0];
        assert_eq!((t.view, t.columns.clone()), (None, Some(vec![Column { col: columns::Col::Size, w: 90 }])));
    }

    #[test]
    fn auto_height_skips_side_bars_in_list_views() {
        let mut f = Fence::new(1, "A", (0, 0, 100, 100), Look::default());
        assert!(f.auto_height());
        f.vertical = true;
        assert!(f.auto_height());
        f.tabs[0].view = Some(Mode::Details);
        assert!(!f.auto_height());
        f.vertical = false;
        assert!(f.auto_height());
        f.look.auto_height = false;
        assert!(!f.auto_height());
    }

    #[test]
    fn tabs_stop_at_the_limit() {
        let mut f = Fence::new(1, "A", (0, 0, 300, 200), Look::default());
        for id in 2..=TABS as u64 {
            assert!(f.add_tab(Tab { id, ..Tab::default() }));
        }
        assert_eq!((f.tabs.len(), f.tab, f.active().id), (TABS, TABS - 1, TABS as u64));
        assert!(!f.add_tab(Tab { id: 999, ..Tab::default() }));
        assert_eq!((f.tabs.len(), f.tab), (TABS, TABS - 1));
    }

    #[test]
    fn odd_numbers_and_null_titles_do_not_reject_the_fence() {
        let json = r#"{"id":1,"x":3000000000,"y":-3000000000,"w":300.5,"h":"tall","tab":-2,"title":null,"tabs":[{"id":1,"title":null},{"id":2,"title":5}]}"#;
        let f: Fence = serde_json::from_str(json).unwrap();
        assert_eq!((f.x, f.y, f.w, f.h, f.tab, f.title.as_str()), (i32::MAX, i32::MIN, 301, 0, 0, ""));
        assert_eq!((f.tabs[0].title.as_str(), f.tabs[1].title.as_str()), ("", ""));
        let f = f.sanitized();
        assert_eq!((f.x, f.y, f.w, f.h), (20_000, -20_000, 301, Fence::MIN.1));
        let f: Fence = serde_json::from_str(r#"{"id":1,"tabs":[{"id":1}]}"#).unwrap();
        assert_eq!((f.x, f.y, f.w, f.h), (100, 100, 360, 240));
    }

    #[test]
    fn slot_reconcile_keeps_cell_across_create_then_rename() {
        let mut slots = vec![
            Slot { name: "a.txt".into(), col: 0, row: 0 },
            Slot { name: "New Text Document.txt".into(), col: 2, row: 1 },
        ];
        let before = ["a.txt", "New Text Document.txt"].map(String::from);
        let after = ["a.txt", "notes.txt"].map(String::from);
        assert!(Slot::reconcile(&mut slots, &before, &after));
        assert_eq!(slots.iter().find(|s| s.name == "notes.txt").map(|s| (s.col, s.row)), Some((2, 1)));
        assert!(slots.iter().all(|s| !s.name.eq_ignore_ascii_case("New Text Document.txt")));
        let cells = crate::domain::grid::place(3, &[Some((0, 0)), Some((2, 1))]);
        assert_eq!(cells, vec![(0, 0), (2, 1)]);
    }
}
