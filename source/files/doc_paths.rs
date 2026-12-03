//! The paths Android's documents and folders are kept under (`crate::android::docs` opens them):
//!
//! - `/android-doc/<link>/<name>`: a document (a video, a session file), named as the files app
//!   names it. Its folder, `/android-doc/<link>`, cannot be written to.
//! - `/android-tree/<link>`: a folder chosen to save to; `/android-tree/<link>/<name>` is the file
//!   `name` in it, there or not yet.
//!
//! `<link>` is the content:// link with `%` and `/` escaped. Only text: built on every system so
//! its tests run with the others.

use std::path::{Path, PathBuf};

const DOC: &str = "/android-doc/";
const TREE: &str = "/android-tree/";

pub(crate) enum Place {
    /// A picked document.
    Doc(String),
    /// A picked document's folder, which can't be written to or listed.
    DocFolder,
    /// A picked folder.
    Tree(String),
    /// The file named `.1` in the folder `.0`.
    Child(String, String),
}

fn encode(link: &str) -> String {
    link.replace('%', "%25").replace('/', "%2F")
}

fn decode(word: &str) -> String {
    word.replace("%2F", "/").replace("%25", "%")
}

/// The path of the document `link`, named `name`.
pub fn doc_path(link: &str, name: &str) -> PathBuf {
    let name = if name.is_empty() { "video.mp4".to_owned() } else { name.replace(['/', '\\', '\0'], "_") };
    PathBuf::from(format!("{DOC}{}/{name}", encode(link)))
}

/// The path of the folder `link`.
pub fn tree_path(link: &str) -> PathBuf {
    PathBuf::from(format!("{TREE}{}", encode(link)))
}

/// What `path` is, when it is one of these paths (a file's name follows `/`, or `\` where the
/// system joins names with it).
pub(crate) fn place(path: &Path) -> Option<Place> {
    let text = path.to_str()?;
    if let Some(rest) = text.strip_prefix(DOC) {
        return Some(match rest.split_once(['/', '\\']) {
            Some((link, _)) => Place::Doc(decode(link)),
            None => Place::DocFolder,
        });
    }
    let rest = text.strip_prefix(TREE)?;
    Some(match rest.split_once(['/', '\\']) {
        Some((link, name)) => Place::Child(decode(link), name.to_owned()),
        None => Place::Tree(decode(rest)),
    })
}

/// The type a new document named `name` is made with.
pub(crate) fn mime(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, x)| x.to_ascii_lowercase()).as_deref() {
        Some("mp4") => "video/mp4",
        Some("m4v") => "video/x-m4v",
        Some("mov") => "video/quicktime",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_become_paths_and_back() {
        let link = "content://com.android.externalstorage.documents/document/primary%3AMovies%2Fa.mp4";
        let p = doc_path(link, "a/b.mp4");
        assert_eq!(p.file_name().unwrap(), "a_b.mp4");
        assert!(matches!(place(&p), Some(Place::Doc(l)) if l == link));
        assert!(matches!(place(p.parent().unwrap()), Some(Place::DocFolder)));
        let tree = "content://com.android.externalstorage.documents/tree/primary%3AMovies";
        let t = tree_path(tree);
        assert!(matches!(place(&t), Some(Place::Tree(l)) if l == tree));
        assert!(matches!(place(&t.join("x-01.mp4")), Some(Place::Child(l, n)) if l == tree && n == "x-01.mp4"));
        assert_eq!(t.join("x-01.mp4").parent().unwrap(), t);
        assert!(place(Path::new("/data/user/0/levybytes.mp4snj/files")).is_none());
        assert_eq!(mime("A.MP4"), "video/mp4");
    }
}
