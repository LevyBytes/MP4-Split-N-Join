//! The documents and folders Android's document picker gives, as paths the program can keep,
//! show and join names onto, though no program can open them as files:
//!
//! - `/android-doc/<link>/<name>`: a document (a video, a session file), named as the files app
//!   names it. Its folder, `/android-doc/<link>`, cannot be written to.
//! - `/android-tree/<link>`: a folder chosen to save to; `/android-tree/<link>/<name>` is the file
//!   `name` in it, there or not yet.
//!
//! `<link>` is the content:// link with `%` and `/` escaped. The app keeps its right to each link
//! after the picker (MainActivity takes it for good), so these paths still open in a later run, as
//! a session or the recent list asks. A link an agent's app shares becomes the same ([`from_link`]),
//! for as long as that app's grant lasts.

use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::os::fd::FromRawFd;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use super::jvm;
use crate::files::doc_paths::{Place, mime, place};
pub use crate::files::doc_paths::{doc_path, tree_path};

/// How long an answer about a document being there is kept: the window asks every frame whether
/// the parts it would write are there, and each question is a query to Android's provider.
const FRESH: Duration = Duration::from_secs(2);

type Answers = Mutex<HashMap<String, (Option<String>, Instant)>>;

/// The document each folder link and name was found to be (none: not there), and when.
static CHILDREN: LazyLock<Answers> = LazyLock::new(Answers::default);
/// Whether each document link was found there (`Some` with the link), and when.
static THERE: LazyLock<Answers> = LazyLock::new(Answers::default);
/// Each folder's name, which does not change while the app runs.
static NAMES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

/// The path for a content:// link an agent's app shared: a folder's, or a document's under the name
/// Android gives it, or, for a file not written yet, the link's last part when that is a plain name.
pub fn from_link(link: &str) -> std::path::PathBuf {
    if jvm::is_tree(link) {
        return tree_path(link);
    }
    let mut name = jvm::name(link);
    if name.is_empty()
        && let Some(last) = link.rsplit('/').next().filter(|s| s.contains('.') && !s.contains('%'))
    {
        name = last.to_owned();
    }
    doc_path(link, &name)
}

fn remembered(answers: &Answers, key: &str, ask: impl FnOnce() -> Option<String>) -> Option<String> {
    if let Some((answer, at)) = answers.lock().ok().and_then(|a| a.get(key).cloned())
        && at.elapsed() < FRESH
    {
        return answer;
    }
    let answer = ask();
    if let Ok(mut a) = answers.lock() {
        a.insert(key.to_owned(), (answer.clone(), Instant::now()));
    }
    answer
}

fn child(tree: &str, name: &str) -> Option<String> {
    remembered(&CHILDREN, &format!("{tree}\n{name}"), || jvm::child(tree, name))
}

/// What is remembered about documents, forgotten after the app made or deleted one.
fn forget() {
    for answers in [&*CHILDREN, &*THERE] {
        if let Ok(mut a) = answers.lock() {
            a.clear();
        }
    }
}

fn tree_name(tree: &str) -> String {
    if let Some(name) = NAMES.lock().ok().and_then(|n| n.get(tree).cloned()) {
        return name;
    }
    let name = jvm::tree_name(tree).unwrap_or_default();
    if let Ok(mut n) = NAMES.lock() {
        n.insert(tree.to_owned(), name.clone());
    }
    name
}

pub fn is_doc(path: &Path) -> bool {
    place(path).is_some()
}

/// The folder link of `path`, a picked folder or a file in one.
pub fn tree_of(path: &Path) -> Option<String> {
    match place(path)? {
        Place::Tree(tree) | Place::Child(tree, _) => Some(tree),
        Place::Doc(_) | Place::DocFolder => None,
    }
}

fn fd(link: &str, mode: &str) -> io::Result<File> {
    let fd = jvm::open_fd(link, mode).map_err(io::Error::other)?;
    // SAFETY: MainActivity.openFd detached a new descriptor for this call and gives it up
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn not_found(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("{} is not there", shown(path).unwrap_or_default()))
}

pub fn open(path: &Path) -> Option<io::Result<File>> {
    Some(match place(path)? {
        Place::Doc(link) => fd(&link, "r"),
        Place::Child(tree, name) => child(&tree, &name).map_or_else(|| Err(not_found(path)), |doc| fd(&doc, "r")),
        Place::Tree(_) | Place::DocFolder => Err(io::Error::other(format!("{} is a folder", shown(path).unwrap_or_default()))),
    })
}

/// The file at `path`, made in its folder when it is not there yet, emptied when it is.
pub fn create(path: &Path) -> Option<io::Result<File>> {
    Some(match place(path)? {
        Place::Doc(link) => fd(&link, "rwt"),
        Place::Child(tree, name) => {
            let made = match child(&tree, &name) {
                Some(doc) => fd(&doc, "rwt"),
                None => jvm::create_child(&tree, &name, mime(&name)).map_err(io::Error::other).and_then(|doc| fd(&doc, "rw")),
            };
            forget();
            made
        }
        Place::Tree(_) | Place::DocFolder => Err(io::Error::other(format!("{} is a folder", shown(path).unwrap_or_default()))),
    })
}

pub fn remove(path: &Path) -> Option<io::Result<()>> {
    let place = place(path)?;
    forget();
    Some(match place {
        Place::Doc(link) => jvm::delete(&link).map_err(io::Error::other),
        Place::Child(tree, name) => match child(&tree, &name) {
            Some(doc) => jvm::delete(&doc).map_err(io::Error::other),
            None => Err(not_found(path)),
        },
        Place::Tree(_) | Place::DocFolder => Err(io::Error::other(format!("{} is a folder", shown(path).unwrap_or_default()))),
    })
}

/// Whether the file at `path` is there (false for a folder).
pub fn exists(path: &Path) -> Option<bool> {
    Some(match place(path)? {
        Place::Doc(link) => remembered(&THERE, &link, || jvm::exists(&link).then(|| link.clone())).is_some(),
        Place::Child(tree, name) => child(&tree, &name).is_some(),
        Place::Tree(_) | Place::DocFolder => false,
    })
}

/// Whether `a` and `b` are one document: the same provider's id for both.
pub fn same(a: &Path, b: &Path) -> bool {
    let id = |p: &Path| match place(p)? {
        Place::Doc(link) => jvm::document_id(&link),
        Place::Child(tree, name) => child(&tree, &name).and_then(|doc| jvm::document_id(&doc)),
        Place::Tree(_) | Place::DocFolder => None,
    };
    a == b || id(a).is_some_and(|x| Some(x) == id(b))
}

/// What people are shown for `path`: a document's name, a folder's name, or the folder's and the
/// file's.
pub fn shown(path: &Path) -> Option<String> {
    Some(match place(path)? {
        Place::Doc(_) => path.file_name()?.to_string_lossy().into_owned(),
        Place::DocFolder => String::new(),
        Place::Tree(tree) => tree_name(&tree),
        Place::Child(tree, name) => format!("{}/{name}", tree_name(&tree)),
    })
}
