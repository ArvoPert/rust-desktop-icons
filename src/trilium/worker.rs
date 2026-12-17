use super::{
    client::{Client, Remote},
    credentials,
};
use crate::domain::note::sync::{self, Base, Binding, Plan};

pub struct Job {
    pub tab: u64,
    pub binding: Binding,
    pub local: String,
    pub editing: bool,
    pub epoch: u64,
}

pub enum Outcome {
    Ready { base: Base, pull: Option<String> },
    Conflict(Remote),
    Deferred,
}

pub struct Reply {
    pub job: Job,
    pub outcome: Result<Outcome, String>,
}

pub fn run(jobs: Vec<Job>) -> Vec<Reply> {
    jobs.into_iter()
        .map(|job| {
            let outcome = super::client::server_url(&job.binding.server)
                .map_err(|_| "Server address missing or invalid. Use Trilium: connect again to set the address.".to_string())
                .and_then(|server| credentials::load(&server).and_then(|token| Client::new(token, &server)))
                .and_then(|client| sync(&client, &job));
            Reply { job, outcome }
        })
        .collect()
}

fn sync(client: &Client, job: &Job) -> Result<Outcome, String> {
    if job.epoch != super::epoch() {
        return Ok(Outcome::Deferred);
    }
    let remote = client.load(&job.binding.note_id)?;
    let ready = |remote: Remote, pull| Outcome::Ready {
        base: Base { local: if pull { remote.local.clone() } else { job.local.clone() }, remote_hash: remote.hash },
        pull: pull.then_some(remote.local),
    };
    match sync::plan(job.binding.base.as_ref(), &job.local, &remote.local, &remote.hash) {
        Plan::Equal => Ok(ready(remote, false)),
        Plan::Pull if job.editing => Ok(Outcome::Deferred),
        Plan::Pull => Ok(ready(remote, true)),
        Plan::Conflict => Ok(Outcome::Conflict(remote)),
        Plan::Push => match client.push(&job.binding.note_id, &job.local, &remote.hash, || job.epoch == super::epoch())? {
            Some(remote) => Ok(ready(remote, false)),
            None if job.epoch != super::epoch() => Ok(Outcome::Deferred),
            None => Ok(Outcome::Conflict(client.load(&job.binding.note_id)?)),
        },
    }
}
