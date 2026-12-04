//! Locating the assets that ship with the original game.
//!
//! The port never copies the original files into the repository.  It looks for
//! the `StreamingAssets` folder of a local *Yandere Simulator* installation and
//! reads the files in place.  JSON, portraits, music and the other plain files
//! in that folder can be consumed directly; Unity's serialized assets need an
//! extraction step first (see `ASSETS.md`).

use std::path::{Path, PathBuf};

use bevy::prelude::*;

/// The original `StreamingAssets` folder, when one is available.
#[derive(Resource, Debug, Clone, Default)]
pub struct GameAssets {
    streaming_assets: Option<PathBuf>,
}

impl GameAssets {
    pub fn discover() -> Self {
        Self {
            streaming_assets: discover_streaming_assets(),
        }
    }

    /// Root of the original `StreamingAssets` folder.
    pub fn streaming_assets(&self) -> Option<&Path> {
        self.streaming_assets.as_deref()
    }

    /// `Portraits/Student_<id>.png`, as used by the inspection HUD.
    pub fn portrait_path(&self, student_id: usize) -> Option<PathBuf> {
        let path = self
            .streaming_assets
            .as_ref()?
            .join("Portraits")
            .join(format!("Student_{student_id}.png"));
        path.is_file().then_some(path)
    }
}

/// Inserts [`GameAssets`] and reports which install the port found.
pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        let assets = GameAssets::discover();
        match assets.streaming_assets() {
            Some(root) => info!("Original assets: {}", root.display()),
            None => warn!(
                "Original StreamingAssets not found; using the bundled demo data. \
                 Set YANDERE_STREAMING_ASSETS to a YandereSimulator_Data/StreamingAssets folder."
            ),
        }
        app.insert_resource(assets);
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
}

fn discover_streaming_assets() -> Option<PathBuf> {
    if let Some(path) = env_path("YANDERE_STREAMING_ASSETS") {
        return Some(path);
    }

    // Accept the JSON override too, so an existing setup keeps working.
    if let Some(json) = env_path("YANDERE_JSON_PATH") {
        if json
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("JSON"))
        {
            if let Some(parent) = json.parent() {
                if parent.join("Portraits").is_dir() {
                    return Some(parent.to_path_buf());
                }
            }
        }
    }

    const GAME: &str = "YandereSimulator/YandereSimulator_Data/StreamingAssets";
    const BUNDLED: &str = "rust/assets/StreamingAssets";
    let mut candidates = Vec::new();

    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(GAME));
        candidates.push(cwd.join("..").join(GAME));
        candidates.push(cwd.join(BUNDLED));
        candidates.push(cwd.join("assets/StreamingAssets"));
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1) {
            candidates.push(ancestor.join(GAME));
            candidates.push(ancestor.join(BUNDLED));
            candidates.push(ancestor.join("assets/StreamingAssets"));
        }
    }

    candidates.into_iter().find(|path| path.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_path_only_returns_existing_files() {
        let root = std::env::temp_dir().join(format!(
            "openyandere-assets-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let portraits = root.join("Portraits");
        std::fs::create_dir_all(&portraits).unwrap();
        std::fs::write(portraits.join("Student_7.png"), b"not a real png").unwrap();

        let assets = GameAssets {
            streaming_assets: Some(root.clone()),
        };
        assert_eq!(
            assets.portrait_path(7),
            Some(portraits.join("Student_7.png"))
        );
        assert_eq!(assets.portrait_path(8), None);

        std::fs::remove_dir_all(root).unwrap();
    }
}
