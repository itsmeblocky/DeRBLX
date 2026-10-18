use derblx_parser::{RbxlxDocument, RbxlxParser};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum number of entries stored in download history (matches browser extension `MAX_HISTORY_ITEMS = 50`).
pub const MAX_HISTORY_ITEMS: usize = 50;

/// High-level category of a detected Roblox asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetCategory {
    Image,
    Audio,
    Video,
    Roblox,
    Unknown,
}

impl AssetCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Roblox => "roblox",
            Self::Unknown => "unknown",
        }
    }
}

/// Result of inspecting an asset's magic bytes and HTTP `Content-Type` header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedAssetInfo {
    pub category: AssetCategory,
    pub format: String,
    pub mime_type: String,
}

impl DetectedAssetInfo {
    pub fn is_image(&self) -> bool {
        self.category == AssetCategory::Image || self.mime_type.starts_with("image/")
    }

    /// Returns the badge label & hex color used by the extension's history placeholder UI.
    pub fn placeholder_badge(&self) -> (&'static str, &'static str) {
        if self.mime_type.contains("audio/") {
            ("AUDIO", "#e83e8c")
        } else if self.mime_type.contains("video/") || self.format == "m3u8" {
            ("VIDEO", "#6f42c1")
        } else if self.format == "mesh" {
            ("MESH", "#fd7e14")
        } else if self.format == "rbxm" {
            ("MODEL", "#6c757d")
        } else if self.format == "rbxl" || self.format == "rbxlx" {
            ("PLACE", "#17a2b8")
        } else if self.mime_type.contains("json") {
            ("JSON", "#28a745")
        } else if self.mime_type.contains("text") || self.format == "txt" {
            ("TEXT", "#ffc107")
        } else if self.is_image() {
            ("IMAGE", "#00a2ff")
        } else {
            ("FILE", "#6c757d")
        }
    }
}

/// Nested asset reference discovered inside an XML or binary `.rbxm` / `.rbxl` wrapper
/// (e.g. a `Decal`, `Shirt`, `Pants`, `MeshPart`, or `Model` referencing underlying texture/mesh IDs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NestedAssetReference {
    pub asset_id: Option<u64>,
    pub raw_url: String,
}

/// Authentication configuration required by Roblox's Asset Delivery endpoints.
///
/// Since April 2, 2025, Roblox requires authentication on `assetdelivery.roblox.com` and
/// provides two official authentication mechanisms:
/// 1. **Open Cloud API Key (`x-api-key`)**: Calls `https://apis.roblox.com/asset-delivery-api/v1/assetId/{id}`
///    with `x-api-key: <key>`. Any user's API key with `assets:read` scope can download public/free assets
///    and assets owned by that user/group.
/// 2. **`.ROBLOSECURITY` Cookie**: Calls `https://assetdelivery.roblox.com/v2/assetId/{id}` (or
///    `https://assetdelivery.roblox.com/v1/asset/?id={id}`) with `Cookie: .ROBLOSECURITY=<token>` and
///    optional `Roblox-Place-Id: <place_id>`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RobloxAuthConfig {
    /// Open Cloud API key (`x-api-key` header for `apis.roblox.com/asset-delivery-api/v1/assetId/{id}`).
    pub open_cloud_api_key: Option<String>,
    /// `.ROBLOSECURITY` session cookie token for `assetdelivery.roblox.com/v2/assetId/{id}` and `/v1/asset/`.
    pub roblosecurity_cookie: Option<String>,
    /// Optional `Roblox-Place-Id` header (required by Roblox when downloading place-restricted audio/assets).
    pub place_id: Option<u64>,
    /// Custom `User-Agent` header (defaults to `"Roblox/WinInet"`).
    pub user_agent: String,
}

impl RobloxAuthConfig {
    pub fn new() -> Self {
        Self {
            open_cloud_api_key: None,
            roblosecurity_cookie: None,
            place_id: None,
            user_agent: "Roblox/WinInet".to_string(),
        }
    }

