use bevy::{asset::LoadedFolder, prelude::*};
use bevy_assets_manifest::{AssetFileType, AssetFiles};
use bevy_fluent::{BundleAsset, Locale, LocalizationBuilder, ResourceAsset};
use unic_langid::LanguageIdentifier;

use crate::{
    resources::{PendingTranslationState, TranslationInfos, refresh_all_texts},
    states::{I18nReady, I18nState},
};

// const LOCALES_DIR: &str = "locales";
#[derive(Resource)]
pub struct LocalesDir(String);
impl LocalesDir {
    pub fn new(to: &str) -> Self {
        Self(to.to_owned())
    }
}

pub(crate) fn startup_load_locales(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    asset_files: Res<AssetFiles>,
    locales_dir: Res<LocalesDir>,
) {
    let Ok(all_locales) = asset_files.list_dir(&locales_dir.0) else {
        panic!("No locales found in '{}' directory!", locales_dir.0);
    };

    let mut locales_with_ico: Vec<(LanguageIdentifier, Handle<Image>)> = Vec::new();
    let mut files_ftl: Vec<String> = Vec::new();

    for entry in all_locales {
        let AssetFileType::Directory(dir) = entry else {
            continue;
        };

        let dirname = dir.name();
        let Ok(langid) = dirname.parse::<LanguageIdentifier>() else {
            warn!("Ignored directory in '{}' (invalid language identifier): {dirname}", &locales_dir.0);
            continue;
        };

        let has_ico = dir
            .entries()
            .iter()
            .any(|e| matches!(e, AssetFileType::File(file) if file.name() == "ico.png"));

        if has_ico {
            locales_with_ico.push((
                langid,
                asset_server.load(format!("{}/{dirname}/ico.png", locales_dir.0)),
            ));
        } else {
            warn!("No 'ico.png' found for locale: {dirname}");
        }

        let ron_files = dir
            .filter_files_recursively(|file| file.ends_with(".ftl.ron"))
            .into_iter()
            .map(|path| format!("{}/{dirname}/{path}", locales_dir.0));

        let ftl_files = dir
            .filter_files_recursively(|file| file.ends_with(".ftl"))
            .into_iter()
            .map(|path| format!("{}/{dirname}/{path}", locales_dir.0));

        files_ftl.extend(ron_files);
        files_ftl.extend(ftl_files);
    }

    let files_translation = files_ftl
        .into_iter()
        .map(|path| {
            let handle = if path.ends_with(".ftl.ron") {
                asset_server.load::<BundleAsset>(&path).untyped()
            } else {
                asset_server.load::<ResourceAsset>(&path).untyped()
            };
            (false, path, handle)
        })
        .collect();

    locales_with_ico.sort_by(|a, b| a.0.cmp(&b.0));

    commands.insert_resource(PendingTranslationState {
        files: files_translation,
        detected_langs: locales_with_ico,
    });
}

pub(crate) fn wait_load_translations(
    asset_server: Res<AssetServer>,
    mut pending: ResMut<PendingTranslationState>,
    mut commands: Commands,
) {
    for bundle in &mut pending.files {
        if !bundle.0 && asset_server.is_loaded(&bundle.2) {
            bundle.0 = true;
        }
    }

    if pending.files.iter().all(|element| element.0) {
        commands.run_system_cached(on_translations_loaded);
    }
}

fn on_translations_loaded(
    mut commands: Commands,
    mut state: ResMut<PendingTranslationState>,
    locale: Option<Res<Locale>>,
    mut params: ParamSet<(ResMut<Assets<LoadedFolder>>, LocalizationBuilder)>,
) {
    let detected_langs = std::mem::take(&mut state.detected_langs);
    let assets = state
        .files
        .drain(..)
        .filter(|e| e.1.ends_with(".ftl.ron"))
        .map(|e| e.2)
        .collect();

    let loaded_folders = params.p0().add(LoadedFolder { handles: assets });
    let loc = params.p1().build(&loaded_folders);

    let initial_locale = locale
        .map(|l| l.requested.clone())
        .or_else(|| detected_langs.first().map(|(id, _)| id.clone()));

    let state_infos = TranslationInfos::new(loaded_folders, detected_langs, initial_locale, loc);

    commands.remove_resource::<PendingTranslationState>();
    commands.insert_resource(state_infos);
    commands.set_state(I18nState::Ready);
    commands.trigger(I18nReady);

    commands.queue(refresh_all_texts);
}
