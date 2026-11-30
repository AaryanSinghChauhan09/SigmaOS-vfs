//! SigmaOS Virtual Filesystem (VFS)
//!
//! Provides the mount table, canonical path resolution, and the
//! filesystem operation trait that concrete filesystems implement.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

/// Errors produced by VFS operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VfsError {
    #[error("mount point already in use: {0}")]
    MountPointInUse(String),
    #[error("no filesystem mounted at: {0}")]
    NotMounted(String),
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("filesystem error: {0}")]
    Fs(String),
}

/// A mounted filesystem instance.
#[derive(Debug)]
pub struct Mount {
    /// Canonical mount point (absolute, no trailing slash except root).
    pub mount_point: PathBuf,
    /// Name of the filesystem driver (e.g. "ext4", "tmpfs", "sigmafs").
    pub fs_name: String,
    /// Whether this mount shadows lookups for its subtree.
    pub readonly: bool,
}

/// Normalize a path to canonical absolute form: resolve `.`/`..`,
/// collapse duplicate separators, reject relative paths.
pub fn normalize(path: &str) -> Result<PathBuf, VfsError> {
    let p = Path::new(path);
    if !p.is_absolute() {
        return Err(VfsError::InvalidPath(format!("not absolute: {path}")));
    }
    let mut out = PathBuf::from("/");
    for comp in p.components() {
        match comp {
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(c) => out.push(c),
            Component::Prefix(_) => {
                return Err(VfsError::InvalidPath(format!("prefix in path: {path}")));
            }
        }
    }
    Ok(out)
}

/// The VFS mount table.
#[derive(Debug, Default)]
pub struct MountTable {
    mounts: BTreeMap<PathBuf, Mount>,
}

impl MountTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mount `fs_name` at `mount_point`. Fails if already mounted.
    pub fn mount(
        &mut self,
        mount_point: &str,
        fs_name: &str,
        readonly: bool,
    ) -> Result<(), VfsError> {
        let mp = normalize(mount_point)?;
        if self.mounts.contains_key(&mp) {
            return Err(VfsError::MountPointInUse(mp.display().to_string()));
        }
        self.mounts.insert(
            mp.clone(),
            Mount {
                mount_point: mp,
                fs_name: fs_name.to_string(),
                readonly,
            },
        );
        Ok(())
    }

    /// Unmount the filesystem at `mount_point`.
    pub fn unmount(&mut self, mount_point: &str) -> Result<Mount, VfsError> {
        let mp = normalize(mount_point)?;
        self.mounts
            .remove(&mp)
            .ok_or_else(|| VfsError::NotMounted(mp.display().to_string()))
    }

    /// Find the longest-prefix mount covering `path`.
    pub fn resolve(&self, path: &str) -> Result<(&Mount, PathBuf), VfsError> {
        let p = normalize(path)?;
        let mut best: Option<(&Mount, usize)> = None;
        for (mp, m) in &self.mounts {
            if p.starts_with(mp) {
                let depth = mp.components().count();
                if best.map_or(true, |(_, d)| depth > d) {
                    best = Some((m, depth));
                }
            }
        }
        match best {
            Some((m, _)) => {
                let rel = p.strip_prefix(&m.mount_point).unwrap_or(Path::new(""));
                Ok((m, rel.to_path_buf()))
            }
            None => Err(VfsError::NotMounted(p.display().to_string())),
        }
    }

    /// Iterate mounts in path order.
    pub fn iter(&self) -> impl Iterator<Item = &Mount> {
        self.mounts.values()
    }

    pub fn len(&self) -> usize {
        self.mounts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.mounts.is_empty()
    }
}

impl fmt::Display for MountTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for m in self.iter() {
            writeln!(
                f,
                "{} on {}{}",
                m.fs_name,
                m.mount_point.display(),
                if m.readonly { " (ro)" } else { "" }
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_collapses_dotdot() {
        assert_eq!(normalize("/a/b/../c").unwrap(), PathBuf::from("/a/c"));
        assert_eq!(normalize("/a/./b//c").unwrap(), PathBuf::from("/a/b/c"));
        assert_eq!(normalize("/").unwrap(), PathBuf::from("/"));
    }

    #[test]
    fn normalize_rejects_relative() {
        assert!(normalize("a/b").is_err());
        assert!(normalize("../x").is_err());
    }

    #[test]
    fn mount_and_resolve() {
        let mut mt = MountTable::new();
        mt.mount("/", "sigmafs", false).unwrap();
        mt.mount("/home", "ext4", true).unwrap();
        let (m, rel) = mt.resolve("/home/user/file").unwrap();
        assert_eq!(m.fs_name, "ext4");
        assert_eq!(rel, PathBuf::from("user/file"));
        assert!(m.readonly);
    }

    #[test]
    fn duplicate_mount_fails() {
        let mut mt = MountTable::new();
        mt.mount("/tmp", "tmpfs", false).unwrap();
        assert_eq!(
            mt.mount("/tmp", "ext4", false),
            Err(VfsError::MountPointInUse("/tmp".into()))
        );
    }

    #[test]
    fn unmount_removes() {
        let mut mt = MountTable::new();
        mt.mount("/x", "tmpfs", false).unwrap();
        assert!(mt.unmount("/x").is_ok());
        assert!(mt.unmount("/x").is_err());
    }

    #[test]
    fn resolve_unmounted_fails() {
        let mt = MountTable::new();
        assert!(mt.resolve("/anything").is_err());
    }
}
