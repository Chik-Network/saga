use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;

use crate::{
    SagaAppAuthor, SagaAppDonation, SagaRequestedPermissions, normalize_optional_manifest_path,
    normalized_non_empty_string, validate_declared_manifest_asset_exists,
    validate_manifest_file_path, validate_manifest_files, validate_package_files_match_manifest,
    validate_saga_version_range, validate_sha256_hex,
};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct SagaAppManifestVersion(pub u16);

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppManifestSagaVersion {
    pub min: String,

    #[serde(default)]
    pub tested_max: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppManifestHeaderV0 {
    #[serde(default)]
    pub manifest_version: SagaAppManifestVersion,

    pub name: String,

    #[serde(default)]
    pub icon: Option<String>,

    pub saga_version: SagaAppManifestSagaVersion,
}

/// Minimal header used to identify and recover an installed app even when its
/// full manifest no longer matches the current manifest schema. Compatibility
/// metadata is optional here so legacy manifests still retain their identity.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppManifestRecoveryHeaderV0 {
    #[serde(default)]
    pub manifest_version: SagaAppManifestVersion,

    pub name: String,

    #[serde(default)]
    pub icon: Option<String>,

    #[serde(default)]
    pub saga_version: Option<SagaAppManifestSagaVersion>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct SagaAppManifestFile {
    path: String,
    sha256: String,
    size: u64,
}

#[derive(Debug)]
pub struct SagaAppPackageManifestParts {
    pub manifest_version: SagaAppManifestVersion,
    pub name: String,
    pub icon: Option<String>,
    pub saga_version: SagaAppManifestSagaVersion,
    pub version: String,
    pub permissions: SagaRequestedPermissions,
    pub files: Vec<SagaAppManifestFile>,
    pub entry: Option<String>,
    pub author: Option<SagaAppAuthor>,
    pub donation: Option<SagaAppDonation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[allow(clippy::large_enum_variant)]
pub enum SagaAppPackageManifestPreview {
    Full {
        manifest: SagaAppPackageManifest,
    },
    Partial {
        manifest_header: SagaAppManifestHeaderV0,
        parse_error: String,
    },
}

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppPackageManifest {
    manifest_version: SagaAppManifestVersion,
    name: String,
    icon: Option<String>,
    saga_version: SagaAppManifestSagaVersion,
    version: String,
    permissions: SagaRequestedPermissions,
    files: Vec<SagaAppManifestFile>,
    total_bytes: u64,
    entry: Option<String>,
    author: Option<SagaAppAuthor>,
    donation: Option<SagaAppDonation>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSagaAppPackageManifest {
    #[serde(default)]
    manifest_version: SagaAppManifestVersion,

    name: String,

    #[serde(default)]
    icon: Option<String>,

    saga_version: SagaAppManifestSagaVersion,

    version: String,

    #[serde(default)]
    permissions: Option<SagaRequestedPermissions>,

    #[serde(default)]
    files: Vec<SagaAppManifestFile>,

    #[serde(default)]
    entry: Option<String>,

    #[serde(default)]
    author: Option<SagaAppAuthor>,

    #[serde(default)]
    donation: Option<SagaAppDonation>,
}

impl<'de> Deserialize<'de> for SagaAppPackageManifest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = <RawSagaAppPackageManifest as Deserialize>::deserialize(deserializer)?;

        SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version: raw.manifest_version,
            name: raw.name,
            icon: raw.icon,
            saga_version: raw.saga_version,
            version: raw.version,
            permissions: raw
                .permissions
                .unwrap_or_else(SagaRequestedPermissions::empty),
            files: raw.files,
            entry: raw.entry,
            author: raw.author,
            donation: raw.donation,
        })
        .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<SagaAppPackageManifestParts> for SagaAppPackageManifest {
    type Error = anyhow::Error;

    fn try_from(value: SagaAppPackageManifestParts) -> anyhow::Result<Self> {
        if value.manifest_version.0 != 0 {
            return Err(anyhow::anyhow!(
                "unsupported manifestVersion {}",
                value.manifest_version.0
            ));
        }

        let name = normalized_non_empty_string(value.name, "manifest name")?;
        let version = normalized_non_empty_string(value.version, "manifest version")?;

        let saga_version_min =
            normalized_non_empty_string(value.saga_version.min, "manifest sagaVersion.min")?;

        let saga_version_tested_max = value
            .saga_version
            .tested_max
            .map(|tested_max| {
                normalized_non_empty_string(tested_max, "manifest sagaVersion.testedMax")
            })
            .transpose()?;

        let saga_version = SagaAppManifestSagaVersion {
            min: saga_version_min,
            tested_max: saga_version_tested_max,
        };
        validate_saga_version_range(&saga_version)?;

        let entry = normalize_optional_manifest_path(value.entry, "manifest entry")?;
        let icon = normalize_optional_manifest_path(value.icon, "manifest icon")?;

        let author = value
            .author
            .map(|author| SagaAppAuthor::new(author.name(), author.avatar()))
            .transpose()?;

        let donation = value
            .donation
            .map(|donation| SagaAppDonation::new(donation.address()))
            .transpose()?;

        let total_bytes = validate_manifest_files(&value.files)?;

        validate_declared_manifest_asset_exists(entry.as_deref(), &value.files, "entry")?;
        validate_declared_manifest_asset_exists(icon.as_deref(), &value.files, "icon")?;

        Ok(Self {
            manifest_version: value.manifest_version,
            name,
            icon,
            saga_version,
            version,
            permissions: value.permissions,
            files: value.files,
            total_bytes,
            entry,
            author,
            donation,
        })
    }
}

impl SagaAppPackageManifestPreview {
    pub fn full_manifest(&self) -> Option<&SagaAppPackageManifest> {
        match self {
            Self::Full { manifest } => Some(manifest),
            Self::Partial { .. } => None,
        }
    }

    pub fn manifest_header(&self) -> SagaAppManifestHeaderV0 {
        match self {
            Self::Full { manifest } => manifest.header_v0(),
            Self::Partial {
                manifest_header, ..
            } => manifest_header.clone(),
        }
    }

    pub fn parse_error(&self) -> Option<&str> {
        match self {
            Self::Full { .. } => None,
            Self::Partial { parse_error, .. } => Some(parse_error),
        }
    }
}

impl SagaAppPackageManifestParts {
    pub fn v0_defaults() -> (SagaAppManifestVersion, SagaAppManifestSagaVersion) {
        (
            SagaAppManifestVersion(0),
            SagaAppManifestSagaVersion {
                min: "0.0.0".to_string(),
                tested_max: None,
            },
        )
    }
}

impl SagaAppPackageManifest {
    pub fn validate_package_files(&self, package_root: &Path) -> anyhow::Result<()> {
        validate_package_files_match_manifest(package_root, self.files())
    }

    pub fn manifest_version(&self) -> SagaAppManifestVersion {
        self.manifest_version
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn saga_version(&self) -> &SagaAppManifestSagaVersion {
        &self.saga_version
    }

    pub fn permissions(&self) -> &SagaRequestedPermissions {
        &self.permissions
    }

    pub fn files(&self) -> &[SagaAppManifestFile] {
        &self.files
    }

    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub fn entry(&self) -> &str {
        self.entry.as_deref().unwrap_or("index.html")
    }

    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub fn author(&self) -> Option<&SagaAppAuthor> {
        self.author.as_ref()
    }

    pub fn donation(&self) -> Option<&SagaAppDonation> {
        self.donation.as_ref()
    }

    pub fn header_v0(&self) -> SagaAppManifestHeaderV0 {
        SagaAppManifestHeaderV0 {
            manifest_version: self.manifest_version,
            name: self.name.clone(),
            icon: self.icon.clone(),
            saga_version: self.saga_version.clone(),
        }
    }
}

impl SagaAppManifestFile {
    pub fn new(
        path: impl Into<String>,
        sha256: impl Into<String>,
        size: u64,
    ) -> anyhow::Result<Self> {
        let path = normalized_non_empty_string(path, "manifest file path")?;
        validate_manifest_file_path(&path)?;

        let sha256 = normalized_non_empty_string(sha256, "manifest file sha256")?;
        validate_sha256_hex(&sha256)?;

        Ok(Self { path, sha256, size })
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

pub fn parse_manifest_version_from_value(
    value: &serde_json::Value,
) -> anyhow::Result<SagaAppManifestVersion> {
    let version = value
        .get("manifestVersion")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| anyhow::anyhow!("manifestVersion is missing"))?;

    let version =
        u16::try_from(version).map_err(|_| anyhow::anyhow!("manifestVersion is too large"))?;

    Ok(SagaAppManifestVersion(version))
}

pub fn parse_manifest_header_v0_from_value(
    value: serde_json::Value,
) -> anyhow::Result<SagaAppManifestHeaderV0> {
    let version = parse_manifest_version_from_value(&value)?;

    if version.0 != 0 {
        return Err(anyhow::anyhow!(
            "unsupported manifest header version {}",
            version.0
        ));
    }

    serde_json::from_value(value)
        .map_err(|err| anyhow::anyhow!("failed to parse manifest v0 header: {err}"))
}

pub fn parse_manifest_recovery_header_v0_from_value(
    value: serde_json::Value,
) -> anyhow::Result<SagaAppManifestRecoveryHeaderV0> {
    let version = match value.get("manifestVersion") {
        None => SagaAppManifestVersion::default(),
        Some(value) => {
            let version = value
                .as_u64()
                .ok_or_else(|| anyhow::anyhow!("manifestVersion must be an integer"))?;
            SagaAppManifestVersion(
                u16::try_from(version)
                    .map_err(|_| anyhow::anyhow!("manifestVersion is too large"))?,
            )
        }
    };

    if version.0 != 0 {
        return Err(anyhow::anyhow!(
            "unsupported manifest recovery header version {}",
            version.0
        ));
    }

    serde_json::from_value(value)
        .map_err(|err| anyhow::anyhow!("failed to parse manifest v0 recovery header: {err}"))
}

#[cfg(test)]
mod tests {
    use crate::{
        SagaAppManifestFile, SagaAppManifestSagaVersion, SagaAppManifestVersion,
        SagaAppPackageManifest, SagaAppPackageManifestParts, SagaNetworkWhitelistEntry,
        SagaRequestedCapabilities, SagaRequestedNetworkPermissions, SagaRequestedPermissions,
        UserBridgeCapability, parse_manifest_recovery_header_v0_from_value,
    };

    fn sample_manifest_file(path: &str, size: u64) -> SagaAppManifestFile {
        SagaAppManifestFile::new(path.to_string(), "a".repeat(64), size).unwrap()
    }

    fn sample_file() -> SagaAppManifestFile {
        sample_manifest_file("index.html", 123)
    }

    fn entry(scheme: &str, host: &str) -> SagaNetworkWhitelistEntry {
        SagaNetworkWhitelistEntry::new(scheme, host).unwrap()
    }

    #[test]
    fn recovery_header_preserves_identity_without_compatibility_metadata() {
        let value = serde_json::json!({
            "name": "Legacy app",
            "icon": "icon.png",
            "permissions": "future-incompatible-shape"
        });

        let header = parse_manifest_recovery_header_v0_from_value(value).unwrap();

        assert_eq!(header.manifest_version, SagaAppManifestVersion(0));
        assert_eq!(header.name, "Legacy app");
        assert_eq!(header.icon.as_deref(), Some("icon.png"));
        assert_eq!(header.saga_version, None);
    }

    fn requested_permissions() -> SagaRequestedPermissions {
        SagaRequestedPermissions::new(
            SagaRequestedNetworkPermissions::new(
                [entry("https", "required.example.com")],
                [entry("wss", "optional.example.com")],
                [],
            )
            .unwrap(),
            SagaRequestedCapabilities::new(
                [UserBridgeCapability::WalletSendXch],
                [
                    UserBridgeCapability::StoragePersistentWebview,
                    UserBridgeCapability::WalletGetSecretKey,
                ],
            ),
        )
        .unwrap()
    }

    fn manifest_header_parts() -> (SagaAppManifestVersion, SagaAppManifestSagaVersion) {
        (
            SagaAppManifestVersion(0),
            SagaAppManifestSagaVersion {
                min: "0.0.0".to_string(),
                tested_max: None,
            },
        )
    }

    fn sample_manifest_with(
        entry_file: Option<String>,
        icon_file: Option<String>,
    ) -> SagaAppPackageManifest {
        let mut files = vec![sample_manifest_file("index.html", 1)];

        if let Some(entry_file) = &entry_file
            && entry_file != "index.html"
        {
            files.push(sample_manifest_file(entry_file, 1));
        }

        if let Some(icon_file) = &icon_file {
            files.push(sample_manifest_file(icon_file, 1));
        }

        let (manifest_version, saga_version) = manifest_header_parts();

        SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version,
            name: "Test App".to_string(),
            icon: icon_file,
            saga_version,
            version: "1.0.0".to_string(),
            permissions: requested_permissions(),
            files,
            entry: entry_file,
            author: None,
            donation: None,
        })
        .unwrap()
    }

    #[test]
    fn manifest_rejects_blank_name() {
        let (manifest_version, saga_version) = manifest_header_parts();

        let err = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version,
            name: "   ".to_string(),
            icon: Some("icon.png".to_string()),
            saga_version,
            version: "1.0.0".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![sample_file()],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap_err();

        assert!(err.to_string().contains("name cannot be empty"));
    }

    #[test]
    fn manifest_rejects_blank_version() {
        let (manifest_version, saga_version) = manifest_header_parts();

        let err = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version,
            name: "Test".to_string(),
            icon: Some("icon.png".to_string()),
            saga_version,
            version: "   ".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![sample_file()],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap_err();

        assert!(err.to_string().contains("version cannot be empty"));
    }

    #[test]
    fn manifest_rejects_unsupported_manifest_version() {
        let (_, saga_version) = manifest_header_parts();

        let err = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version: SagaAppManifestVersion(1),
            name: "Test".to_string(),
            icon: None,
            saga_version,
            version: "1.0.0".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![sample_file()],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap_err();

        assert!(err.to_string().contains("unsupported manifestVersion 1"));
    }

    #[test]
    fn manifest_rejects_invalid_saga_version_ranges() {
        for saga_version in [
            SagaAppManifestSagaVersion {
                min: "not-a-version".to_string(),
                tested_max: None,
            },
            SagaAppManifestSagaVersion {
                min: "0.13.1".to_string(),
                tested_max: Some("not-a-version".to_string()),
            },
            SagaAppManifestSagaVersion {
                min: "1.0.0".to_string(),
                tested_max: Some("0.13.1".to_string()),
            },
        ] {
            let err = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
                manifest_version: SagaAppManifestVersion(0),
                name: "Test".to_string(),
                icon: None,
                saga_version,
                version: "1.0.0".to_string(),
                permissions: SagaRequestedPermissions::empty(),
                files: vec![sample_file()],
                entry: Some("index.html".to_string()),
                author: None,
                donation: None,
            })
            .expect_err("invalid Saga version ranges must be rejected");

            assert!(
                err.to_string().contains("sagaVersion"),
                "unexpected error: {err}"
            );
        }
    }

    #[test]
    fn manifest_total_size_is_computed() {
        let (manifest_version, saga_version) = manifest_header_parts();

        let manifest = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version,
            name: "Test App".to_string(),
            icon: None,
            saga_version,
            version: "1.0.0".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![sample_manifest_file("dist/index.html", 123)],
            entry: Some("dist/index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap();

        assert_eq!(manifest.total_bytes(), 123);
    }

    #[test]
    fn manifest_entry_file_uses_explicit_entry() {
        let manifest =
            sample_manifest_with(Some("entry.html".to_string()), Some("icon.svg".to_string()));

        assert_eq!(manifest.entry(), "entry.html");
    }

    #[test]
    fn manifest_entry_file_defaults_to_index_html() {
        let manifest = sample_manifest_with(None, Some("icon.svg".to_string()));
        assert_eq!(manifest.entry(), "index.html");
    }

    #[test]
    fn manifest_icon_file_uses_explicit_icon() {
        let manifest =
            sample_manifest_with(Some("entry.html".to_string()), Some("icon.svg".to_string()));

        assert_eq!(manifest.icon().unwrap(), "icon.svg");
    }

    #[test]
    fn manifest_icon_file_defaults_to_none() {
        let manifest = sample_manifest_with(Some("entry.html".to_string()), None);
        assert_eq!(manifest.icon(), None);
    }
}
