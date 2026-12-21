//! Exact DataHub directory metadata under the existing restricted source declaration.
use super::super::SPEC;
use biodata::{StudyBlobSha, StudyFile, StudyFileKind, StudyId, Text};
use biomcp_fetch::Input;
use biomcp_fetch::{BadReply, Freshness, Leg, Reply, RequestError};
use serde::Deserialize;
use std::collections::BTreeSet;
/// Complete source directory and its acquisition metadata, without file contents.
#[derive(Debug)]
pub struct Directory {
    /// Native ordered references, absent when GitHub reports a missing directory.
    pub window: Option<crate::NativeWindow<StudyFile>>,
    /// Publisher LICENSE link, discovered across the whole directory.
    pub license_notice: Option<Text>,
    /// Original response acquisition time.
    pub acquired: Option<u64>,
}
#[derive(Deserialize)]
struct Entry {
    name: Text,
    path: Text,
    html_url: Text,
    download_url: Option<Text>,
    sha: StudyBlobSha,
    size: u64,
    #[serde(rename = "type")]
    kind: StudyFileKind,
}
/// Repository root row, read only to confirm the studies folder exists.
#[derive(Deserialize)]
struct RootEntry {
    name: Box<str>,
    path: Box<str>,
    #[serde(rename = "type")]
    kind: Box<str>,
}
trait Listed {
    fn path(&self) -> &str;
}
impl Listed for Entry {
    fn path(&self) -> &str {
        self.path.as_str()
    }
}
impl Listed for RootEntry {
    fn path(&self) -> &str {
        &self.path
    }
}

/// One GitHub Contents reply: a directory listing or GitHub's missing-path reply.
#[derive(Deserialize)]
#[serde(untagged)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
enum Contents<T> {
    Directory(Vec<T>),
    Missing(MissingDirectory),
}

#[derive(Deserialize)]
struct MissingDirectory {
    message: Box<str>,
    documentation_url: Box<str>,
    status: Box<str>,
}

impl<T: serde::de::DeserializeOwned + Listed> Reply for Contents<T> {
    fn check(&self) -> Result<(), BadReply> {
        match self {
            Self::Directory(entries) => {
                let mut paths = BTreeSet::new();
                entries
                    .iter()
                    .all(|r| paths.insert(r.path()))
                    .then_some(())
                    .ok_or(BadReply)
            }
            Self::Missing(_) => Ok(()),
        }
    }

    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        match (self, status) {
            (Self::Directory(_), 200..=299) => Ok(()),
            (Self::Missing(reply), 404)
                if reply.message.as_ref() == "Not Found"
                    && reply.status.as_ref() == "404"
                    && reply.documentation_url.as_ref()
                        == "https://docs.github.com/rest/repos/contents#get-repository-content" =>
            {
                Ok(())
            }
            _ => Err(BadReply),
        }
    }
}
impl Entry {
    fn matches(&self, id: &StudyId) -> bool {
        let path = format!("public/{id}/{}", self.name);
        self.path.as_str() == path
            && !self.name.as_str().contains('/')
            && !matches!(self.name.as_str(), "." | "..")
            && self.html_url.as_str()
                == format!(
                    "https://github.com/cBioPortal/datahub/{}/master/{path}",
                    match self.kind {
                        StudyFileKind::File => "blob",
                        StudyFileKind::Directory => "tree",
                    }
                )
            && self.download_url.as_ref().is_none_or(|url| {
                url.as_str()
                    == format!("https://raw.githubusercontent.com/cBioPortal/datahub/master/{path}")
            })
    }
    fn mapped(self) -> StudyFile {
        {
            let mut record = StudyFile::new(
                self.name,
                self.path,
                self.html_url,
                self.sha,
                self.size,
                self.kind,
            );
            record.download_url = self.download_url;
            record
        }
    }
}
/// Read only one exact contents directory. No entry download URL is requested.
pub fn files(
    leg: &Leg<'_>,
    id: &StudyId,
    offset: u32,
    limit: u32,
) -> Result<Directory, RequestError> {
    let url = format!(
        "{}/repos/cBioPortal/datahub/contents/public/{id}",
        super::super::GITHUB_ORIGIN
    );
    let endpoint = SPEC
        .download(&url)?
        .fresh(Freshness::Days(1))
        .bytes(100_000)
        .json_absence();
    let received = leg.call(
        &endpoint,
        Input::Params(&[]),
        biomcp_fetch::Read::<Contents<Entry>>::json().check(&|reply| match reply {
            Contents::Directory(entries) if !entries.iter().all(|v| v.matches(id)) => Err(BadReply),
            _ => Ok(()),
        }),
    )?;
    let Contents::Directory(reply) = received.value else {
        studies_folder(leg)?;
        return Ok(Directory {
            window: None,
            license_notice: None,
            acquired: None,
        });
    };
    let license_notice = reply
        .iter()
        .find(|r| r.name.as_str() == "LICENSE" && r.kind == StudyFileKind::File)
        .map(|r| r.html_url.clone());
    Ok(Directory {
        window: Some(crate::NativeWindow::local(
            reply.into_iter().map(|row| Some(row.mapped())).collect(),
            offset,
            limit,
        )),
        license_notice,
        acquired: received
            .meta
            .fetched
            .map(u64::try_from)
            .transpose()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cbioportal, None))?,
    })
}

/// GitHub gives one missing-path reply for a missing study, repository or studies folder.
/// A study is absent only while the repository root still lists the studies folder.
fn studies_folder(leg: &Leg<'_>) -> Result<(), RequestError> {
    let url = format!(
        "{}/repos/cBioPortal/datahub/contents/",
        super::super::GITHUB_ORIGIN
    );
    let endpoint = SPEC
        .download(&url)?
        .fresh(Freshness::Days(1))
        .bytes(100_000)
        .json_absence();
    let root = leg.call(
        &endpoint,
        Input::Params(&[]),
        biomcp_fetch::Read::<Contents<RootEntry>>::json().check(&|reply| match reply {
            Contents::Directory(entries)
                if !entries
                    .iter()
                    .any(|e| &*e.name == "public" && &*e.path == "public" && &*e.kind == "dir") =>
            {
                Err(BadReply)
            }
            _ => Ok(()),
        }),
    )?;
    match root.value {
        Contents::Directory(_) => Ok(()),
        Contents::Missing(_) => Err(biomcp_fetch::bad_reply(
            biomcp_types::Source::Cbioportal,
            Some(404),
        )),
    }
}
