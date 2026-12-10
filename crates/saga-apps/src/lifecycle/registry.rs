use std::path::{Path, PathBuf};

use anyhow::Result as AnyResult;

use crate::{AppsDb, ListedSagaApp, SagaApp, SystemAppUsage, list_builtin_system_apps};

pub fn apps_root(base_path: &Path) -> PathBuf {
    base_path.join("apps")
}

pub async fn list_installed_apps_internal(db: &AppsDb) -> AnyResult<Vec<ListedSagaApp>> {
    let mut apps = db.list_installed_apps().await?;

    for app in list_builtin_system_apps()? {
        if let SagaApp::System(app) = app
            && app.usage() == SystemAppUsage::Standalone
        {
            apps.push(ListedSagaApp::System(app));
        }
    }

    apps.sort_by_key(listed_app_sort_key);

    Ok(apps)
}

fn listed_app_sort_key(app: &ListedSagaApp) -> String {
    match app {
        ListedSagaApp::User(app) => app.common().name().to_lowercase(),
        ListedSagaApp::System(app) => app.common().name().to_lowercase(),
        ListedSagaApp::Corrupted(app) => app.id().to_lowercase(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use tempfile::tempdir;

    use super::*;
    use crate::{
        FakeInstallSource, ListedSagaApp, SagaAppManifestFile, SagaAppPackageManifest,
        SagaAppPackageManifestParts, SagaGrantedPermissionsInput, SagaRequestedPermissions,
        SharedSagaApp, UserSagaAppSource, install_app_from_source_for_test,
    };

    fn sample_manifest_file(path: &str, size: u64) -> SagaAppManifestFile {
        SagaAppManifestFile::new(path, "a".repeat(64), size).unwrap()
    }

    fn sample_manifest(name: &str) -> SagaAppPackageManifest {
        let (manifest_version, saga_version) = SagaAppPackageManifestParts::v0_defaults();

        SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version,
            name: name.to_string(),
            icon: None,
            saga_version,
            version: "1.0.0".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![sample_manifest_file("index.html", 1)],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap()
    }

    async fn sample_app_named(base: &Path, db: &AppsDb, app_id: &str, name: &str) -> SharedSagaApp {
        let manifest = sample_manifest(name);
        let granted = SagaGrantedPermissionsInput::new([], [], BTreeMap::new());

        let installed = install_app_from_source_for_test(
            base,
            granted,
            FakeInstallSource {
                manifest,
                app_id: app_id.into(),
                source: UserSagaAppSource::url("https://example.com/app/").unwrap(),
            },
        )
        .await
        .unwrap();

        let storage_id = db
            .register_storage(installed.common().storage())
            .await
            .unwrap();

        let mut tx = db.begin_immediate().await.unwrap();

        let origin_row_id = tx
            .register_origin(installed.common().origin_id(), storage_id)
            .await
            .unwrap();

        tx.insert_user_app(&installed, storage_id, origin_row_id)
            .await
            .unwrap();

        tx.commit().await.unwrap();

        SharedSagaApp::new(installed.into_saga_app())
    }

    fn without_system_apps(listed: Vec<ListedSagaApp>) -> Vec<ListedSagaApp> {
        listed
            .into_iter()
            .filter(|entry| !matches!(entry, ListedSagaApp::System(_)))
            .collect()
    }

    #[tokio::test]
    async fn installed_apps_are_sorted_by_name() {
        let base = tempdir().unwrap();
        let db = AppsDb::initialize(base.path()).await.unwrap();

        let _alpha = sample_app_named(base.path(), &db, "a", "Alpha").await;
        let _zeta = sample_app_named(base.path(), &db, "z", "Zeta").await;

        let listed = without_system_apps(list_installed_apps_internal(&db).await.unwrap());

        let names: Vec<_> = listed
            .into_iter()
            .map(|entry| match entry {
                ListedSagaApp::User(app) => app.common().name().to_string(),
                ListedSagaApp::System(app) => app.common().name().to_string(),
                ListedSagaApp::Corrupted(app) => app.id().to_string(),
            })
            .collect();

        assert_eq!(names, vec!["Alpha".to_string(), "Zeta".to_string()]);
    }
}
