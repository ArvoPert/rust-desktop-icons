use super::{credentials::Secret, format};
use crate::domain::note::{Doc, MAX, clean, sync::valid_id};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{io::Read, time::Duration};

const LIMIT: u64 = 2 << 20;

pub fn server_url(input: &str) -> Result<String, String> {
    let invalid = || "Enter a valid HTTPS server address, for example https://notes.example.com.".to_string();
    let input = input.trim();
    if input.len() > 512 || input.chars().any(|c| c.is_control() || c.is_whitespace() || c == '#' || c == '?') {
        return Err(invalid());
    }
    let uri: ureq::http::Uri = input.parse().map_err(|_| invalid())?;
    let authority = uri.authority().ok_or_else(invalid)?;
    if uri.scheme_str() != Some("https") || authority.host().is_empty() || authority.as_str().contains('@') || uri.query().is_some() {
        return Err(invalid());
    }
    let path = uri.path().trim_end_matches('/');
    if path
        .split('/')
        .filter(|s| !s.is_empty())
        .any(|s| s == "." || s == ".." || !s.bytes().all(|c| c.is_ascii_alphanumeric() || b"-._~".contains(&c)))
        || path.contains("//")
    {
        return Err(invalid());
    }
    Ok(format!("https://{}{path}", authority.as_str().to_ascii_lowercase()))
}

pub struct Remote {
    pub local: String,
    pub hash: String,
}

pub struct Client {
    agent: ureq::Agent,
    token: Secret,
    server: String,
}

#[derive(Deserialize)]
struct Note {
    #[serde(rename = "type")]
    kind: String,
    mime: String,
    #[serde(rename = "isProtected")]
    protected: bool,
}

impl Client {
    pub fn new(token: Secret, server: &str) -> Result<Self, String> {
        let server = format!("{}/etapi", server_url(server)?);
        let agent =
            ureq::Agent::config_builder().https_only(true).max_redirects(0).timeout_global(Some(Duration::from_secs(30))).build().into();
        Ok(Self { agent, token, server })
    }

    fn url(&self, id: &str, suffix: &str) -> Result<String, String> {
        if !valid_id(id) {
            return Err("Invalid Trilium note ID.".into());
        }
        Ok(format!("{}/notes/{id}{suffix}", self.server))
    }

    fn get(&self, id: &str, suffix: &str) -> Result<String, String> {
        let mut response = self.agent.get(self.url(id, suffix)?).header("Authorization", &self.token.0).call().map_err(error)?;
        let mut bytes = vec![];
        response
            .body_mut()
            .with_config()
            .limit(LIMIT)
            .reader()
            .read_to_end(&mut bytes)
            .map_err(|_| "Could not read Trilium response.".to_string())?;
        String::from_utf8(bytes).map_err(|_| "Trilium did not return UTF-8 text.".into())
    }

    pub fn load(&self, id: &str) -> Result<Remote, String> {
        let note: Note = serde_json::from_str(&self.get(id, "")?).map_err(|_| "Invalid Trilium note metadata.".to_string())?;
        if note.kind != "text" || note.mime != "text/html" || note.protected {
            return Err("Only unprotected Trilium text/html notes can be synchronized.".into());
        }
        let html = self.get(id, "/content")?;
        let doc = format::from_html(&html)?;
        let text = doc.text();
        if text.chars().count() > MAX {
            return Err(format!("Trilium note exceeds the editor limit of {MAX} characters. Nothing was imported."));
        }
        let local = clean(&text);
        if Doc::parse(&local) != doc {
            return Err("Trilium content cannot be represented without changes. Synchronization stopped.".into());
        }
        Ok(Remote { local, hash: hash(&html) })
    }

    pub fn push(&self, id: &str, local: &str, expected: &str, valid: impl Fn() -> bool) -> Result<Option<Remote>, String> {
        let html = format::to_html(&Doc::parse(local))?;
        if html.len() as u64 > LIMIT {
            return Err("Formatted note exceeds the synchronization size limit. Nothing was uploaded.".into());
        }
        if !valid() {
            return Ok(None);
        }
        self.agent.post(self.url(id, "/revision")?).header("Authorization", &self.token.0).send_empty().map_err(error)?;
        if self.load(id)?.hash != expected || !valid() {
            return Ok(None);
        }
        self.agent
            .put(self.url(id, "/content")?)
            .header("Authorization", &self.token.0)
            .header("Content-Type", "text/plain; charset=utf-8")
            .send(html.as_bytes())
            .map_err(error)?;
        let remote = self.load(id)?;
        if remote.local != local {
            return Err(
                "Trilium content changed during upload. A server revision was created; sync is paused to avoid overwriting changes.".into(),
            );
        }
        Ok(Some(remote))
    }
}

fn error(err: ureq::Error) -> String {
    match err {
        ureq::Error::StatusCode(code) => format!("Trilium returned HTTP {code}. Check ETAPI, the token, and the note ID."),
        _ => "Trilium connection failed. Check the network and HTTPS certificate, then resume synchronization.".into(),
    }
}

fn hash(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
