//! Example CLI utility to scan the `assets/` folder and generate `assets/manifest.json`.
//!
//! You can use it in a "build.rs" for your project

use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
struct AssetMetadata {
    size: u64,
}

fn main() {
    let assets_dir = Path::new("assets");
    let manifest_path = assets_dir.join("manifest.json");

    println!("cargo:rerun-if-changed=assets");

    // BTreeMap garantit un ordre déterministe des clés dans le JSON
    let mut manifest: BTreeMap<String, AssetMetadata> = BTreeMap::new();
    if assets_dir.exists() {
        visit_dirs(assets_dir, assets_dir, &mut manifest);
    }

    let json = serde_json::to_string_pretty(&manifest)
        .expect("Échec de la sérialisation du manifest.json");

    let current_content = fs::read_to_string(&manifest_path).unwrap_or_default();
    if current_content != json {
        fs::write(&manifest_path, json).expect("Échec de l'écriture de assets/manifest.json");
    }
}

fn visit_dirs(base: &Path, dir: &Path, manifest: &mut BTreeMap<String, AssetMetadata>) {
    let Ok(entries) = fs::read_dir(dir) else { return };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_dirs(base, &path, manifest);
        } else if path.is_file() {
            if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                if file_name == "manifest.json" || file_name.starts_with('.') {
                    continue;
                }
            }

            if let (Ok(rel_path), Ok(metadata)) = (path.strip_prefix(base), entry.metadata()) {
                let normalized = rel_path.to_string_lossy().replace('\\', "/");
                manifest.insert(
                    normalized,
                    AssetMetadata {
                        size: metadata.len(),
                    },
                );
            }
        }
    }
}
