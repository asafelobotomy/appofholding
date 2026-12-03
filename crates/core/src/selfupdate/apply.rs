//! Downloading and installing a self-update.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    AlreadyCurrent,
    /// The running AppImage was replaced; the old one is kept at `backup`.
    Replaced {
        to: String,
        path: PathBuf,
        backup: PathBuf,
    },
    /// Nothing was changed; do this instead.
    Manual {
        to: String,
        instructions: String,
    },
}

/// Carry out the update as far as this install kind allows (see the module documentation).
pub fn apply(
    http: &dyn Http,
    status: &SelfStatus,
    work_dir: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<Applied> {
    if !status.update_available {
        return Ok(Applied::AlreadyCurrent);
    }
    let to = status.latest.clone();
    let need_asset = || {
        status.asset.clone().ok_or_else(|| {
            Error::Source(format!(
                "release {to} has no file for this installation and architecture; see {}",
                status.release_url
            ))
        })
    };
    match &status.install {
        InstallKind::Pacman { package } => Ok(Applied::Manual {
            to,
            instructions: format!(
                "appOFholding is installed as the {package} package. {PACKAGE_HINT}"
            ),
        }),
        InstallKind::AppImage { path } => {
            let asset = need_asset()?;
            let (new_file, _) = download::download_asset(http, &asset, work_dir, progress)?;
            if let Err(e) = inspect(&new_file) {
                let _ = fs::remove_file(&new_file);
                return Err(Error::Source(format!(
                    "the downloaded file is not a usable AppImage ({e}); nothing was changed"
                )));
            }
            let dir = path
                .parent()
                .ok_or_else(|| Error::Other("the AppImage has no folder".into()))?;
            let stage = dir.join(format!(
                ".{}.new",
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ));
            let backup = path.with_extension("AppImage.previous");
            if fs::rename(&new_file, &stage).is_err() {
                fs::copy(&new_file, &stage).map_err(Error::io(&stage))?;
                let _ = fs::remove_file(&new_file);
            }
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&stage)
                    .map_err(Error::io(&stage))?
                    .permissions();
                perms.set_mode(perms.mode() | 0o755);
                fs::set_permissions(&stage, perms).map_err(Error::io(&stage))?;
            }
            // Keep the old file, then swap atomically: the path always names a working AppImage.
            let _ = fs::remove_file(&backup);
            if fs::hard_link(path, &backup).is_err() {
                fs::copy(path, &backup).map_err(Error::io(&backup))?;
            }
            if let Err(e) = fs::rename(&stage, path) {
                let _ = fs::remove_file(&stage);
                return Err(Error::io(path)(e));
            }
            Ok(Applied::Replaced {
                to,
                path: path.clone(),
                backup,
            })
        }
        InstallKind::UserLocal { path } => Ok(Applied::Manual {
            to,
            instructions: format!(
                "appOFholding is installed under your home folder ({}). Download the new release from {} and run `make install PREFIX=~/.local` again, or install the package for your system.",
                path.display(),
                status.release_url
            ),
        }),
        InstallKind::Unknown => Ok(Applied::Manual {
            to,
            instructions: format!(
                "Update appOFholding with the tool you installed it with, or download it from {}.",
                status.release_url
            ),
        }),
    }
}
