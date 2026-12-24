// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real PNG/WebP/JPEG texture and UI icon loader reading KrunkNative assets directly.

use std::fmt;
use std::path::{Path, PathBuf};

/// Decoded RGBA8 pixel buffer ready for GPU upload or software inspection.
#[derive(Debug, Clone)]
pub struct RgbaImageData {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug)]
pub enum TexError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Decode {
        path: PathBuf,
        source: image::ImageError,
    },
    NotFound(String),
}

impl fmt::Display for TexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TexError::Io { path, source } => {
                write!(f, "failed to read image '{}': {}", path.display(), source)
            }
            TexError::Decode { path, source } => {
                write!(f, "failed to decode image '{}': {}", path.display(), source)
            }
            TexError::NotFound(msg) => write!(f, "texture not found: {}", msg),
        }
    }
}

impl std::error::Error for TexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TexError::Io { source, .. } => Some(source),
            TexError::Decode { source, .. } => Some(source),
            TexError::NotFound(_) => None,
        }
    }
}

/// Root directory containing real KrunkNative assets (`KR_ASSETS_DIR`, `KRUNKER_NATIVE_ASSETS_DIR`, or default).
pub fn native_assets_dir() -> PathBuf {
    resolve_native_assets_dir(
        std::env::var_os("KR_ASSETS_DIR").as_deref(),
        std::env::var_os("KRUNKER_NATIVE_ASSETS_DIR").as_deref(),
    )
}

/// Resolve the asset root with precedence: `KR_ASSETS_DIR` > `KRUNKER_NATIVE_ASSETS_DIR` > default.
pub fn resolve_native_assets_dir(
    kr_assets_dir: Option<&std::ffi::OsStr>,
    legacy_assets_dir: Option<&std::ffi::OsStr>,
) -> PathBuf {
    kr_assets_dir
        .filter(|s| !s.is_empty())
        .or_else(|| legacy_assets_dir.filter(|s| !s.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/home/dev/src/KrunkNative/assets"))
}

/// Directory containing real KrunkNative UI images (`KRUNKER_NATIVE_UI_IMG_DIR` or default) (`logo_10.webp.png`, `logo_6.png`, etc.).
pub fn native_ui_img_dir() -> PathBuf {
    std::env::var_os("KRUNKER_NATIVE_UI_IMG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/home/dev/src/KrunkNative/ui/img"))
}

/// Load any PNG, WebP, or JPEG file into tightly packed RGBA8 pixels.
pub fn load_image_rgba(path: &Path) -> Result<RgbaImageData, TexError> {
    let bytes = std::fs::read(path).map_err(|source| TexError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let img = image::load_from_memory(&bytes)
        .map_err(|source| TexError::Decode {
            path: path.to_path_buf(),
            source,
        })?
        .to_rgba8();
    let (width, height) = img.dimensions();
    Ok(RgbaImageData {
        width,
        height,
        rgba: img.into_raw(),
    })
}

/// Load a map surface texture from `<assets>/textures/<name>` (e.g. `"wall_0.png"`, `"floor_0.png"`).
pub fn load_map_texture(name: &str) -> Result<RgbaImageData, TexError> {
    let textures_dir = native_assets_dir().join("textures");
    let direct = textures_dir.join(name);
    if direct.is_file() {
        return load_image_rgba(&direct);
    }
    if !name.contains('.') {
        let with_png = textures_dir.join(format!("{name}.png"));
        if with_png.is_file() {
            return load_image_rgba(&with_png);
        }
    }
    Err(TexError::NotFound(format!(
        "map texture '{}' under '{}'",
        name,
        textures_dir.display()
    )))
}

/// Load a weapon icon/texture from `<assets>/textures/weapons/icon_<weapon_id>.png`
/// or `<assets>/textures/weapons/weapon_<weapon_id>.png`.
pub fn load_weapon_texture(weapon_id: i32) -> Result<RgbaImageData, TexError> {
    let dir = native_assets_dir().join("textures").join("weapons");
    let candidates = [
        dir.join(format!("weapon_{weapon_id}.png")),
        dir.join(format!("icon_{weapon_id}.png")),
    ];
    for path in &candidates {
        if path.is_file() {
            return load_image_rgba(path);
        }
    }
    Err(TexError::NotFound(format!(
        "weapon texture for id {} under '{}'",
        weapon_id,
        dir.display()
    )))
}

/// Load a class icon from `<assets>/textures/classes/icon_<class_id>.png`.
pub fn load_class_icon(class_id: i32) -> Result<RgbaImageData, TexError> {
    let path = native_assets_dir()
        .join("textures")
        .join("classes")
        .join(format!("icon_{class_id}.png"));
    if path.is_file() {
        return load_image_rgba(&path);
    }
    Err(TexError::NotFound(format!(
        "class icon for id {} at '{}'",
        class_id,
        path.display()
    )))
}

/// Load a UI icon or logo by relative path or filename across:
/// - `<assets>/<name>` (e.g. `"img/timer.png"`, `"textures/ammo_0.png"`)
/// - `<assets>/img/<name>` (e.g. `"timer.png"`, `"hp_0.png"`)
/// - `<assets>/textures/<name>` (e.g. `"ammo_0.png"`)
/// - `<ui_img>/<name>` (e.g. `"logo_10.webp.png"`, `"logo_6.png"`)
pub fn load_ui_icon(name: &str) -> Result<RgbaImageData, TexError> {
    let assets = native_assets_dir();
    let ui_img = native_ui_img_dir();
    let trimmed = name.strip_prefix("ui/img/").unwrap_or(name);
    let mut candidates = vec![
        assets.join(name),
        assets.join("img").join(name),
        assets.join("textures").join(name),
        ui_img.join(trimmed),
    ];
    if let Some(webp) = trimmed.strip_suffix(".png").filter(|s| s.ends_with(".webp")) {
        candidates.push(assets.join("img").join(webp));
        candidates.push(ui_img.join(webp));
    }
    for path in &candidates {
        if path.is_file() {
            return load_image_rgba(path);
        }
    }
    Err(TexError::NotFound(format!(
        "UI icon '{}' under '{}' or '{}'",
        name,
        assets.display(),
        ui_img.display()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn resolve_native_assets_dir_precedence() {
        assert_eq!(
            resolve_native_assets_dir(
                Some(OsStr::new("/opt/kr/assets")),
                Some(OsStr::new("/opt/legacy/assets")),
            ),
            PathBuf::from("/opt/kr/assets")
        );
        assert_eq!(
            resolve_native_assets_dir(
                Some(OsStr::new("")),
                Some(OsStr::new("/opt/legacy/assets")),
            ),
            PathBuf::from("/opt/legacy/assets")
        );
        assert_eq!(
            resolve_native_assets_dir(None, Some(OsStr::new("/opt/legacy/assets"))),
            PathBuf::from("/opt/legacy/assets")
        );
        assert_eq!(
            resolve_native_assets_dir(None, None),
            PathBuf::from("/home/dev/src/KrunkNative/assets")
        );
    }
}
