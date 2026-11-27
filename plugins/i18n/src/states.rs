use bevy::prelude::*;

/// Global loading state for localization assets.
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum I18nState {
    #[default]
    LoadingLocales,
    Ready,
}

/// Event triggered once when all locales and translations are loaded and ready.
#[derive(Event, Debug, Clone)]
pub struct I18nReady;
