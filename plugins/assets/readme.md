# bevy_asset_manifest

A lightweight, idiomatic [Bevy](https://bevyengine.org) plugin that loads a JSON asset manifest at startup and exposes a queryable virtual directory tree (`AssetFiles`).

Designed for platforms where runtime filesystem directory listing is unavailable or restricted (such as **WASM / Web**, **Android**, or packed archives), allowing your game to inspect available assets, browse virtual folders, and check file sizes dynamically.

## Features

- **Virtual Directory Tree**: Converts flat JSON file paths into a nested `AssetDirectory` / `AssetFile` hierarchy.
- **Directory Listing API**: Browse folders using `AssetFiles::list_dir("path/to/folder")` with detailed error handling (`ListDirError`).
- **Bevy Lifecycle Integration**: Exposes a `ManifestState` (`Loading` / `Loaded`) and triggers an `AssetFilesReady` observer event once parsing completes.
- **Automatic Memory Cleanup**: Frees the raw parsed JSON asset and temporary handles from memory as soon as the tree is built.
- **Configurable Path**: Load from `"manifest.json"` by default or specify any custom path inside your `assets/` directory.

## Compatibility

| `bevy` | `bevy_common_assets` | `bevy_asset_manifest` |
| :--- | :--- | :--- |
| `0.20` | `0.16` *(or compatible 0.20 release)* | `0.1.0` |

## Installation

Add the dependencies to your `Cargo.toml`:

```toml
[dependencies]
bevy = "0.20"
bevy_common_assets = { version = "0.16", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
thiserror = "2.0"
```

*(If using this crate directly from GitHub)*:

```toml
[dependencies]
bevy_asset_manifest = { git = "https://github.com" }
```

## Expected `manifest.json` Format

Place a `manifest.json` file inside your Bevy `assets/` folder mapping relative asset paths to their metadata:

```json
{
  "textures/player/idle.png": {
    "size": 4096
  },
  "textures/player/run.png": {
    "size": 8192
  },
  "audio/theme.ogg": {
    "size": 1048576
  }
}
```

## Quick Start

### 1. Register the Plugin

```rust
use bevy::prelude::*;
use bevy_asset_manifest::{AssetFiles, AssetFilesReady, AssetFileType, AssetsPlugin, ManifestState};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // Loads "assets/manifest.json" by default
        .add_plugins(AssetsPlugin::default())
        // Or specify a custom path:
        // .add_plugins(AssetsPlugin::new("data/custom_manifest.json"))
        .add_observer(on_manifest_ready)
        .add_systems(Update, browse_assets.run_if(in_state(ManifestState::Loaded)))
        .run();
}
```

### 2. React to `AssetFilesReady` (Observer)

```rust
fn on_manifest_ready(_trigger: Trigger<AssetFilesReady>, asset_files: Res<AssetFiles>) {
    match asset_files.list_dir("textures/player") {
        Ok(entries) => {
            for entry in entries {
                match entry {
                    AssetFileType::File(file) => {
                        info!("Found file: {} ({} bytes)", file.name(), file.size());
                    }
                    AssetFileType::Directory(dir) => {
                        info!("Found subdirectory: {}", dir.name());
                    }
                }
            }
        }
        Err(err) => error!("Failed to list directory: {err}"),
    }
}
```

### 3. Or Query `AssetFiles` in `ManifestState::Loaded` Systems

```rust
fn browse_assets(asset_files: Res<AssetFiles>) {
    // List root entries using "" or "."
    if let Ok(root_entries) = asset_files.list_dir(".") {
        // ...
    }
}
```

## License
Licensed under the [WTFPL](../../LICENSE).

## How tu execute tests
Run `cargo test -p bevy_assets_manifest --test integration_test`