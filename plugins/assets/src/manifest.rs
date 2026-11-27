use bevy::{platform::collections::HashMap, prelude::*};
use serde::Deserialize;

use super::tree::{AssetFile, AssetFiles};

/// Raw JSON representation mapping relative file paths to their metadata.
#[derive(Asset, TypePath, Deserialize, Deref, DerefMut)]
#[serde(transparent)]
pub(super) struct ManifestParsed(pub HashMap<String, ManifestParsedEntry>);

/// Metadata entry for a single asset in the raw JSON manifest.
#[derive(Deserialize)]
pub(super) struct ManifestParsedEntry {
    pub size: u64,
}

impl From<&ManifestParsed> for AssetFiles {
    fn from(manifest: &ManifestParsed) -> Self {
        let mut asset_files = AssetFiles::new();

        for (path, entry) in &manifest.0 {
            if path.is_empty() {
                continue;
            }

            let mut current_dir = asset_files.root_mut();
            let mut parts = path.split('/').filter(|p| !p.is_empty()).peekable();

            while let Some(part) = parts.next() {
                if parts.peek().is_none() {
                    current_dir.push_file(AssetFile::new(part.to_owned(), entry.size));
                } else {
                    current_dir = current_dir.get_or_create_dir(part);
                }
            }
        }

        asset_files
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::AssetFileType; // Ajustez le chemin d'import selon votre hiérarchie de modules

    /// Helper to build a ManifestParsed from a list of (path, size) tuples.
    fn create_manifest(entries: Vec<(&str, u64)>) -> ManifestParsed {
        let mut map = HashMap::new();
        for (path, size) in entries {
            map.insert(path.to_string(), ManifestParsedEntry { size });
        }
        ManifestParsed(map)
    }

    /// Helper to find a file by name in a slice of AssetFileType and assert its size.
    fn assert_file_exists(entries: &[AssetFileType], expected_name: &str, expected_size: u64) {
        let found = entries.iter().find_map(|entry| match entry {
            AssetFileType::File(f) if f.name() == expected_name => Some(f),
            _ => None,
        });

        let file = found.unwrap_or_else(|| panic!("Expected file '{}' not found", expected_name));
        assert_eq!(file.size(), expected_size, "Size mismatch for '{}'", expected_name);
    }

    #[test]
    fn test_empty_manifest() {
        let manifest = create_manifest(vec![]);
        let asset_files = AssetFiles::from(&manifest);

        assert!(asset_files.list_dir("").unwrap().is_empty());
        assert!(asset_files.list_dir(".").unwrap().is_empty());
    }

    #[test]
    fn test_ignores_empty_and_slash_only_paths() {
        let manifest = create_manifest(vec![("", 100), ("/", 200), ("///", 300)]);
        let asset_files = AssetFiles::from(&manifest);

        assert!(asset_files.list_dir("").unwrap().is_empty());
    }

    #[test]
    fn test_root_level_files() {
        let manifest = create_manifest(vec![("icon.png", 1024), ("config.json", 512)]);
        let asset_files = AssetFiles::from(&manifest);

        let root_entries = asset_files.list_dir("").unwrap();
        assert_eq!(root_entries.len(), 2);

        assert_file_exists(root_entries, "icon.png", 1024);
        assert_file_exists(root_entries, "config.json", 512);
    }

    #[test]
    fn test_nested_directories_and_shared_folders() {
        let manifest = create_manifest(vec![
            ("textures/ui/button.png", 2048),
            ("textures/ui/panel.png", 4096),
            ("textures/characters/hero.png", 8192),
            ("audio/bgm/theme.ogg", 16384),
        ]);

        let asset_files = AssetFiles::from(&manifest);

        // Root should contain only "textures" and "audio" directories
        let root_entries = asset_files.list_dir("").unwrap();
        assert_eq!(root_entries.len(), 2);

        // Verify "textures" has 2 subdirectories ("ui" and "characters")
        let textures_entries = asset_files.list_dir("textures").unwrap();
        assert_eq!(textures_entries.len(), 2);

        // Verify "textures/ui" files
        let ui_entries = asset_files.list_dir("textures/ui").unwrap();
        assert_eq!(ui_entries.len(), 2);
        assert_file_exists(ui_entries, "button.png", 2048);
        assert_file_exists(ui_entries, "panel.png", 4096);

        // Verify "textures/characters" files
        let chars_entries = asset_files.list_dir("textures/characters").unwrap();
        assert_eq!(chars_entries.len(), 1);
        assert_file_exists(chars_entries, "hero.png", 8192);

        // Verify "audio/bgm" files
        let bgm_entries = asset_files.list_dir("audio/bgm").unwrap();
        assert_eq!(bgm_entries.len(), 1);
        assert_file_exists(bgm_entries, "theme.ogg", 16384);
    }

    #[test]
    fn test_normalizes_redundant_slashes() {
        let manifest = create_manifest(vec![
            ("/leading/slash.txt", 10),
            ("trailing/slash/", 20),
            ("multiple///slashes//file.bin", 30),
        ]);

        let asset_files = AssetFiles::from(&manifest);

        // "/leading/slash.txt" -> leading -> slash.txt
        let leading = asset_files.list_dir("leading").unwrap();
        assert_eq!(leading.len(), 1);
        assert_file_exists(leading, "slash.txt", 10);

        // "trailing/slash/" -> trailing -> slash (treated as a file)
        let trailing = asset_files.list_dir("trailing").unwrap();
        assert_eq!(trailing.len(), 1);
        assert_file_exists(trailing, "slash", 20);

        // "multiple///slashes//file.bin" -> multiple -> slashes -> file.bin
        let slashes = asset_files.list_dir("multiple/slashes").unwrap();
        assert_eq!(slashes.len(), 1);
        assert_file_exists(slashes, "file.bin", 30);
    }

    #[test]
    fn test_json_deserialization_and_conversion() {
        let json_data = r#"{
            "models/player.glb": { "size": 50000 },
            "readme.md": { "size": 120 }
        }"#;

        let manifest: ManifestParsed =
            serde_json::from_str(json_data).expect("Failed to parse JSON");
        let asset_files = AssetFiles::from(&manifest);

        let root = asset_files.list_dir("").unwrap();
        assert_eq!(root.len(), 2);
        assert_file_exists(root, "readme.md", 120);

        let models = asset_files.list_dir("models").unwrap();
        assert_eq!(models.len(), 1);
        assert_file_exists(models, "player.glb", 50000);
    }
}
