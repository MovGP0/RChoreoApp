use std::cell::RefCell;
use std::io;
use std::path::Path;
use std::sync::mpsc;

use super::actions::ChoreoMainAction;
use super::files::Document;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as platform;
#[cfg(target_arch = "wasm32")]
pub(super) use web::object_url;
#[cfg(not(target_arch = "wasm32"))]
mod mobile;
#[cfg(not(target_arch = "wasm32"))]
use mobile as platform;
#[cfg(target_os = "android")]
pub(super) use mobile::cache_dir;

pub(super) enum ResultEvent {
    Opened(Document, platform::Handle),
    Saved(String, platform::Handle),
    Error(String),
}

#[derive(Clone)]
struct Reply {
    failure_key: &'static str,
    exporting: bool,
    tx: mpsc::Sender<ResultEvent>,
    ctx: egui::Context,
}

impl Reply {
    fn send(&self, event: ResultEvent) {
        let event = match event {
            // Exporting a ZIP copy leaves the current document and its write handle in place.
            ResultEvent::Saved(..) if self.exporting => return,
            ResultEvent::Error(detail) => {
                log::warn!("{}: {detail}", self.failure_key);
                ResultEvent::Error(crate::i18n::t(crate::i18n::locale(), self.failure_key))
            }
            other => other,
        };
        let _ = self.tx.send(event);
        self.ctx.request_repaint();
    }
}

pub(super) struct Dialogs {
    pub receiver: mpsc::Receiver<ResultEvent>,
    sender: mpsc::Sender<ResultEvent>,
    pub target: RefCell<Option<platform::Handle>>,
    pub context: RefCell<egui::Context>,
}

impl Default for Dialogs {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            sender,
            receiver,
            target: Default::default(),
            context: Default::default(),
        }
    }
}

impl Dialogs {
    fn reply(&self, failure_key: &'static str) -> Reply {
        Reply {
            failure_key,
            exporting: false,
            tx: self.sender.clone(),
            ctx: self.context.borrow().clone(),
        }
    }

    pub(super) fn pick(&self, action: &ChoreoMainAction) -> bool {
        let ext = match action {
            ChoreoMainAction::RequestOpenChoreo(r)
                if r.contents.is_empty() && r.file_path.is_none() =>
            {
                "choreo"
            }
            ChoreoMainAction::RequestOpenArchive => "zip",
            ChoreoMainAction::RequestOpenAudio(r) if r.file_path.is_empty() => "mp3",
            ChoreoMainAction::RequestOpenImage { file_path } if file_path.is_empty() => "svg",
            _ => return false,
        };
        platform::pick(ext, self.reply("FileOpenFailed"));
        true
    }

    pub(super) fn save(&self, path: &Path, data: Vec<u8>, current: bool) -> io::Result<()> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(io::ErrorKind::InvalidInput)?
            .to_owned();
        let handle = if current {
            self.target.borrow().clone()
        } else {
            None
        };
        let mut reply = self.reply("FileSaveFailed");
        reply.exporting = !current && super::archive::extension(&name, "zip");
        platform::save(name, data, handle, reply)
    }
}
