use semver::Version;
use serde::Serialize;
use specta::Type;
use tauri::AppHandle;

use crate::SagaAppManifestSagaVersion;

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppCompatibility {
    current_version: String,
    status: SagaAppCompatibilityStatus,
}

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SagaAppCompatibilityStatus {
    Compatible,
    RequiresNewerSaga {
        #[serde(rename = "minimumVersion")]
        minimum_version: String,
    },
    UntestedNewerSaga {
        #[serde(rename = "testedMaxVersion")]
        tested_max_version: String,
    },
    Invalid {
        reason: String,
    },
}

impl SagaAppCompatibility {
    pub fn evaluate(current: &Version, required: &SagaAppManifestSagaVersion) -> Self {
        let status = match parse_saga_version_range(required) {
            Ok((minimum, _)) if current < &minimum => {
                SagaAppCompatibilityStatus::RequiresNewerSaga {
                    minimum_version: minimum.to_string(),
                }
            }
            Ok((_, Some(tested_max))) if current > &tested_max => {
                SagaAppCompatibilityStatus::UntestedNewerSaga {
                    tested_max_version: tested_max.to_string(),
                }
            }
            Ok(_) => SagaAppCompatibilityStatus::Compatible,
            Err(err) => SagaAppCompatibilityStatus::Invalid {
                reason: err.to_string(),
            },
        };

        Self {
            current_version: current.to_string(),
            status,
        }
    }

    pub fn for_app(app: &AppHandle, required: &SagaAppManifestSagaVersion) -> Self {
        Self::evaluate(&app.package_info().version, required)
    }

    pub fn status(&self) -> &SagaAppCompatibilityStatus {
        &self.status
    }

    pub fn ensure_installable(&self) -> anyhow::Result<()> {
        match &self.status {
            SagaAppCompatibilityStatus::Compatible
            | SagaAppCompatibilityStatus::UntestedNewerSaga { .. } => Ok(()),
            SagaAppCompatibilityStatus::RequiresNewerSaga { minimum_version } => {
                anyhow::bail!(
                    "app requires Saga {minimum_version} or newer; current Saga version is {}",
                    self.current_version
                )
            }
            SagaAppCompatibilityStatus::Invalid { reason } => {
                anyhow::bail!("app has an invalid Saga version requirement: {reason}")
            }
        }
    }
}

pub fn validate_saga_version_range(required: &SagaAppManifestSagaVersion) -> anyhow::Result<()> {
    parse_saga_version_range(required).map(|_| ())
}

fn parse_saga_version_range(
    required: &SagaAppManifestSagaVersion,
) -> anyhow::Result<(Version, Option<Version>)> {
    let minimum = Version::parse(&required.min).map_err(|err| {
        anyhow::anyhow!(
            "manifest sagaVersion.min {:?} is not a valid semantic version: {err}",
            required.min
        )
    })?;

    let tested_max = required
        .tested_max
        .as_deref()
        .map(|value| {
            Version::parse(value).map_err(|err| {
                anyhow::anyhow!(
                    "manifest sagaVersion.testedMax {value:?} is not a valid semantic version: {err}"
                )
            })
        })
        .transpose()?;

    if tested_max.as_ref().is_some_and(|tested| tested < &minimum) {
        anyhow::bail!(
            "manifest sagaVersion.testedMax must be greater than or equal to sagaVersion.min"
        );
    }

    Ok((minimum, tested_max))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requirement(min: &str, tested_max: Option<&str>) -> SagaAppManifestSagaVersion {
        SagaAppManifestSagaVersion {
            min: min.to_string(),
            tested_max: tested_max.map(str::to_string),
        }
    }

    #[test]
    fn compatibility_covers_minimum_and_tested_max_boundaries() {
        let required = requirement("0.13.1", Some("0.14.0"));

        assert!(matches!(
            SagaAppCompatibility::evaluate(&Version::parse("0.12.9").unwrap(), &required).status(),
            SagaAppCompatibilityStatus::RequiresNewerSaga { minimum_version }
                if minimum_version == "0.13.1"
        ));
        assert_eq!(
            SagaAppCompatibility::evaluate(&Version::parse("0.13.1").unwrap(), &required).status(),
            &SagaAppCompatibilityStatus::Compatible
        );
        assert_eq!(
            SagaAppCompatibility::evaluate(&Version::parse("0.14.0").unwrap(), &required).status(),
            &SagaAppCompatibilityStatus::Compatible
        );
        assert!(matches!(
            SagaAppCompatibility::evaluate(&Version::parse("0.14.1").unwrap(), &required).status(),
            SagaAppCompatibilityStatus::UntestedNewerSaga { tested_max_version }
                if tested_max_version == "0.14.0"
        ));
    }

    #[test]
    fn invalid_ranges_are_reported_without_panicking() {
        for required in [
            requirement("not-a-version", None),
            requirement("0.13.1", Some("also-not-a-version")),
            requirement("1.0.0", Some("0.13.1")),
        ] {
            assert!(matches!(
                SagaAppCompatibility::evaluate(&Version::parse("0.13.1").unwrap(), &required)
                    .status(),
                SagaAppCompatibilityStatus::Invalid { .. }
            ));
        }
    }
}
