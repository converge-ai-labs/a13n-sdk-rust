//! Upload bytes or a local file and register the resulting asset.
use crate::{
    Assets, Error, RawResponse, UploadFile,
    generated::models::{Asset, AssetCreate},
    workflow::request_key,
};
use bytes::Bytes;
use futures_util::future::BoxFuture;
use std::{
    future::IntoFuture,
    path::{Path, PathBuf},
    time::Duration,
};

pub enum AssetSource {
    Bytes(Bytes),
    Path(PathBuf),
}
impl From<Bytes> for AssetSource {
    fn from(value: Bytes) -> Self {
        Self::Bytes(value)
    }
}
impl From<Vec<u8>> for AssetSource {
    fn from(value: Vec<u8>) -> Self {
        Self::Bytes(value.into())
    }
}
impl From<PathBuf> for AssetSource {
    fn from(value: PathBuf) -> Self {
        Self::Path(value)
    }
}
impl From<&Path> for AssetSource {
    fn from(value: &Path) -> Self {
        Self::Path(value.into())
    }
}
impl From<&str> for AssetSource {
    fn from(value: &str) -> Self {
        Self::Path(value.into())
    }
}

impl Assets {
    /// Upload a file or bytes and create an asset for use in conversation input.
    pub fn upload(&self, source: impl Into<AssetSource>) -> AssetUploadRequest {
        AssetUploadRequest {
            assets: self.clone(),
            source: source.into(),
            filename: None,
            mime: None,
            key: None,
            timeout: None,
        }
    }
}
#[must_use = "a request must be awaited or sent"]
pub struct AssetUploadRequest {
    assets: Assets,
    source: AssetSource,
    filename: Option<String>,
    mime: Option<String>,
    key: Option<String>,
    timeout: Option<Duration>,
}
impl AssetUploadRequest {
    pub fn filename(mut self, value: impl Into<String>) -> Self {
        self.filename = Some(value.into());
        self
    }
    pub fn content_type(mut self, value: impl Into<String>) -> Self {
        self.mime = Some(value.into());
        self
    }
    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    pub fn timeout(mut self, value: Duration) -> Self {
        self.timeout = Some(value);
        self
    }
    pub async fn send_raw(self) -> Result<RawResponse<Asset>, Error> {
        let deadline = self
            .timeout
            .map(|timeout| tokio::time::Instant::now() + timeout);
        let work = async {
            let (filename, bytes) = match self.source {
                AssetSource::Bytes(bytes) => (
                    self.filename.ok_or(Error::MissingParameter("filename"))?,
                    bytes,
                ),
                AssetSource::Path(path) => {
                    let filename = self
                        .filename
                        .or_else(|| path.file_name()?.to_str().map(str::to_owned))
                        .ok_or(Error::MissingParameter("filename"))?;
                    let bytes = tokio::fs::read(path).await.map_err(Error::File)?;
                    (filename, bytes.into())
                }
            };
            let content_type = self
                .mime
                .unwrap_or_else(|| content_type(&filename).to_owned());
            let key = format!("{}:upload", request_key(self.key)?);
            let mut upload = self
                .assets
                .uploads()
                .create(UploadFile {
                    name: filename.clone(),
                    content_type,
                    body: bytes.into(),
                })
                .idempotency_key(key);
            if let Some(deadline) = deadline {
                upload =
                    upload.timeout(deadline.saturating_duration_since(tokio::time::Instant::now()));
            }
            let source = upload.await?;
            // Asset creation is natively replayable by (upload_id, name).
            self.assets
                .create(AssetCreate::new(filename, source.upload_id))
                .send_raw()
                .await
        };
        match deadline {
            Some(deadline) => tokio::time::timeout_at(deadline, work)
                .await
                .map_err(|_| Error::Timeout)?,
            None => work.await,
        }
    }
}
impl IntoFuture for AssetUploadRequest {
    type Output = Result<Asset, Error>;
    type IntoFuture = BoxFuture<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move { Ok(self.send_raw().await?.value) })
    }
}
fn content_type(name: &str) -> &'static str {
    match name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("txt" | "md") => "text/plain",
        Some("csv") => "text/csv",
        Some("html" | "htm") => "text/html",
        Some("json") => "application/json",
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("jpe" | "jpeg" | "jpg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}
