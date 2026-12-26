//! The files a run writes. All of them are written beside their places first and then renamed onto them, so an error
//! on the way leaves the earlier files as they were, a reader sees a whole file, and a link that stands at such a
//! place is replaced, not followed.

use std::io::Write;
use std::path::{Path, PathBuf};

/// A device, a pipe or an open descriptor (`/dev/stdout`): written directly, there is no file to replace.
pub fn is_stream(path: &Path) -> bool {
    let named = ["/dev/stdout", "/dev/stderr"];
    if named.iter().any(|n| path == Path::new(n)) || path.starts_with("/dev/fd") {
        return true;
    }
    std::fs::symlink_metadata(path).is_ok_and(|m| {
        let kind = m.file_type();
        !kind.is_file() && !kind.is_dir() && !kind.is_symlink()
    })
}

/// What has to go again when a later step fails: files first, then the folders, the last one made first.
#[derive(Default)]
struct Undo {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl Drop for Undo {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
        for folder in self.folders.iter().rev() {
            // Not when something else has been put there.
            let _ = std::fs::remove_dir(folder);
        }
    }
}

/// Writes `files`, then removes `stale`. `folder` is the output folder, made when it is not there; below it no
/// folder on the way to a file may be a link. Without one, the files' folders have to exist.
pub fn write(
    folder: Option<&Path>,
    files: &[(PathBuf, String)],
    stale: &[PathBuf],
) -> Result<(), String> {
    for (path, _) in files {
        check_folders(folder, path)?;
        if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
            return Err(format!("cannot write {}: it is a folder", path.display()));
        }
    }
    let mut undo = Undo::default();
    if let Some(folder) = folder {
        make(folder, &mut undo)?;
        for parent in files.iter().filter_map(|(path, _)| path.parent()) {
            make(parent, &mut undo)?;
        }
    }
    let failed = |path: &Path, err| format!("cannot write {}: {err}", path.display());
    let streams: Vec<bool> = files.iter().map(|(path, _)| is_stream(path)).collect();
    for ((path, text), _) in files.iter().zip(&streams).filter(|(_, stream)| !**stream) {
        stage(path, text, &mut undo.files).map_err(|err| failed(path, err))?;
    }
    // From here on the new files are complete.
    let mut staged = std::mem::take(&mut undo.files).into_iter();
    for ((path, text), stream) in files.iter().zip(streams) {
        let done = if stream {
            std::fs::write(path, text)
        } else {
            let from = staged.next().expect("one staged file per file");
            std::fs::rename(&from, path).inspect_err(|_| undo.files.push(from))
        };
        if let Err(err) = done {
            undo.files.extend(staged);
            return Err(failed(path, err));
        }
    }
    undo.folders.clear();
    for path in stale {
        std::fs::remove_file(path)
            .map_err(|err| format!("cannot remove {}: {err}", path.display()))?;
    }
    Ok(())
}

/// Refuses `path` when a folder between `folder` and it is a link.
fn check_folders(folder: Option<&Path>, path: &Path) -> Result<(), String> {
    let Some((folder, below)) =
        folder.and_then(|f| Some((f, path.strip_prefix(f).ok()?.parent()?)))
    else {
        return Ok(());
    };
    let mut at = folder.to_path_buf();
    for part in below {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_symlink()) {
            return Err(format!(
                "cannot write {}: {} is a link, and crabpot follows none below the output folder: remove it",
                path.display(),
                at.display()
            ));
        }
    }
    Ok(())
}

/// Makes `folder` and what is missing above it.
fn make(folder: &Path, undo: &mut Undo) -> Result<(), String> {
    if folder.as_os_str().is_empty() || folder.is_dir() {
        return Ok(());
    }
    if let Some(parent) = folder.parent() {
        make(parent, undo)?;
    }
    match std::fs::create_dir(folder) {
        Ok(()) => undo.folders.push(folder.to_path_buf()),
        // Another run made it, or the path ends with `..`.
        Err(_) if folder.is_dir() => {}
        Err(err) => return Err(format!("cannot create {}: {err}", folder.display())),
    }
    Ok(())
}

/// Writes `text` to a new file beside `path`, with the permissions of the file it will replace.
fn stage(path: &Path, text: &str, made: &mut Vec<PathBuf>) -> std::io::Result<()> {
    use std::io::ErrorKind::AlreadyExists;
    let old = std::fs::symlink_metadata(path).ok().filter(|m| m.is_file());
    if old.is_some() {
        // A file that may not be written stays: a rename alone would replace it.
        std::fs::OpenOptions::new().write(true).open(path)?;
    }
    let mut tries = 0;
    let (mut file, temporary) = loop {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!(".crabpot-{}-{now}-{tries}.tmp", std::process::id());
        let temporary = path.with_file_name(name);
        let new = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary);
        match new {
            Ok(file) => break (file, temporary),
            Err(err) if err.kind() == AlreadyExists && tries < 100 => tries += 1,
            Err(err) => return Err(err),
        }
    };
    made.push(temporary);
    if let Some(old) = old {
        file.set_permissions(old.permissions())?;
    }
    file.write_all(text.as_bytes())
}
