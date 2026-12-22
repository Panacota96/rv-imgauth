//! Turns user input (files, folders, list files) into a sorted, de-duplicated list of evidence items.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub index: u64,
    pub path: PathBuf,
    pub size: u64,
}

/// `inputs`: files or folders. `list_file`: a text file with one path per line (# comments allowed).
/// Folders are read one level deep unless `recursive`. Symbolic links are not followed.
pub fn collect(
    inputs: &[PathBuf],
    list_file: Option<&Path>,
    recursive: bool,
) -> Result<Vec<Item>, String> {
    collect_with_skips(inputs, list_file, recursive, |_, _| Ok(()))
}

pub(crate) fn collect_with_skips(
    inputs: &[PathBuf],
    list_file: Option<&Path>,
    recursive: bool,
    mut skipped: impl FnMut(&Path, &'static str) -> Result<(), String>,
) -> Result<Vec<Item>, String> {
    let mut paths: Vec<PathBuf> = inputs.to_vec();
    if let Some(list) = list_file {
        let text = std::fs::read_to_string(list)
            .map_err(|e| format!("cannot read list file {}: {}", list.display(), e))?;
        let base = list.parent().unwrap_or(Path::new("."));
        for line in text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let p = PathBuf::from(line);
            paths.push(if p.is_absolute() { p } else { base.join(p) });
        }
    }
    if paths.is_empty() {
        return Err("no input given: use --input FILE|FOLDER or --input-list FILE".into());
    }
    let mut files = BTreeSet::new();
    for p in &paths {
        let meta = std::fs::symlink_metadata(p)
            .map_err(|e| format!("cannot access {}: {}", p.display(), e))?;
        if meta.is_file() {
            files.insert(p.clone());
        } else if meta.is_dir() {
            let walker = walkdir::WalkDir::new(p)
                .follow_links(false)
                .max_depth(if recursive { usize::MAX } else { 1 });
            for entry in walker {
                let entry =
                    entry.map_err(|e| format!("cannot read folder {}: {}", p.display(), e))?;
                if entry.file_type().is_file() {
                    files.insert(entry.into_path());
                } else if entry.depth() > 0 && !entry.file_type().is_dir() {
                    // Depth 0 is the folder the user selected: it is read even when it is a link itself.
                    let path = entry.path();
                    let kind = if entry.file_type().is_symlink() {
                        link_kind(path)?
                    } else {
                        "other"
                    };
                    skipped(
                        &std::path::absolute(path).unwrap_or_else(|_| path.to_owned()),
                        kind,
                    )?;
                }
            }
        } else {
            return Err(format!(
                "{} is neither a file nor a folder (symbolic links are not followed)",
                p.display()
            ));
        }
    }
    let mut items = Vec::with_capacity(files.len());
    for (i, path) in files.into_iter().enumerate() {
        // Absolute paths in every record (no \\?\ prefix on Windows, symlinks not resolved).
        let path = std::path::absolute(&path).unwrap_or(path);
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        items.push(Item {
            index: i as u64 + 1,
            path,
            size,
        });
    }
    Ok(items)
}

#[cfg(not(windows))]
fn link_kind(_: &Path) -> Result<&'static str, String> {
    Ok("symlink")
}

#[cfg(windows)]
fn classify_tag(tag: u32) -> &'static str {
    use windows_sys::Win32::System::SystemServices::{
        IO_REPARSE_TAG_MOUNT_POINT, IO_REPARSE_TAG_SYMLINK,
    };
    match tag {
        IO_REPARSE_TAG_MOUNT_POINT => "junction",
        IO_REPARSE_TAG_SYMLINK => "symlink",
        _ => "other",
    }
}

// Both junctions and symbolic links are is_symlink() in std and walkdir.
// Query the entry itself, including when its target is absent.
#[cfg(windows)]
fn link_kind(path: &Path) -> Result<&'static str, String> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        FileAttributeTagInfo, GetFileInformationByHandleEx,
    };
    let error = |e| format!("cannot inspect {}: {e}", path.display());
    let file = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .map_err(error)?;
    let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: file owns the live handle and info matches the requested class and buffer size.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileAttributeTagInfo,
            (&raw mut info).cast(),
            std::mem::size_of_val(&info) as u32,
        )
    };
    if ok == 0 {
        return Err(error(std::io::Error::last_os_error()));
    }
    Ok(classify_tag(info.ReparseTag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn windows_tags_without_privileges() {
        assert_eq!(classify_tag(0xa0000003), "junction");
        assert_eq!(classify_tag(0xa000000c), "symlink");
        assert_eq!(classify_tag(0), "other");
    }

    #[test]
    fn file_and_folder_links() {
        let d = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("sentinel");
        std::fs::write(&file, "x").unwrap();
        let mut expected = Vec::new();
        for (name, target) in [("file", file.as_path()), ("folder", outside.path())] {
            let path = d.path().join(name);
            #[cfg(windows)]
            {
                use std::os::windows::fs::{symlink_dir, symlink_file};
                let create = if name == "file" {
                    symlink_file(target, &path)
                } else {
                    symlink_dir(target, &path)
                };
                if let Err(e) = create {
                    assert_eq!(e.raw_os_error(), Some(1314), "{e}");
                    eprintln!("Cannot test {name} symlink: {e}");
                    continue;
                }
            }
            #[cfg(unix)]
            std::os::unix::fs::symlink(target, &path).unwrap();
            assert!(
                std::fs::symlink_metadata(&path)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            expected.push((path, "symlink"));
        }
        #[cfg(unix)]
        let _socket = {
            let path = d.path().join("socket");
            expected.push((path.clone(), "other"));
            std::os::unix::net::UnixListener::bind(path).unwrap()
        };
        let mut seen = Vec::new();
        let items = collect_with_skips(&[d.path().into()], None, true, |path, kind| {
            seen.push((path.to_owned(), kind));
            Ok(())
        })
        .unwrap();
        assert!(items.is_empty());
        seen.sort();
        assert_eq!(seen, expected);
    }

    #[test]
    fn a_selected_folder_that_is_a_link_is_still_read() {
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("real");
        let link = d.path().join("link");
        std::fs::create_dir(&real).unwrap();
        std::fs::write(real.join("a.txt"), "x").unwrap();
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .arg(&link)
                .arg(&real)
                .status()
                .unwrap()
                .success()
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let mut skips = 0;
        let items = collect_with_skips(&[link], None, true, |_, _| {
            skips += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!((items.len(), skips), (1, 0));
    }

    #[test]
    fn files_folders_lists_and_recursion() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("b.txt"), "b").unwrap();
        std::fs::write(d.path().join("a.txt"), "a").unwrap();
        std::fs::create_dir(d.path().join("sub")).unwrap();
        std::fs::write(d.path().join("sub/c.txt"), "c").unwrap();
        std::fs::write(
            d.path().join("list.txt"),
            "# evidence\na.txt\n\nsub/c.txt\n",
        )
        .unwrap();

        let flat = collect(&[d.path().to_path_buf()], None, false).unwrap();
        assert_eq!(flat.len(), 3); // a, b, list.txt
        assert_eq!(flat[0].path.file_name().unwrap(), "a.txt");
        assert_eq!(flat[0].index, 1);

        let deep = collect(&[d.path().to_path_buf()], None, true).unwrap();
        assert_eq!(deep.len(), 4);

        let listed = collect(&[], Some(&d.path().join("list.txt")), false).unwrap();
        assert_eq!(listed.len(), 2);

        assert!(collect(&[], None, false).is_err());
        assert!(collect(&[d.path().join("missing")], None, false).is_err());
    }
}
