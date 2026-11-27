mod commands;
mod components;
mod font;
mod loading;
mod resources;
mod states;

use bevy_fluent::FluentPlugin;
pub use commands::LocaleCommandsExt;
pub use components::{FluentArgValue, LocalizedText};
pub use font::{FontConfig, LocalizedFont};
pub use resources::{MissingKeyFallback, TranslationInfos};
pub use states::{I18nReady, I18nState};

use bevy::prelude::*;
use bevy_assets_manifest::{AssetsPlugin, ManifestState};

use components::{on_localized_text_inserted, update_changed_localized_texts};
use loading::{startup_load_locales, wait_load_translations};
use resources::PendingTranslationState;

use crate::{font::DefaultFontConfig, loading::LocalesDir};

#[derive(Default)]
pub struct I18nPlugin {
    default_font: Option<FontConfig>,
    locale_dir: String,
}

impl I18nPlugin {
    /// Creates a new [`AssetsPlugin`] loading the manifest from a custom path.
    pub fn new() -> Self {
        Self {
            locale_dir: "locales".to_owned(),
            ..Default::default()
        }
    }
    pub fn with_default_font(mut self, default_font: FontConfig) -> Self {
        self.default_font = Some(default_font);
        self
    }
    pub fn with_locale_dir(mut self, locale_dir: &str) -> Self {
        self.locale_dir = locale_dir.to_owned();
        self
    }
}

impl Plugin for I18nPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<AssetsPlugin>() {
            app.add_plugins(AssetsPlugin::default());
        }
        if !app.is_plugin_added::<FluentPlugin>() {
            app.add_plugins(FluentPlugin);
        }

        if let Some(font) = &self.default_font {
            app.insert_resource(DefaultFontConfig::new(font.clone()));
        }

        app.init_state::<I18nState>()
            .insert_resource(LocalesDir::new(&self.locale_dir))
            .add_systems(OnEnter(ManifestState::Loaded), startup_load_locales)
            .add_systems(
                Update,
                (
                    wait_load_translations.run_if(resource_exists::<PendingTranslationState>),
                    update_changed_localized_texts.run_if(in_state(I18nState::Ready)),
                ),
            )
            .add_observer(on_localized_text_inserted.run_if(in_state(I18nState::Ready)));
    }
}