    /// Loads authentication credentials from environment variables (`ROBLOX_API_KEY`,
    /// `ROBLOSECURITY`, `ROBLOX_PLACE_ID`) or an optional `.env` file in the working directory.
    pub fn from_env() -> Self {
        let mut cfg = Self::new();

        // Check optional .env file first
        if let Ok(dotenv_content) = fs::read_to_string(".env") {
            for line in dotenv_content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim();
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    if val.is_empty() {
                        continue;
                    }
                    match key {
                        "ROBLOX_API_KEY" | "OPEN_CLOUD_API_KEY" => {
                            cfg.open_cloud_api_key = Some(val);
                        }
                        "ROBLOSECURITY" | "ROBLOX_COOKIE" => {
                            cfg.roblosecurity_cookie = Some(normalize_roblosecurity(&val));
                        }
                        "ROBLOX_PLACE_ID" => {
                            cfg.place_id = val.parse::<u64>().ok();
                        }
                        _ => {}
                    }
                }
            }
        }

        if let Ok(api_key) = env::var("ROBLOX_API_KEY").or_else(|_| env::var("OPEN_CLOUD_API_KEY"))
        {
            if !api_key.trim().is_empty() {
                cfg.open_cloud_api_key = Some(api_key.trim().to_string());
            }
        }
        if let Ok(cookie) = env::var("ROBLOSECURITY").or_else(|_| env::var("ROBLOX_COOKIE")) {
            if !cookie.trim().is_empty() {
                cfg.roblosecurity_cookie = Some(normalize_roblosecurity(cookie.trim()));
            }
        }
        if let Ok(pid) = env::var("ROBLOX_PLACE_ID") {
            if let Ok(parsed) = pid.trim().parse::<u64>() {
                cfg.place_id = Some(parsed);
            }
        }

        cfg
    }

    pub fn has_credentials(&self) -> bool {
        self.open_cloud_api_key.is_some() || self.roblosecurity_cookie.is_some()
    }
}

fn normalize_roblosecurity(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(stripped) = trimmed.strip_prefix(".ROBLOSECURITY=") {
        stripped.trim_end_matches(';').to_string()
    } else {
        trimmed.trim_end_matches(';').to_string()
    }
}

/// Sliding-window rate limiter (ported from the browser extension's `RATE_LIMIT`: 10 requests / 60s).
#[derive(Debug, Clone)]
pub struct AssetRateLimiter {
    pub max_requests: usize,
    pub time_window_ms: u64,
    requests_ms: Vec<u64>,
}

impl Default for AssetRateLimiter {
    fn default() -> Self {
        Self::new(10, 60_000)
    }
}

impl AssetRateLimiter {
    pub fn new(max_requests: usize, time_window_ms: u64) -> Self {
        Self {
            max_requests,
            time_window_ms,
            requests_ms: Vec::new(),
        }
    }

    pub fn is_rate_limited(&mut self) -> bool {
        let now = current_time_ms();
        self.is_rate_limited_at(now)
    }

    pub fn is_rate_limited_at(&mut self, now_ms: u64) -> bool {
        let window = self.time_window_ms;
        self.requests_ms
            .retain(|&ts| now_ms.saturating_sub(ts) < window);
        if self.requests_ms.len() >= self.max_requests {
            return true;
        }
        self.requests_ms.push(now_ms);
        false
    }

    pub fn reset(&mut self) {
        self.requests_ms.clear();
    }
}

/// Persistent download history item (ported from browser extension `history` items).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetHistoryEntry {
    pub id: u64,
    pub mime_type: String,
    pub format: String,
    pub category: AssetCategory,
    pub preview_url: Option<String>,
    pub saved_path: Option<String>,
    pub nested_asset_ids: Vec<u64>,
    pub timestamp_ms: u64,
}

/// Complete downloaded Roblox asset payload with detected format, magic-byte metadata, and nested references.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadedAsset {
    pub asset_id: u64,
    pub source_url: String,
    pub resolved_cdn_url: Option<String>,
    pub info: DetectedAssetInfo,
    pub bytes: Vec<u8>,
    pub nested_references: Vec<NestedAssetReference>,
    pub thumbnail_preview_url: Option<String>,
}

