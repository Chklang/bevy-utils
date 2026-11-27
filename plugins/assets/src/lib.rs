//! A Bevy plugin that loads a JSON asset manifest at startup and exposes a
//! virtual directory tree resource (`AssetFiles`) once loaded.
//! The goal is to load assets in wasm context
//! 
//! ## Features
//!
//! * **Batch Loading**: Declare all your assets in a single configuration file.
//! * **WASM Ready**: Bypasses directory-listing limitations on web targets.
//! * **Native Integration**: Works seamlessly with Bevy's built-in `AssetServer`.
//!
//! ## Quick Start
//!
//! Add the plugin to your Bevy `App`:
//!
//! ```no_run
//! use bevy::prelude::*;
//! use bevy_assets_manifest::AssetsManifestPlugin;
//!
//! fn main() {
//!     App::new()
//!         .add_plugins(DefaultPlugins)
//!         .add_plugins(AssetsManifestPlugin::new("assets/manifest.json"))
//!         .run();
//! }
//! ```
//!
//! ## Bevy Compatibility
//!
//! | Plugin Version | Bevy Version |
//! | :--- | :--- |
//! | `0.1.x` | `0.20` |
//!
//! ## License
//!
//! Licensed under either of:
//! * DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
//!

mod manifest;
mod systems;
mod tree;

pub use tree::{AssetDirectory, AssetFile, AssetFileType, AssetFiles, ListDirError};

use bevy::prelude::*;
use bevy_common_assets::json::JsonAssetPlugin;
use manifest::ManifestParsed;
use systems::{startup, wait_loading_manifest, ManifestConfig, ManifestHandle};

/// Represents the loading lifecycle of the asset manifest.
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ManifestState {
    #[default]
    Loading,
    Loaded,
}

/// Triggered once when the manifest has been parsed and [`AssetFiles`] is inserted.
#[derive(Event, Debug, Clone)]
pub struct AssetFilesReady;

/// Plugin responsible for loading and parsing the JSON asset manifest.
pub struct AssetsPlugin {
    /// Path to the JSON manifest relative to the Bevy `assets/` folder.
    pub manifest_path: String,
}

impl Default for AssetsPlugin {
    fn default() -> Self {
        Self {
            manifest_path: "manifest.json".to_owned(),
        }
    }
}

impl AssetsPlugin {
    /// Creates a new [`AssetsPlugin`] loading the manifest from a custom path.
    pub fn new(manifest_path: impl Into<String>) -> Self {
        Self {
            manifest_path: manifest_path.into(),
        }
    }
}

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ManifestConfig {
            path: self.manifest_path.clone(),
        })
        .init_state::<ManifestState>()
        .add_plugins(JsonAssetPlugin::<ManifestParsed>::new(&["json"]))
        .init_asset::<ManifestParsed>()
        .add_systems(Startup, startup)
        .add_systems(
            Update,
            wait_loading_manifest.run_if(resource_exists::<ManifestHandle>),
        );
    }
}
