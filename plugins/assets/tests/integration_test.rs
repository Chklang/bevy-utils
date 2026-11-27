use std::time::Duration;

use bevy::{
    asset::io::{AssetSourceBuilder, AssetSourceId, memory::Dir},
    prelude::*,
    state::app::StatesPlugin,
};
use bevy_assets_manifest::{
    AssetFileType, AssetFiles, AssetFilesReady, AssetsPlugin, ManifestState,
};

/// Resource used to verify inside the test that the observer was triggered.
#[derive(Resource, Default)]
struct ReadyEventTriggered(bool);

#[test]
fn test_manifest_loading_and_tree_query() {
    // 1. Create an in-memory virtual filesystem containing a mock manifest.json
    let dir = Dir::default();
    let json_content = br#"{
        "textures/player/idle.png": { "size": 2048 },
        "textures/player/run.png": { "size": 4096 },
        "audio/bgm.ogg": { "size": 102400 }
    }"#;
    dir.insert_asset("manifest.json".as_ref(), json_content);

    // 2. Build a minimal headless Bevy App
    let mut app = App::new();

    // Register the in-memory asset source as the default source BEFORE AssetPlugin
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || {
            Box::new(bevy::asset::io::memory::MemoryAssetReader { root: dir.clone() })
        }),
    );

    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        StatesPlugin,
        AssetsPlugin::default(),
    ));

    // Track whether the AssetFilesReady observer fires
    app.init_resource::<ReadyEventTriggered>();
    app.add_observer(
        |_trigger: On<AssetFilesReady>, mut triggered: ResMut<ReadyEventTriggered>| {
            triggered.0 = true;
        },
    );

    // Initial state must be Loading
    assert_eq!(
        *app.world().resource::<State<ManifestState>>().get(),
        ManifestState::Loading
    );

    // 3. Tick the app until the async asset loader finishes (with a safety timeout)
    let max_iterations = 100;
    let mut loaded = false;

    for _ in 0..max_iterations {
        app.update();

        if *app.world().resource::<State<ManifestState>>().get() == ManifestState::Loaded {
            loaded = true;
            break;
        }

        std::thread::sleep(Duration::from_millis(5));
    }

    assert!(
        loaded,
        "Manifest did not transition to ManifestState::Loaded in time"
    );

    // 4. Verify the observer was triggered
    assert!(
        app.world().resource::<ReadyEventTriggered>().0,
        "AssetFilesReady observer should have been triggered"
    );

    // 5. Query the resulting AssetFiles resource
    let asset_files = app
        .world()
        .get_resource::<AssetFiles>()
        .expect("AssetFiles resource should be inserted");

    // Check root entries ("textures" directory and "audio" directory)
    let root_entries = asset_files.list_dir(".").expect("Should list root");
    assert_eq!(root_entries.len(), 2);

    // Check nested directory "textures/player"
    let player_entries = asset_files
        .list_dir("textures/player")
        .expect("Should list textures/player");
    assert_eq!(player_entries.len(), 2);

    // Verify file names and sizes
    let idle = player_entries
        .iter()
        .find_map(|e| match e {
            AssetFileType::File(f) if f.name() == "idle.png" => Some(f),
            _ => None,
        })
        .expect("idle.png should exist");
    assert_eq!(idle.size(), 2048);
}
