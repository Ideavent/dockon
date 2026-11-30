use anyhow::{bail, Result};
use serde::Serialize;
use std::{fs, io::ErrorKind, path::PathBuf};

#[derive(Serialize)]
pub struct Workspace {
    pub(crate) root: PathBuf,
    exists: bool,
    pub(crate) folders: Vec<ProjectFolder>,
}

#[derive(Serialize)]
pub(crate) struct ProjectFolder {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) static_site: bool,
}

fn static_site(directory: &std::path::Path) -> bool {
    directory.join("public").canonicalize().is_ok_and(|root| {
        root.parent() == Some(directory)
            && root.file_name().is_some_and(|name| name == "public")
            && root.join("index.html").is_file()
    })
}

pub fn folders() -> Result<Workspace> {
    scan(root()?)
}

pub fn root() -> Result<PathBuf> {
    let root = match std::env::var_os("DOCKON_WWW_DIR") {
        Some(path) => PathBuf::from(path),
        None if cfg!(windows) => PathBuf::from(r"C:\dockon\www"),
        None => dockon_ipc::data_dir()?.join("www"),
    };
    if !root.is_absolute() {
        bail!("The www directory must be an absolute path");
    }
    Ok(root)
}

fn validate_slug(slug: &str) -> Result<()> {
    if slug.is_empty()
        || slug.len() > 63
        || slug.starts_with('-')
        || slug.ends_with('-')
        || !slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        bail!("Use a folder name with lowercase letters, digits and hyphens");
    }
    Ok(())
}

fn project_path_in(root: &std::path::Path, slug: &str) -> Result<PathBuf> {
    validate_slug(slug)?;
    if !root.is_absolute() {
        bail!("The www directory must be an absolute path");
    }
    fs::create_dir_all(root)?;
    Ok(root.join(slug))
}

pub fn project_path(slug: &str) -> Result<PathBuf> {
    validate_slug(slug)?;
    project_path_in(&root()?, slug)
}

fn scan(root: PathBuf) -> Result<Workspace> {
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(Workspace {
                root,
                exists: false,
                folders: Vec::new(),
            });
        }
        Err(error) => return Err(error.into()),
    };
    let canonical = root.canonicalize()?;
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || is_reparse_point(&entry)? {
            continue;
        }
        let resolved = match entry.path().canonicalize() {
            Ok(path) => path,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        if resolved.parent() != Some(canonical.as_path())
            || resolved.file_name() != Some(entry.file_name().as_os_str())
        {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        folders.push(ProjectFolder {
            static_site: static_site(&resolved),
            name,
            path: entry.path(),
        });
    }
    folders.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Workspace {
        root,
        exists: true,
        folders,
    })
}

#[cfg(windows)]
fn is_reparse_point(entry: &fs::DirEntry) -> Result<bool> {
    use std::os::windows::fs::MetadataExt;
    Ok(entry.metadata()?.file_attributes() & 0x400 != 0)
}

#[cfg(not(windows))]
fn is_reparse_point(_: &fs::DirEntry) -> Result<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("dockon-workspace-{label}-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn project_path_rejects_invalid_and_traversal_slugs() {
        for invalid in [
            "",
            "-leading",
            "trailing-",
            "UpperCase",
            "has_underscore",
            "has space",
            "has.dot",
            "..",
            "../escape",
            "a/b",
            r"a\b",
            "c:drive",
            "null\0byte",
            &"a".repeat(64),
        ] {
            assert!(
                project_path(invalid).is_err(),
                "expected rejection for slug {invalid:?}"
            );
        }
    }

    #[test]
    fn project_path_in_accepts_valid_slugs_and_rejects_relative_roots() {
        let dir = TempDir::new("slugs");
        let www = dir.0.join("www");
        for valid in ["a", "my-app", "shop-2026", &"a".repeat(63)] {
            let resolved = project_path_in(&www, valid).unwrap();
            assert_eq!(resolved, www.join(valid));
            assert!(www.is_dir());
        }
        assert!(project_path_in(std::path::Path::new("relative/www"), "valid-app").is_err());
    }

    #[test]
    fn scan_detects_static_sites_and_handles_missing_root() {
        let dir = TempDir::new("scan");
        let missing = scan(dir.0.join("does-not-exist")).unwrap();
        assert!(!missing.exists);
        assert!(missing.folders.is_empty());

        fs::create_dir_all(dir.0.join("zeta/public")).unwrap();
        fs::write(dir.0.join("zeta/public/index.html"), "<h1>hi</h1>").unwrap();
        fs::create_dir_all(dir.0.join("alpha")).unwrap();
        fs::write(dir.0.join("readme.txt"), "not a folder").unwrap();

        let workspace = scan(dir.0.clone()).unwrap();
        assert!(workspace.exists);
        assert_eq!(workspace.folders.len(), 2);
        assert_eq!(workspace.folders[0].name, "alpha");
        assert!(!workspace.folders[0].static_site);
        assert_eq!(workspace.folders[1].name, "zeta");
        assert!(workspace.folders[1].static_site);
    }
}
