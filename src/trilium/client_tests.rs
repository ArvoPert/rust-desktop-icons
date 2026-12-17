use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
    time::Instant,
};

struct Request {
    method: String,
    path: String,
    headers: String,
    body: String,
}

fn request(stream: &mut TcpStream) -> Request {
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut headers = String::new();
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line == "\r\n" || line.is_empty() {
            break;
        }
        if let Some(size) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = size.trim().parse::<usize>().unwrap();
        }
        headers.push_str(&line.to_ascii_lowercase());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let mut parts = first.split_whitespace();
    Request { method: parts.next().unwrap().into(), path: parts.next().unwrap().into(), headers, body: String::from_utf8(body).unwrap() }
}

fn server(count: usize, mut respond: impl FnMut(&Request) -> (u16, String) + Send + 'static) -> (Client, JoinHandle<Vec<Request>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(15);
        let mut requests = vec![];
        while requests.len() < count && Instant::now() < end {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let request = request(&mut stream);
                    let (code, body) = respond(&request);
                    write!(stream, "HTTP/1.1 {code} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    requests.push(request);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(5)),
                Err(e) => panic!("{e}"),
            }
        }
        assert_eq!(requests.len(), count);
        requests
    });
    let client = Client {
        agent: ureq::Agent::config_builder().max_redirects(0).timeout_global(Some(Duration::from_secs(3))).build().into(),
        token: Secret("test-token".into()),
        server: format!("http://{address}/etapi"),
    };
    (client, handle)
}

const META: &str = r#"{"type":"text","mime":"text/html","isProtected":false}"#;

#[test]
#[ignore = "requires an explicitly selected Trilium note and a token in Windows Credential Manager"]
fn configured_trilium_note_can_be_read() {
    let id = std::env::var("RDI_TRILIUM_TEST_NOTE").expect("Set RDI_TRILIUM_TEST_NOTE to the note ID to read.");
    let server = server_url(&std::env::var("RDI_TRILIUM_TEST_SERVER").expect("Set RDI_TRILIUM_TEST_SERVER.")).unwrap();
    let client = Client::new(super::super::credentials::load(&server).expect("No configured ETAPI token."), &server).unwrap();
    client.load(&id).unwrap_or_else(|e| panic!("Import failed: {e}"));
}

#[test]
#[ignore = "WRITES a temporary test paragraph to the explicitly selected note, then restores its original HTML"]
fn configured_trilium_note_round_trip() {
    let id = std::env::var("RDI_TRILIUM_TEST_NOTE").expect("Set RDI_TRILIUM_TEST_NOTE to the note ID to test.");
    let server = server_url(&std::env::var("RDI_TRILIUM_TEST_SERVER").expect("Set RDI_TRILIUM_TEST_SERVER.")).unwrap();
    let client = Client::new(super::super::credentials::load(&server).expect("No configured ETAPI token."), &server).unwrap();
    let original = client.get(&id, "/content").unwrap();
    let before = client.load(&id).unwrap();
    assert_eq!(before.hash, hash(&original), "The note changed before the test started.");
    let local = clean(&Doc::parse(&format!("{}\nDesktop synchronization test.", before.local)).text());
    let uploaded_hash = hash(&format::to_html(&Doc::parse(&local)).unwrap());
    let result = client.push(&id, &local, &before.hash, || true);
    let latest = client.get(&id, "/content").expect("Read failed; check the Trilium revision before restoring manually.");
    if latest != original {
        assert_eq!(
            hash(&latest),
            uploaded_hash,
            "Another edit occurred; refusing to overwrite it. Original content is in Trilium revisions."
        );
        client.agent.post(client.url(&id, "/revision").unwrap()).header("Authorization", &client.token.0).send_empty().unwrap();
        assert_eq!(client.get(&id, "/content").unwrap(), latest, "Another edit occurred before restoration; leaving it untouched.");
        client
            .agent
            .put(client.url(&id, "/content").unwrap())
            .header("Authorization", &client.token.0)
            .header("Content-Type", "text/plain; charset=utf-8")
            .send(original.as_bytes())
            .unwrap();
        assert_eq!(client.get(&id, "/content").unwrap(), original, "Restoring the original HTML failed.");
    }
    let uploaded = result.expect("Upload failed; original content was restored.").expect("The note changed before upload.");
    assert_eq!(uploaded.local, local);
    assert_eq!(client.load(&id).unwrap().local, before.local);
}