impl DownloadedAsset {
    pub fn suggested_filename(&self) -> String {
        format!("roblox_asset_{}.{}", self.asset_id, self.info.format)
    }

    pub fn save_to_dir<P: AsRef<Path>>(&self, dir: P) -> Result<PathBuf, String> {
        fs::create_dir_all(dir.as_ref())
            .map_err(|e| format!("Failed to create output directory {:?}: {e}", dir.as_ref()))?;
        let path = dir.as_ref().join(self.suggested_filename());
        fs::write(&path, &self.bytes)
            .map_err(|e| format!("Failed to write asset file {:?}: {e}", path))?;
        Ok(path)
    }

    /// If this asset is a Roblox place or model (`.rbxm`, `.rbxl`, `.rbxlx`), parses it into an `RbxlxDocument`.
    pub fn parse_as_roblox_document(&self) -> Result<RbxlxDocument, String> {
        RbxlxParser::parse_bytes(&self.bytes)
    }
}

/// Extracts a numeric Roblox Asset ID from any supported input format:
/// - `rbxassetid://123456789`
/// - `https://assetdelivery.roblox.com/v1/asset/?id=123456789` or `?id=123456789` / `&id=123456789`
/// - `https://www.roblox.com/catalog/123456789/...` or `library/123456789` or `store/asset/123456789`
/// - `https://apis.roblox.com/asset-delivery-api/v1/assetId/123456789`
/// - Plain numeric strings (`"1818"`, `"123456789"`)
pub fn extract_asset_id(input: &str) -> Option<u64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // 1. Try rbxassetid://(\d+)
    if let Some(idx) = trimmed.to_ascii_lowercase().find("rbxassetid://") {
        let after = &trimmed[idx + "rbxassetid://".len()..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(id) = digits.parse::<u64>() {
            return Some(id);
        }
    }

    // 2. Try ?id=(\d+) or &id=(\d+) in a URL
    let lower = trimmed.to_ascii_lowercase();
    for pat in ["?id=", "&id="] {
        if let Some(idx) = lower.find(pat) {
            let after = &trimmed[idx + pat.len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<u64>() {
                return Some(id);
            }
        }
    }

    // 3. Try URL path segments (/assetId/12345, /catalog/12345, /library/12345, /asset/12345)
    for seg in ["/assetid/", "/catalog/", "/library/", "/store/asset/", "/assets/"] {
        if let Some(idx) = lower.find(seg) {
            let after = &trimmed[idx + seg.len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<u64>() {
                return Some(id);
            }
        }
    }

    // 4. Plain numeric ID
    if trimmed.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(id) = trimmed.parse::<u64>() {
            if id > 0 {
                return Some(id);
            }
        }
    }

    None
}

/// Inspects the first bytes of an asset buffer and its optional HTTP `Content-Type` header
/// to determine the exact `AssetCategory`, file extension (`format`), and `mime_type`.
///
/// Ported directly from the browser extension's `detectRobloxAssetType` and `getFileExtension`.
pub fn detect_roblox_asset_type(bytes: &[u8], content_type: Option<&str>) -> DetectedAssetInfo {
    let len = bytes.len();

    // Check for PNG: 89 50 4E 47
    if len >= 4 && bytes[0..4] == [0x89, 0x50, 0x4E, 0x47] {
        return DetectedAssetInfo {
            category: AssetCategory::Image,
            format: "png".to_string(),
            mime_type: "image/png".to_string(),
        };
    }

    // Check for JPEG: FF D8 FF
    if len >= 3 && bytes[0..3] == [0xFF, 0xD8, 0xFF] {
        return DetectedAssetInfo {
            category: AssetCategory::Image,
            format: "jpg".to_string(),
            mime_type: "image/jpeg".to_string(),
        };
    }

    // Check for GIF: 47 49 46 38 ("GIF8")
    if len >= 4 && &bytes[0..4] == b"GIF8" {
        return DetectedAssetInfo {
            category: AssetCategory::Image,
            format: "gif".to_string(),
            mime_type: "image/gif".to_string(),
        };
    }

    // Check for RIFF container (WebP or WAV): 52 49 46 46 ("RIFF")
    if len > 12 && &bytes[0..4] == b"RIFF" {
        if &bytes[8..12] == b"WEBP" {
            return DetectedAssetInfo {
                category: AssetCategory::Image,
                format: "webp".to_string(),
                mime_type: "image/webp".to_string(),
            };
        }
        if &bytes[8..12] == b"WAVE" {
            return DetectedAssetInfo {
                category: AssetCategory::Audio,
                format: "wav".to_string(),
                mime_type: "audio/wav".to_string(),
            };
        }
    }

    // Check for MP3: 49 44 33 ("ID3") or MPEG frame sync (FF FB / FF F3 / FF F2)
    if (len >= 3 && &bytes[0..3] == b"ID3")
        || (len >= 2 && bytes[0] == 0xFF && matches!(bytes[1], 0xFB | 0xF3 | 0xF2))
    {
        return DetectedAssetInfo {
            category: AssetCategory::Audio,
            format: "mp3".to_string(),
            mime_type: "audio/mpeg".to_string(),
        };
    }

    // Check for OGG: 4F 67 67 53 ("OggS")
    if len >= 4 && &bytes[0..4] == b"OggS" {
        return DetectedAssetInfo {
            category: AssetCategory::Audio,
            format: "ogg".to_string(),
            mime_type: "audio/ogg".to_string(),
        };
    }

    // Check for MP4: "ftyp" at offset 0 or offset 4 (ISO BMFF header)
    if (len >= 4 && &bytes[0..4] == b"ftyp") || (len >= 8 && &bytes[4..8] == b"ftyp") {
        return DetectedAssetInfo {
            category: AssetCategory::Video,
            format: "mp4".to_string(),
            mime_type: "video/mp4".to_string(),
        };
    }

    // Check for HLS playlist (M3U8): 23 45 58 54 4D 33 55 ("#EXTM3U")
    if len >= 7 && &bytes[0..7] == b"#EXTM3U" {
        return DetectedAssetInfo {
            category: AssetCategory::Video,
            format: "m3u8".to_string(),
            mime_type: "application/vnd.apple.mpegurl".to_string(),
        };
    }

    // Check for Roblox 3D Mesh file: 76 65 72 73 69 6F 6E 20 ("version ")
    if len >= 8 && &bytes[0..8] == b"version " {
        return DetectedAssetInfo {
            category: AssetCategory::Roblox,
            format: "mesh".to_string(),
            mime_type: "application/octet-stream".to_string(),
        };
    }

    // Check for Roblox binary model/place file: 3C 72 6F 62 6C 6F 78 21 ("<roblox!")
    if len >= 8 && &bytes[0..8] == b"<roblox!" {
        return DetectedAssetInfo {
            category: AssetCategory::Roblox,
            format: "rbxm".to_string(),
            mime_type: "application/octet-stream".to_string(),
        };
    }

    // Check for Roblox XML place/model file: 3C 72 6F 62 6C 6F 78 ("<roblox") or 3C 3F 78 6D 6C ("<?xml")
    if (len >= 7 && &bytes[0..7] == b"<roblox") || (len >= 5 && &bytes[0..5] == b"<?xml") {
        return DetectedAssetInfo {
            category: AssetCategory::Roblox,
            format: "rbxl".to_string(),
            mime_type: "application/xml".to_string(),
        };
    }

    // Fallback based on HTTP Content-Type header
    if let Some(ct_raw) = content_type {
        let ct = ct_raw
            .split(';')
            .next()
            .unwrap_or(ct_raw)
            .trim()
            .to_ascii_lowercase();
        if let Some(sub) = ct.strip_prefix("image/") {
            let fmt = if sub == "jpeg" { "jpg" } else { sub };
            return DetectedAssetInfo {
                category: AssetCategory::Image,
                format: fmt.to_string(),
                mime_type: ct,
            };
        }
        if let Some(sub) = ct.strip_prefix("audio/") {
            let fmt = if sub == "mpeg" { "mp3" } else { sub };
            return DetectedAssetInfo {
                category: AssetCategory::Audio,
                format: fmt.to_string(),
                mime_type: ct,
            };
        }
        if let Some(sub) = ct.strip_prefix("video/") {
            return DetectedAssetInfo {
                category: AssetCategory::Video,
                format: sub.to_string(),
                mime_type: ct,
            };
        }
        let ext = get_file_extension(&ct);
        if ext != "rbxm" {
            return DetectedAssetInfo {
                category: if ext == "rbxl" {
                    AssetCategory::Roblox
                } else {
                    AssetCategory::Unknown
                },
                format: ext.to_string(),
                mime_type: ct,
            };
        }
    }

    DetectedAssetInfo {
        category: AssetCategory::Unknown,
        format: "rbxm".to_string(),
        mime_type: "application/octet-stream".to_string(),
    }
}

/// Maps a MIME type string to a file extension (ported from `getFileExtension` in the extension).
pub fn get_file_extension(content_type: &str) -> &'static str {
    match content_type.trim().to_ascii_lowercase().as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/wav" => "wav",
        "audio/ogg" => "ogg",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "application/vnd.apple.mpegurl" => "m3u8",
        "application/octet-stream" => "rbxm",
        "application/xml" | "binary/octet-stream" => "rbxl",
        "text/plain" => "txt",
        "application/json" => "json",
        _ => "rbxm",
    }
}

