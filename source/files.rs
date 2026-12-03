//! The program's own file access, which every video, part and session file goes through: plain
//! files on Windows and Linux; on Android also the documents and folders Android's document picker
//! gives, which have no path a program can open, behind paths of their own ([`crate::android`]).
//! On Windows and Linux each function is the `std::fs` call it names.

use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::Arc;

use filmcraft_media::reader::ByteReader;

#[cfg(any(target_os = "android", test))]
pub(crate) mod doc_paths;

/// `path` opened to read.
pub fn open(path: &Path) -> io::Result<File> {
    #[cfg(target_os = "android")]
    if let Some(file) = crate::android::docs::open(path) {
        return file;
    }
    File::open(path)
}

/// `path` made, or emptied when it is there, to write and read back.
pub fn create(path: &Path) -> io::Result<File> {
    #[cfg(target_os = "android")]
    if let Some(file) = crate::android::docs::create(path) {
        return file;
    }
    std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path)
}

pub fn remove(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "android")]
    if let Some(done) = crate::android::docs::remove(path) {
        return done;
    }
    std::fs::remove_file(path)
}

pub fn exists(path: &Path) -> bool {
    #[cfg(target_os = "android")]
    if let Some(there) = crate::android::docs::exists(path) {
        return there;
    }
    path.exists()
}

pub fn is_file(path: &Path) -> bool {
    #[cfg(target_os = "android")]
    if let Some(there) = crate::android::docs::exists(path) {
        return there;
    }
    path.is_file()
}

/// The length of the file at `path`, in bytes.
pub fn len(path: &Path) -> io::Result<u64> {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(path) {
        return open(path)?.metadata().map(|m| m.len());
    }
    std::fs::metadata(path).map(|m| m.len())
}

pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(path) {
        let mut bytes = Vec::new();
        io::Read::read_to_end(&mut open(path)?, &mut bytes)?;
        return Ok(bytes);
    }
    std::fs::read(path)
}

/// The folder `path` and the folders it is in, made when missing (a picked Android folder is
/// there already).
pub fn create_dir_all(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(path) {
        return Ok(());
    }
    std::fs::create_dir_all(path)
}

/// Whether `a` and `b` are one file (as far as can be told).
pub fn same(a: &Path, b: &Path) -> bool {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(a) || crate::android::docs::is_doc(b) {
        return crate::android::docs::same(a, b);
    }
    std::fs::canonicalize(a).ok().zip(std::fs::canonicalize(b).ok()).is_some_and(|(x, y)| x == y) || a == b
}

/// Write `bytes` to `path` whole or not at all ([`crate::settings::write_whole`]); an Android
/// document, which cannot be renamed into place, is written over directly.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(path) {
        let written = create(path).and_then(|mut f| io::Write::write_all(&mut f, bytes));
        return written.map_err(|e| format!("{}: {e}", shown(path)));
    }
    crate::settings::write_whole(path, bytes)
}

/// A reader of the file at `path` for FilmCraft, reading only the ranges asked for.
pub fn reader(path: &Path) -> io::Result<Arc<dyn ByteReader>> {
    #[cfg(target_os = "android")]
    if crate::android::docs::is_doc(path) {
        let file = open(path)?;
        let len = file.metadata()?.len();
        return Ok(Arc::new(FileAt { file, len }));
    }
    Ok(Arc::new(filmcraft_media::reader::FileReader::open(path)?))
}

/// Whether files can be made in the folder `dir`: any folder on Windows and Linux; on Android, a
/// folder picked whole in Android's file picker, not the place of one picked document.
#[cfg_attr(not(target_os = "android"), allow(unused_variables))]
pub fn can_hold(dir: &Path) -> bool {
    #[cfg(target_os = "android")]
    if let Some(place) = doc_paths::place(dir) {
        return matches!(place, doc_paths::Place::Tree(_));
    }
    true
}

/// How `path` is shown to people: the path itself, or an Android document's or folder's name.
pub fn shown(path: &Path) -> String {
    #[cfg(target_os = "android")]
    if let Some(name) = crate::android::docs::shown(path) {
        return name;
    }
    path.display().to_string()
}

/// An open file read in place, by position, so threads reading different parts share no cursor.
#[cfg(target_os = "android")]
struct FileAt {
    file: File,
    len: u64,
}

#[cfg(target_os = "android")]
impl ByteReader for FileAt {
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        std::os::unix::fs::FileExt::read_exact_at(&self.file, buf, offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_files_are_written_read_and_removed() {
        let dir = std::env::temp_dir().join(format!("mp4splitnjoin-files-{}", std::process::id()));
        create_dir_all(&dir).unwrap();
        let path = dir.join("a.bin");
        io::Write::write_all(&mut create(&path).unwrap(), b"abc").unwrap();
        assert!(exists(&path) && is_file(&path) && !is_file(&dir));
        assert_eq!(len(&path).unwrap(), 3);
        assert_eq!(read(&path).unwrap(), b"abc");
        let r = reader(&path).unwrap();
        let mut two = [0u8; 2];
        r.read_at(1, &mut two).unwrap();
        assert_eq!(&two, b"bc");
        assert!(same(&path, &dir.join(".").join("a.bin")));
        assert_eq!(shown(&path), path.display().to_string());
        remove(&path).unwrap();
        assert!(!exists(&path));
        std::fs::remove_dir(&dir).unwrap();
    }
}