#[test]
fn server_address_requires_https_and_rejects_ambiguous_destinations() {
    assert_eq!(server_url(" https://NOTES.example.com/ ").unwrap(), "https://notes.example.com");
    assert_eq!(server_url("https://notes.example.com:8443/trilium/").unwrap(), "https://notes.example.com:8443/trilium");
    for bad in [
        "",
        "http://notes.example.com",
        "https://user@notes.example.com",
        "https://notes.example.com/?q=x",
        "https://notes.example.com/#fragment",
        "https://notes.example.com/a/../b",
        "https://notes.example.com/%2e%2e",
        "https://notes.example.com/a//b",
        "https://notes.example.com/\r\nHeader:bad",
    ] {
        assert!(server_url(bad).is_err(), "accepted {bad:?}");
    }
}

#[test]
fn etapi_upload_uses_text_plain_and_preserves_a_revision_first() {
    let old = "<p>old</p>".to_string();
    let expected = hash(&old);
    let mut content = old;
    let (client, handle) = server(6, move |r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/etapi/notes/abc/revision") => (204, String::new()),
        ("GET", "/etapi/notes/abc") => (200, META.into()),
        ("GET", "/etapi/notes/abc/content") => (200, content.clone()),
        ("PUT", "/etapi/notes/abc/content") => {
            content = r.body.clone();
            (204, String::new())
        }
        _ => panic!("Unexpected ETAPI request"),
    });
    let result = client.push("abc", "new", &expected, || true).unwrap().unwrap();
    assert_eq!(result.local, "new");
    let requests = handle.join().unwrap();
    assert_eq!(requests[0].method, "POST");
    let put = requests.iter().find(|r| r.method == "PUT").unwrap();
    assert!(put.headers.contains("content-type: text/plain; charset=utf-8"));
    assert!(requests.iter().all(|r| r.headers.contains("authorization: test-token")));
}

#[test]
fn concurrent_remote_edit_blocks_the_upload() {
    let (client, handle) = server(3, |r| match r.method.as_str() {
        "POST" => (204, String::new()),
        _ if r.path.ends_with("/content") => (200, "<p>changed remotely</p>".into()),
        _ => (200, META.into()),
    });
    assert!(client.push("abc", "local", &hash("<p>old</p>"), || true).unwrap().is_none());
    assert!(handle.join().unwrap().iter().all(|r| r.method != "PUT"));
}

#[test]
fn disconnecting_while_reading_remote_content_prevents_the_write() {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let active = Arc::new(AtomicBool::new(true));
    let connected = active.clone();
    let (client, handle) = server(3, move |r| match r.method.as_str() {
        "POST" => {
            connected.store(false, Ordering::Release);
            (204, String::new())
        }
        _ if r.path.ends_with("/content") => (200, "<p>old</p>".into()),
        _ => (200, META.into()),
    });
    assert!(client.push("abc", "local", &hash("<p>old</p>"), || active.load(Ordering::Acquire)).unwrap().is_none());
    assert!(handle.join().unwrap().iter().all(|r| r.method != "PUT"));
}

#[test]
fn authentication_failure_is_explicit_and_never_redirects_credentials() {
    let (client, handle) = server(1, |_| (401, String::new()));
    assert!(client.load("abc").err().unwrap().contains("401"));
    handle.join().unwrap();
    let (client, handle) = server(1, |_| (302, String::new()));
    assert!(client.load("abc").is_err());
    handle.join().unwrap();
}

#[test]
fn unsupported_remote_content_is_not_silently_imported() {
    let (client, handle) =
        server(2, |r| (200, if r.path.ends_with("/content") { "<table><tr><td>Keep me</td></tr></table>".into() } else { META.into() }));
    assert!(client.load("abc").is_err());
    handle.join().unwrap();
}