/// Scans a Roblox binary (`.rbxm`/`.rbxl`) or XML (`.rbxlx`/`.rbxmx`) asset buffer for nested
/// asset ID references (`http://www.roblox.com/asset/?id=...`, `rbxassetid://...`, `<url>...</url>`).
///
/// Ported from `createRobloxPreview` in the browser extension.
pub fn extract_nested_asset_references(bytes: &[u8]) -> Vec<NestedAssetReference> {
    let text = String::from_utf8_lossy(bytes);
    let mut results = Vec::new();
    let mut seen = HashSet::new();

    // 1. Extract <url>...</url> blocks in XML assets
    let mut scan = 0usize;
    while let Some(rel) = text[scan..].find("<url>") {
        let start = scan + rel + "<url>".len();
        if let Some(end_rel) = text[start..].find("</url>") {
            let raw_url = text[start..start + end_rel].trim().to_string();
            let id = extract_asset_id(&raw_url);
            let dedup_key = id
                .map(|v| format!("id:{v}"))
                .unwrap_or_else(|| raw_url.clone());
            if !raw_url.is_empty() && seen.insert(dedup_key) {
                results.push(NestedAssetReference {
                    asset_id: id,
                    raw_url,
                });
            }
            scan = start + end_rel + "</url>".len();
        } else {
            break;
        }
    }

    // 2. Scan for rbxassetid://\d+ and asset/?id=\d+ or Asset/?id=\d+ in binary/XML text
    let lower = text.to_ascii_lowercase();
    for pat in ["rbxassetid://", "asset/?id=", "asset?id="] {
        let mut pos = 0usize;
        while let Some(rel) = lower[pos..].find(pat) {
            let abs = pos + rel;
            let after = &text[abs + pat.len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(id) = digits.parse::<u64>() {
                let key = format!("id:{id}");
                if seen.insert(key) {
                    results.push(NestedAssetReference {
                        asset_id: Some(id),
                        raw_url: format!("https://assetdelivery.roblox.com/v1/asset/?id={id}"),
                    });
                }
            }
            pos = abs + pat.len() + digits.len().max(1);
        }
    }

    results
}

#[derive(Debug, Clone)]
pub struct AssetDownloader {
    pub auth: RobloxAuthConfig,
    pub rate_limiter: AssetRateLimiter,
    pub history: Vec<AssetHistoryEntry>,
    pub history_file: Option<PathBuf>,
    pub cache_dir: PathBuf,
}

impl Default for AssetDownloader {
    fn default() -> Self {
        Self::new(RobloxAuthConfig::from_env())
    }
}

impl AssetDownloader {
    pub fn new(auth: RobloxAuthConfig) -> Self {
        let mut downloader = Self {
            auth,
            rate_limiter: AssetRateLimiter::default(),
            history: Vec::new(),
            history_file: Some(PathBuf::from("asset_history.json")),
            cache_dir: PathBuf::from("downloaded_assets"),
        };
        downloader.load_history();
        downloader
    }

    pub fn with_roblosecurity(mut self, cookie: impl Into<String>) -> Self {
        self.auth.roblosecurity_cookie = Some(normalize_roblosecurity(&cookie.into()));
        self
    }

    pub fn with_open_cloud_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.auth.open_cloud_api_key = Some(api_key.into().trim().to_string());
        self
    }

    pub fn with_place_id(mut self, place_id: u64) -> Self {
        self.auth.place_id = Some(place_id);
        self
    }

    /// Downloads a Roblox asset by ID, `rbxassetid://`, or URL using authenticated Asset Delivery
    /// endpoints (Open Cloud `x-api-key` -> `.ROBLOSECURITY` v2 JSON location -> `.ROBLOSECURITY` v1),
    /// detects its exact file signature, extracts nested asset references, and records it in history.
    pub fn download_asset(&mut self, input: &str) -> Result<DownloadedAsset, String> {
        let asset_id = extract_asset_id(input).ok_or_else(|| {
            format!(
                "Invalid Asset ID input '{}': expected numeric ID, rbxassetid://, or Roblox asset URL",
                input
            )
        })?;

        if self.rate_limiter.is_rate_limited() {
            return Err(
                "Rate limit reached (max 10 requests per minute). Please wait before trying again."
                    .to_string(),
            );
        }

        let (bytes, content_type, source_url, resolved_cdn_url) =
            self.fetch_authenticated_asset_bytes(asset_id)?;

        let info = detect_roblox_asset_type(&bytes, content_type.as_deref());
        let nested_references = if info.category == AssetCategory::Roblox {
            extract_nested_asset_references(&bytes)
        } else {
            Vec::new()
        };

        let thumbnail_preview_url = if info.is_image() {
            Some(source_url.clone())
        } else {
            self.fetch_thumbnail_preview_url(asset_id).ok()
        };

        let asset = DownloadedAsset {
            asset_id,
            source_url,
            resolved_cdn_url,
            info: info.clone(),
            bytes,
            nested_references: nested_references.clone(),
            thumbnail_preview_url: thumbnail_preview_url.clone(),
        };

        let nested_ids: Vec<u64> = nested_references
            .iter()
            .filter_map(|r| r.asset_id)
            .collect();
        self.add_to_history(
            asset_id,
            &info.mime_type,
            &info.format,
            info.category,
            thumbnail_preview_url,
            None,
            nested_ids,
        );

        Ok(asset)
    }

    /// Downloads an asset AND automatically downloads any nested texture/mesh/sound assets
    /// referenced inside it (e.g. a `Decal` or `.rbxm` model pointing to a texture Asset ID).
    pub fn download_asset_with_dependencies(
        &mut self,
        input: &str,
    ) -> Result<Vec<DownloadedAsset>, String> {
        let primary = self.download_asset(input)?;
        let nested_ids: Vec<u64> = primary
            .nested_references
            .iter()
            .filter_map(|r| r.asset_id)
            .filter(|&id| id != primary.asset_id)
            .collect();

        let mut all = vec![primary];
        for child_id in nested_ids {
            if let Ok(child_asset) = self.download_asset(&child_id.to_string()) {
                all.push(child_asset);
            }
        }
        Ok(all)
    }

    /// Queries Roblox's Thumbnail API (`https://thumbnails.roblox.com/v1/assets`) for a 250x250 PNG preview URL
    /// (ported from `fetchTexturePreview` in the browser extension).
    pub fn fetch_thumbnail_preview_url(&self, asset_id: u64) -> Result<String, String> {
        let url = format!(
            "https://thumbnails.roblox.com/v1/assets?assetIds={asset_id}&size=250x250&format=Png&isCircular=false"
        );
        let (body, _ct, status) = self.execute_curl_request(&url, &[])?;
        if status != 200 {
            return Err(format!("Thumbnail API returned HTTP {status}"));
        }
        let json: serde_json::Value =
            serde_json::from_slice(&body).map_err(|e| format!("Invalid Thumbnail JSON: {e}"))?;
        let image_url = json
            .get("data")
            .and_then(|d| d.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("imageUrl"))
            .and_then(|u| u.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Thumbnail not available for asset".to_string())?;
        Ok(image_url.to_string())
    }

    fn fetch_authenticated_asset_bytes(
        &self,
        asset_id: u64,
    ) -> Result<(Vec<u8>, Option<String>, String, Option<String>), String> {
        let mut errors = Vec::new();

        // Strategy 1: Open Cloud API Key (`https://apis.roblox.com/asset-delivery-api/v1/assetId/{id}`)
        if let Some(ref api_key) = self.auth.open_cloud_api_key {
            let open_cloud_url =
                format!("https://apis.roblox.com/asset-delivery-api/v1/assetId/{asset_id}");
            let mut headers = vec![
                format!("x-api-key: {api_key}"),
                "Accept: application/json, */*".to_string(),
            ];
            if let Some(pid) = self.auth.place_id {
                headers.push(format!("Roblox-Place-Id: {pid}"));
            }
            match self.fetch_via_metadata_or_direct(&open_cloud_url, &headers) {
                Ok((bytes, ct, cdn)) => {
                    return Ok((bytes, ct, open_cloud_url, cdn));
                }
                Err(e) => errors.push(format!("OpenCloud API: {e}")),
            }
        }

        // Strategy 2: .ROBLOSECURITY Cookie via AssetDelivery v2 (`https://assetdelivery.roblox.com/v2/assetId/{id}`)
        if let Some(ref cookie) = self.auth.roblosecurity_cookie {
            let v2_url = format!("https://assetdelivery.roblox.com/v2/assetId/{asset_id}");
            let mut headers = vec![
                format!("Cookie: .ROBLOSECURITY={cookie}"),
                format!("User-Agent: {}", self.auth.user_agent),
                "Accept: application/json".to_string(),
            ];
            if let Some(pid) = self.auth.place_id {
                headers.push(format!("Roblox-Place-Id: {pid}"));
            }
            match self.fetch_via_metadata_or_direct(&v2_url, &headers) {
                Ok((bytes, ct, cdn)) => {
                    return Ok((bytes, ct, v2_url, cdn));
                }
                Err(e) => errors.push(format!("AssetDelivery v2 (Cookie): {e}")),
            }
        }

        // Strategy 3: AssetDelivery v1 (`https://assetdelivery.roblox.com/v1/asset/?id={id}`)
        {
            let v1_url = format!("https://assetdelivery.roblox.com/v1/asset/?id={asset_id}");
            let mut headers = vec![format!("User-Agent: {}", self.auth.user_agent)];
            if let Some(ref cookie) = self.auth.roblosecurity_cookie {
                headers.push(format!("Cookie: .ROBLOSECURITY={cookie}"));
            }
            if let Some(pid) = self.auth.place_id {
                headers.push(format!("Roblox-Place-Id: {pid}"));
            }
            match self.fetch_via_metadata_or_direct(&v1_url, &headers) {
                Ok((bytes, ct, cdn)) => {
                    return Ok((bytes, ct, v1_url, cdn));
                }
                Err(e) => errors.push(format!("AssetDelivery v1: {e}")),
            }
        }

        let auth_hint = if !self.auth.has_credentials() {
            " (Note: Since April 2025 Roblox requires authentication for AssetDelivery. Set ROBLOSECURITY or ROBLOX_API_KEY in your environment or .env file)"
        } else {
            ""
        };

        Err(format!(
            "Failed to download asset {asset_id}: {}{}",
            errors.join(" | "),
            auth_hint
        ))
    }

    fn fetch_via_metadata_or_direct(
        &self,
        url: &str,
        headers: &[String],
    ) -> Result<(Vec<u8>, Option<String>, Option<String>), String> {
        let (body, content_type, status) = self.execute_curl_request(url, headers)?;
        if status == 401 || status == 403 {
            let msg = String::from_utf8_lossy(&body);
            return Err(format!("HTTP {status} Unauthorized/Forbidden: {msg}"));
        }
        if status < 200 || status >= 300 {
            return Err(format!("HTTP {status}"));
        }

        // Check if the response is a JSON metadata envelope with `location` or `locations[0].location`
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&body) {
            if let Some(err_arr) = json.get("errors").and_then(|e| e.as_array()) {
                if let Some(first_err) = err_arr.first() {
                    let msg = first_err
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("Unknown Roblox API error");
                    return Err(msg.to_string());
                }
            }

            let cdn_location = json
                .get("location")
                .and_then(|l| l.as_str())
                .or_else(|| {
                    json.get("locations")
                        .and_then(|arr| arr.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|item| item.get("location"))
                        .and_then(|l| l.as_str())
                })
                .map(|s| s.to_string());

            if let Some(cdn_url) = cdn_location {
                // Fetch raw asset binary from signed CDN URL (do not forward .ROBLOSECURITY to CDN)
                let (cdn_bytes, cdn_ct, cdn_status) = self.execute_curl_request(&cdn_url, &[])?;
                if cdn_status >= 200 && cdn_status < 300 && !cdn_bytes.is_empty() {
                    return Ok((cdn_bytes, cdn_ct, Some(cdn_url)));
                } else {
                    return Err(format!("CDN fetch failed with HTTP {cdn_status}"));
                }
            }
        }

        if body.is_empty() {
            return Err("Empty response body".to_string());
        }

        Ok((body, content_type, None))
    }

    fn execute_curl_request(
        &self,
        url: &str,
        headers: &[String],
    ) -> Result<(Vec<u8>, Option<String>, u16), String> {
        let mut cmd = Command::new("curl");
        cmd.arg("-sS")
            .arg("-L")
            .arg("--compressed")
            .arg("-w")
            .arg("\n__DERBLX_META__:%{http_code}|%{content_type}");

        for h in headers {
            cmd.arg("-H").arg(h);
        }
        cmd.arg(url);

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to execute OS curl command: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("curl error: {}", stderr.trim()));
        }

        let marker = b"\n__DERBLX_META__:";
        if let Some(pos) = find_last_subslice(&output.stdout, marker) {
            let body = output.stdout[..pos].to_vec();
            let meta_str =
                String::from_utf8_lossy(&output.stdout[pos + marker.len()..]).into_owned();
            let mut parts = meta_str.trim().splitn(2, '|');
            let status = parts
                .next()
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(200);
            let ct = parts
                .next()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            Ok((body, ct, status))
        } else {
            Ok((output.stdout, None, 200))
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_to_history(
        &mut self,
        asset_id: u64,
        mime_type: &str,
        format: &str,
        category: AssetCategory,
        preview_url: Option<String>,
        saved_path: Option<String>,
        nested_asset_ids: Vec<u64>,
    ) {
        self.history.retain(|item| item.id != asset_id);
        self.history.insert(
            0,
            AssetHistoryEntry {
                id: asset_id,
                mime_type: mime_type.to_string(),
                format: format.to_string(),
                category,
                preview_url,
                saved_path,
                nested_asset_ids,
                timestamp_ms: current_time_ms(),
            },
        );
        if self.history.len() > MAX_HISTORY_ITEMS {
            self.history.truncate(MAX_HISTORY_ITEMS);
        }
        self.save_history();
    }

    pub fn remove_from_history(&mut self, asset_id: u64) {
        self.history.retain(|item| item.id != asset_id);
        self.save_history();
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save_history();
    }

    pub fn load_history(&mut self) {
        let Some(ref path) = self.history_file else {
            return;
        };
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<Vec<AssetHistoryEntry>>(&content) {
                self.history = parsed;
            }
        }
    }

    pub fn save_history(&self) {
        let Some(ref path) = self.history_file else {
            return;
        };
        if let Ok(json) = serde_json::to_string_pretty(&self.history) {
            let _ = fs::write(path, json);
        }
    }
}

fn find_last_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .rev()
        .find(|&i| &haystack[i..i + needle.len()] == needle)
}

fn current_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
