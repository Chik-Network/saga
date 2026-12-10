use std::{
    env,
    ffi::OsString,
    path::{self, PathBuf},
};

pub const SAGA_ROOT_ENV: &str = "SAGA_ROOT";

/// Must match the `identifier` in `src-tauri/tauri.conf.json`, since the desktop app resolves its
/// default root from the Tauri app data directory.
pub const SAGA_APP_IDENTIFIER: &str = "com.rigidnetwork.saga";

/// Returns the absolute root set by `SAGA_ROOT`, if any.
///
/// Relative values are resolved against the current directory up front, so that every consumer
/// (including webviews, which resolve relative paths on their own) agrees on the location.
pub fn saga_root_override() -> Option<PathBuf> {
    parse_saga_root(env::var_os(SAGA_ROOT_ENV))
}

pub fn saga_root() -> Option<PathBuf> {
    resolve_saga_root(saga_root_override(), dirs::data_dir())
}

fn parse_saga_root(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(|value| {
        let root = PathBuf::from(value);
        path::absolute(&root).unwrap_or(root)
    })
}

fn resolve_saga_root(root: Option<PathBuf>, data_dir: Option<PathBuf>) -> Option<PathBuf> {
    root.or_else(|| data_dir.map(|path| path.join(SAGA_APP_IDENTIFIER)))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn unset_or_empty_root_is_ignored() {
        assert_eq!(parse_saga_root(None), None);
        assert_eq!(parse_saga_root(Some(OsString::new())), None);
    }

    #[test]
    fn relative_root_is_made_absolute() {
        let root = parse_saga_root(Some("relative/saga".into())).unwrap();

        assert!(root.is_absolute());
        assert_eq!(root, env::current_dir().unwrap().join("relative/saga"));
    }

    #[test]
    fn absolute_root_is_kept() {
        let root = env::temp_dir().join("saga");

        assert_eq!(parse_saga_root(Some(root.clone().into())), Some(root));
    }

    #[test]
    fn environment_root_overrides_data_directory() {
        let root = resolve_saga_root(
            Some(Path::new("/custom/saga").to_path_buf()),
            Some(Path::new("/data").to_path_buf()),
        );

        assert_eq!(root, Some(Path::new("/custom/saga").to_path_buf()));
    }

    #[test]
    fn default_root_uses_application_identifier() {
        let root = resolve_saga_root(None, Some(Path::new("/data").to_path_buf()));

        assert_eq!(root, Some(Path::new("/data").join("com.rigidnetwork.saga")));
    }
}
