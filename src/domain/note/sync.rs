use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Binding {
    pub note_id: String,
    pub server: String,
    pub base: Option<Base>,
    pub paused: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub local: String,
    pub remote_hash: String,
}

#[derive(Debug, PartialEq)]
pub enum Plan {
    Equal,
    Push,
    Pull,
    Conflict,
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

pub fn plan(base: Option<&Base>, local: &str, remote: &str, hash: &str) -> Plan {
    if local == remote {
        return Plan::Equal;
    }
    let Some(base) = base else {
        return if super::Doc::parse(local).is_empty() { Plan::Pull } else { Plan::Conflict };
    };
    match (local != base.local, hash != base.remote_hash) {
        (true, false) => Plan::Push,
        (false, true) => Plan::Pull,
        (true, true) => Plan::Conflict,
        (false, false) => Plan::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_bindings_load_without_a_server_and_require_reconnection() {
        let binding: Binding = serde_json::from_str(r#"{"note_id":"abc","paused":false}"#).unwrap();
        assert!(binding.server.is_empty());
        assert_eq!(binding.note_id, "abc");
    }

    #[test]
    fn sync_never_guesses_when_both_sides_change() {
        let base = Base { local: "old".into(), remote_hash: "old-hash".into() };
        assert_eq!(plan(Some(&base), "new", "remote", "new-hash"), Plan::Conflict);
        assert_eq!(plan(Some(&base), "new", "old", "old-hash"), Plan::Push);
        assert_eq!(plan(Some(&base), "old", "remote", "new-hash"), Plan::Pull);
        assert_eq!(plan(Some(&base), "same", "same", "new-hash"), Plan::Equal);
        assert_eq!(plan(None, "", "remote", "hash"), Plan::Pull);
        assert_eq!(plan(None, "local", "remote", "hash"), Plan::Conflict);
        let keep_local = Base { local: "remote".into(), remote_hash: "current-hash".into() };
        assert_eq!(plan(Some(&keep_local), "local", "remote", "current-hash"), Plan::Push);
        assert_eq!(plan(Some(&keep_local), "local", "new remote", "new-hash"), Plan::Conflict);
        let keep_remote = Base { local: "local".into(), remote_hash: String::new() };
        assert_eq!(plan(Some(&keep_remote), "local", "remote", "current-hash"), Plan::Pull);
        assert_eq!(plan(Some(&keep_remote), "new local", "remote", "current-hash"), Plan::Conflict);
    }

    #[test]
    fn note_ids_cannot_change_the_destination_url() {
        assert!(valid_id("aB12_id"));
        for id in ["", "../other", "abc/content", "a?b", "https://other.invalid", "a\r\nAuthorization"] {
            assert!(!valid_id(id));
        }
    }
}
