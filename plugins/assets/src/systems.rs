use bevy::prelude::*;

use super::{
    manifest::ManifestParsed,
    tree::AssetFiles,
    AssetFilesReady, ManifestState,
};

/// Stores the configured path to the manifest asset.
#[derive(Resource)]
pub(super) struct ManifestConfig {
    pub path: String,
}

/// Holds the handle to the manifest while it is being loaded asynchronously.
#[derive(Resource)]
pub(super) struct ManifestHandle(pub Handle<ManifestParsed>);

/// Kicks off asynchronous loading of the JSON manifest at startup.
pub(super) fn startup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<ManifestConfig>,
) {
    let handle = asset_server.load::<ManifestParsed>(&config.path);
    commands.insert_resource(ManifestHandle(handle));
}

/// Listens for asset load completion and triggers one-shot tree construction.
pub(super) fn wait_loading_manifest(
    mut events: MessageReader<AssetEvent<ManifestParsed>>,
    pending: Res<ManifestHandle>,
    mut commands: Commands,
) {
    for event in events.read() {
        if event.is_loaded_with_dependencies(&pending.0) {
            commands.run_system_cached(manifest_loaded);
        }
    }
}

/// Builds the [`AssetFiles`] tree, updates state, emits [`AssetFilesReady`],
/// and cleans up temporary loading resources.
fn manifest_loaded(
    mut commands: Commands,
    mut loaded_manifests: ResMut<Assets<ManifestParsed>>,
    pending: Res<ManifestHandle>,
) {
    // Remove the raw parsed asset from memory once converted into AssetFiles
    let Some(manifest) = loaded_manifests.remove(&pending.0) else {
        error!("Manifest asset reported as loaded, but not found in Assets storage.");
        return;
    };

    let parsed = AssetFiles::from(&manifest);

    commands.insert_resource(parsed);
    commands.remove_resource::<ManifestHandle>();
    commands.remove_resource::<ManifestConfig>();
    commands.set_state(ManifestState::Loaded);
    commands.trigger(AssetFilesReady);
}
