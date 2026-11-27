//! # Bevy Fluent dynamic
//!
//! A plugin to add a multi-translation in your game, based on bevy_fluent, but
//! which add a "dynamic" translation : With this plugin you can change language
//! of you application with one call
//!
//! ## Features
//!
//! * **Dynamic translation** : Refresh auto of texts
//! * **Arguments** : You can use all bevy_fluent features with args of texts
//! * **Low cost** : Not in "Update" loop, use a single "command.queue" to update translation
//! * **Flags and languages list** : You can list all available languages and load flags
//!
//! ## Quick start
//!
//! Add plugin :
//!
//! ```no_run
//! use bevy::prelude::*;
//! use bevy_fluent::{FluentPlugin, Locale};
//! use i18n::{I18nPlugin, I18nState};
//! use unic_langid::langid;
//!
//! fn main() {
//!     App::new()
//!         .add_plugins(DefaultPlugins)
//!         .add_plugins(FluentPlugin)
//!         .insert_resource(Locale::new(langid!("en-US")).with_default(langid!("en-US")))
//!         .add_plugins(I18nPlugin)
//!         .add_systems(OnEnter(I18nState::Ready), setup_ui)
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
