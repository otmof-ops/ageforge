//! How the game writes into a world's folder.
//!
//! A world's folder may have come from anywhere: copied from another machine, unpacked from an archive, handed on by
//! another player. So nothing in it is written *through*. Had `summary.md` been a link to a file elsewhere, writing
//! the book would have written over that file, and the chronicle, which carries names the record gives, would have
//! been added to whatever its name led to.
//!
//! - A whole file (`write`, or `begin` and `land`) is written new beside its name and moved over it. A link under the
//!   name is replaced as the link it is, what it led to is never touched, and a write that is cut short leaves the old
//!   file whole.
//! - A file that grows (`append`: the chronicle, a seat's journal and log) is opened only where its name is the file
//!   itself.
//! - A folder the world writes into (`folder`: its maps, its seats' files) is never a link to a folder elsewhere.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// True when something is at `path` and it is a link to somewhere else. A world never reads its land through one,
/// writes through one or clears what one leads to: where it leads is not the world's.
pub fn is_link(path: &Path) -> bool { fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) }

fn refused(path: &Path) -> io::Error {
    io::Error::other(format!("{} is a link to somewhere else, and the world does not write through one", path.display()))
}

/// The name a file's next contents are written under before they are moved over it (`begin`).
pub fn beside(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

/// A new, empty file beside `path` for its next contents, with the name it has until `land` moves it over `path`.
/// Whatever lay under that name was a write cut short, or was put there: it goes first, and a link goes as the link
/// it is. The file is made only where nothing is (`create_new`), so it is never one a link led to.
pub fn begin(path: &Path) -> io::Result<(File, PathBuf)> {
    let tmp = beside(path);
    match fs::remove_file(&tmp) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    Ok((file, tmp))
}

/// Move what `begin` made over the file it was written for. A link under that name is replaced, not followed.
pub fn land(tmp: &Path, path: &Path) -> io::Result<()> {
    fs::rename(tmp, path).inspect_err(|_| { let _ = fs::remove_file(tmp); })
}

/// Write `bytes` as the whole of the file at `path`: written new beside it and moved over it.
pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    let (mut file, tmp) = begin(path)?;
    if let Err(e) = file.write_all(bytes.as_ref()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    drop(file);
    land(&tmp, path)
}

/// Open the file at `path` to add to its end, making it if it is not there. Refused when the name is a link. On Unix
/// the file that was opened is then checked to be the one the name itself is, so a link put under the name between
/// the look and the opening is refused as well, before anything is written.
pub fn append(path: &Path) -> io::Result<File> {
    if is_link(path) { return Err(refused(path)); }
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let (opened, named) = (file.metadata()?, fs::symlink_metadata(path)?);
        if named.file_type().is_symlink() || opened.dev() != named.dev() || opened.ino() != named.ino() { return Err(refused(path)); }
    }
    Ok(file)
}

/// Make the folder at `path` if it is not there. Refused when the name is a link to a folder elsewhere.
pub fn folder(path: &Path) -> io::Result<()> {
    if is_link(path) { return Err(refused(path)); }
    fs::create_dir_all(path)
}

/// Text that came from a file, as it is shown and written: a control character, which a terminal would obey and which
/// would start a new line in a book, is shown as its escape. A world's name is the record's, and the record is a file
/// anyone may have written.
pub fn shown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() { if c.is_control() { out.extend(c.escape_default()); } else { out.push(c); } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ageforge-files-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A whole file is written, and written again over itself, and nothing is left beside it.
    #[test]
    fn a_file_is_written_whole_and_nothing_is_left_beside_it() {
        let dir = scratch("whole");
        let path = dir.join("summary.md");
        write(&path, "first").unwrap();
        write(&path, "second, and longer").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second, and longer");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "something was left beside the file");
        // a write that was cut short before, and left its file behind, does not stop the next
        fs::write(beside(&path), "half a wri").unwrap();
        write(&path, "third").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "third");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A write that cannot be finished leaves the file as it was, and says so.
    #[test]
    fn a_write_that_fails_leaves_the_file_as_it_was() {
        let dir = scratch("fails");
        let path = dir.join("summary.md");
        write(&path, "as it was").unwrap();
        // a folder with something in it lies under the name the next contents are written to
        fs::create_dir_all(beside(&path).join("in the way")).unwrap();
        assert!(write(&path, "never written").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "as it was");
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Nothing is written through a link: a whole file replaces the link, a growing file and a folder refuse it, and
    /// what the link led to is as it was in every case.
    #[cfg(unix)]
    #[test]
    fn nothing_is_written_through_a_link() {
        use std::os::unix::fs::symlink;
        let dir = scratch("links");
        let (world, elsewhere) = (dir.join("world"), dir.join("elsewhere"));
        fs::create_dir_all(&world).unwrap();
        fs::create_dir_all(elsewhere.join("maps")).unwrap();
        let mine = elsewhere.join("mine.txt");
        fs::write(&mine, "mine").unwrap();
        let untouched = || assert_eq!(fs::read_to_string(&mine).unwrap(), "mine", "what the link led to was written");

        // a whole file: the link is replaced by the file
        let book = world.join("summary.md");
        symlink(&mine, &book).unwrap();
        write(&book, "the book").unwrap();
        assert!(!is_link(&book));
        assert_eq!(fs::read_to_string(&book).unwrap(), "the book");
        untouched();

        // the name the next contents are written under: a link there is removed, not written through
        symlink(&mine, beside(&book)).unwrap();
        write(&book, "the book again").unwrap();
        assert_eq!(fs::read_to_string(&book).unwrap(), "the book again");
        untouched();

        // a growing file: refused, both when the link leads to a file and when it leads nowhere yet
        let chronicle = world.join("chronicle.md");
        symlink(&mine, &chronicle).unwrap();
        assert!(append(&chronicle).is_err());
        untouched();
        fs::remove_file(&chronicle).unwrap();
        symlink(elsewhere.join("not-there-yet.txt"), &chronicle).unwrap();
        assert!(append(&chronicle).is_err());
        assert!(!elsewhere.join("not-there-yet.txt").exists(), "a file was made where the link led");
        fs::remove_file(&chronicle).unwrap();
        append(&chronicle).unwrap().write_all(b"a line\n").unwrap();
        append(&chronicle).unwrap().write_all(b"another\n").unwrap();
        assert_eq!(fs::read_to_string(&chronicle).unwrap(), "a line\nanother\n");

        // a folder: refused where it is a link, made where it is not
        let maps = world.join("maps");
        symlink(elsewhere.join("maps"), &maps).unwrap();
        assert!(folder(&maps).is_err());
        fs::remove_file(&maps).unwrap();
        folder(&maps).unwrap();
        folder(&maps).unwrap();
        assert!(maps.is_dir() && !is_link(&maps));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A name from a file is shown with its control characters as their escapes, and is otherwise as it was.
    #[test]
    fn a_name_from_a_file_is_shown_without_its_control_characters() {
        assert_eq!(shown("Älfheim, the Old"), "Älfheim, the Old");
        assert_eq!(shown("a\u{1b}[2Jb\nc\u{9b}d\te"), "a\\u{1b}[2Jb\\nc\\u{9b}d\\te");
        assert!(!shown("x\r\ny\u{7f}").chars().any(|c| c.is_control()));
    }
}
