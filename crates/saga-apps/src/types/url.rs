use std::fmt;

use anyhow::{Context, Result as AnyResult};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use specta::Type;
use url::Url;

use crate::{is_loopback_url, normalize_app_url, slugify_app_name};

pub const MANIFEST_FILE_NAME: &str = "saga-manifest.json";

#[derive(Debug, Clone, PartialEq, Eq, Type)]
pub struct SagaAppUrl(Url);

#[derive(Debug, Clone, PartialEq, Eq, Type)]
pub struct SagaAppManifestUrl(Url);

impl SagaAppUrl {
    pub fn parse(value: impl AsRef<str>) -> AnyResult<Self> {
        let value = value.as_ref();
        let url = match Url::parse(value) {
            Ok(url) => url,
            Err(url::ParseError::RelativeUrlWithoutBase)
                if !matches!(value.as_bytes().first(), Some(b'/' | b'?' | b'#')) =>
            {
                Url::parse(&format!("https://{value}"))
                    .with_context(|| format!("invalid app url: {value}"))?
            }
            Err(err) => return Err(err).with_context(|| format!("invalid app url: {value}")),
        };

        Ok(Self(normalize_app_url(url)?))
    }

    pub fn manifest_url(&self) -> SagaAppManifestUrl {
        SagaAppManifestUrl::derive_from_app_url(self)
    }

    pub fn slug(&self) -> String {
        let host = self.0.host_str().unwrap_or("app");

        slugify_app_name(host)
    }

    pub fn join(&self, relative_path: &str) -> AnyResult<String> {
        Ok(self.0.join(relative_path)?.to_string())
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.as_str().as_bytes()
    }

    pub fn is_loopback(&self) -> bool {
        is_loopback_url(&self.0)
    }

    pub fn into_string(self) -> String {
        self.0.to_string()
    }
}

impl SagaAppManifestUrl {
    fn derive_from_app_url(app_url: &SagaAppUrl) -> Self {
        let url = app_url
            .0
            .join(MANIFEST_FILE_NAME)
            .expect("valid app url + static manifest path must always join");

        Self(url)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.as_str().as_bytes()
    }
}

impl Serialize for SagaAppUrl {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SagaAppUrl {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::parse(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for SagaAppUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for SagaAppManifestUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_url_keeps_https_and_adds_trailing_slash() {
        let out = SagaAppUrl::parse("https://example.com/app").unwrap();
        assert_eq!(out.as_str(), "https://example.com/app/");
    }

    #[test]
    fn app_url_defaults_missing_scheme_to_https() {
        let out = SagaAppUrl::parse("vanity.fancybudgie.com/app").unwrap();
        assert_eq!(out.as_str(), "https://vanity.fancybudgie.com/app/");
    }

    #[test]
    fn app_url_strips_query_and_fragment() {
        let out = SagaAppUrl::parse("https://example.com/app?x=1#frag").unwrap();
        assert_eq!(out.as_str(), "https://example.com/app/");
    }

    #[test]
    fn app_url_allows_localhost_http() {
        let out = SagaAppUrl::parse("http://localhost:4173").unwrap();
        assert_eq!(out.as_str(), "http://localhost:4173/");
    }

    #[test]
    fn app_url_allows_loopback_http() {
        let out = SagaAppUrl::parse("http://127.0.0.1:4173").unwrap();
        assert_eq!(out.as_str(), "http://127.0.0.1:4173/");
        assert!(out.is_loopback());
    }

    #[test]
    fn app_url_identifies_localhost_over_https_as_loopback() {
        let out = SagaAppUrl::parse("https://localhost:4173").unwrap();
        assert!(out.is_loopback());
    }

    #[test]
    fn app_url_identifies_public_https_as_non_loopback() {
        let out = SagaAppUrl::parse("https://example.com/app").unwrap();
        assert!(!out.is_loopback());
    }

    #[test]
    fn app_url_rejects_non_local_http() {
        let err = SagaAppUrl::parse("http://example.com/app")
            .unwrap_err()
            .to_string();

        assert!(err.contains("requires HTTPS") || err.contains("only https"));
        assert!(SagaAppUrl::parse("http://127.0.0.2/app").is_err());
    }

    #[test]
    fn app_url_rejects_unsupported_scheme() {
        let err = SagaAppUrl::parse("ftp://example.com/app")
            .unwrap_err()
            .to_string();

        assert!(err.contains("unsupported app URL scheme") || err.contains("only https"));
    }

    #[test]
    fn app_url_rejects_relative_paths() {
        let err = SagaAppUrl::parse("/relative/path").unwrap_err().to_string();

        assert!(err.contains("invalid app url"));
    }
}
