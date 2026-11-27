use bevy::{asset::LoadedFolder, ecs::system::SystemState, prelude::*};
use bevy_fluent::Localization;
use fluent_bundle::FluentArgs;
use fluent_content::{Content, Request};
use unic_langid::LanguageIdentifier;

use crate::{components::{FluentArgValue, LocalizedText, apply_localization_to_entity}, font::DefaultFontConfig};

/// Defines the global fallback strategy when a Fluent translation key cannot be found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MissingKeyFallback {
    /// Displays the raw key name (e.g., `"menu-unknown"`) so missing keys are easy to spot.
    #[default]
    ShowKey,
    /// Displays a fixed placeholder string (e.g., `"[MISSING]"`).
    Placeholder(String),
    /// Leaves the existing `Text` content untouched (for non-UI helpers `t()`, falls back to the key).
    KeepCurrent,
}

#[derive(Resource, Debug)]
pub(crate) struct PendingTranslationState {
    pub files: Vec<(bool, String, UntypedHandle)>,
    pub detected_langs: Vec<(LanguageIdentifier, Handle<Image>)>,
}

/// Main resource holding detected languages, the active locale, and the Fluent localization bundle.
#[derive(Resource)]
pub struct TranslationInfos {
    pub(crate) folder_handle: Handle<LoadedFolder>,
    detected_langs: Vec<(LanguageIdentifier, Handle<Image>)>,
    active_locale: Option<LanguageIdentifier>,
    fallback_strategy: MissingKeyFallback,
    pub(crate) localization: Localization,
}

impl TranslationInfos {
    pub(crate) fn new(
        folder_handle: Handle<LoadedFolder>,
        detected_langs: Vec<(LanguageIdentifier, Handle<Image>)>,
        active_locale: Option<LanguageIdentifier>,
        localization: Localization,
    ) -> Self {
        Self {
            folder_handle,
            detected_langs,
            active_locale,
            fallback_strategy: MissingKeyFallback::default(),
            localization,
        }
    }

    /// Configures the global fallback strategy used when a translation key is missing.
    pub fn set_missing_key_fallback(&mut self, strategy: MissingKeyFallback) {
        self.fallback_strategy = strategy;
    }

    /// Returns the current global fallback strategy.
    pub fn missing_key_fallback(&self) -> &MissingKeyFallback {
        &self.fallback_strategy
    }

    /// Returns a sorted slice of detected languages alongside their icon handle (`ico.png`).
    pub fn langs(&self) -> &[(LanguageIdentifier, Handle<Image>)] {
        &self.detected_langs
    }

    /// Returns the currently active `LanguageIdentifier`, if known.
    pub fn active_locale(&self) -> Option<&LanguageIdentifier> {
        self.active_locale.as_ref()
    }

    pub(crate) fn set_active_locale(&mut self, locale: LanguageIdentifier) {
        self.active_locale = Some(locale);
    }

    /// Retrieves a raw localized string for a static Fluent key without fallback.
    pub fn translate(&self, key: &str) -> Option<String> {
        self.localization.content(key)
    }

    /// Retrieves a raw localized string with explicit `FluentArgs` without fallback.
    pub fn translate_with_args(&self, key: &str, args: &FluentArgs<'_>) -> Option<String> {
        let request = Request::from(key).args(args);
        self.localization.content(request)
    }

    /// Non-UI helper: translates a static key and always returns a `String`,
    /// applying the configured [`MissingKeyFallback`] if the key is missing.
    pub fn t(&self, key: &str) -> String {
        if let Some(value) = self.translate(key) {
            return value;
        }
        self.resolve_missing_fallback(key, None)
            .unwrap_or_else(|| key.to_owned())
    }

    /// Non-UI helper: translates a parameterized key using slice pairs (e.g., `&[("name", "Alice".into())]`)
    /// and always returns a `String`, applying the configured [`MissingKeyFallback`] if missing.
    ///
    /// Set `strip_isolating` to `true` to remove Fluent's `\u{2068}` / `\u{2069}` directional marks.
    pub fn t_args(&self, key: &str, args: &[(&str, FluentArgValue)], strip_isolating: bool) -> String {
        let mut fluent_args = FluentArgs::with_capacity(args.len());
        for (k, v) in args {
            fluent_args.set(*k, v.to_fluent_value());
        }

        let resolved = self.translate_with_args(key, &fluent_args);
        match resolved {
            Some(mut text) => {
                if strip_isolating {
                    text.retain(|c| c != '\u{2068}' && c != '\u{2069}');
                }
                text
            }
            None => self
                .resolve_missing_fallback(key, None)
                .unwrap_or_else(|| key.to_owned()),
        }
    }

    /// Resolves a `LocalizedText` component (with dynamic arguments, font isolation settings,
    /// and per-entity or global missing-key fallback).
    pub fn translate_localized(&self, localized: &LocalizedText) -> Option<String> {
        let raw = match localized.build_fluent_args() {
            Some(args) => self.translate_with_args(localized.key(), &args),
            None => self.translate(localized.key()),
        };

        let Some(mut resolved) = raw else {
            return self.resolve_missing_fallback(localized.key(), localized.fallback());
        };

        if let Some(font) = localized.font() {
            let font_cfg = font.resolve_for_locale(self.active_locale());
            if !font_cfg.use_isolating() {
                resolved.retain(|c| c != '\u{2068}' && c != '\u{2069}');
            }
        }

        Some(resolved)
    }

    fn resolve_missing_fallback(&self, key: &str, entity_fallback: Option<&str>) -> Option<String> {
        warn!(
            "Missing Fluent translation key: '{key}' (locale: {:?})",
            self.active_locale
        );

        if let Some(custom) = entity_fallback {
            return Some(custom.to_owned());
        }

        match &self.fallback_strategy {
            MissingKeyFallback::ShowKey => Some(key.to_owned()),
            MissingKeyFallback::Placeholder(placeholder) => Some(placeholder.clone()),
            MissingKeyFallback::KeepCurrent => None,
        }
    }
}

/// Helper function to refresh all `Text` and `TextFont` entities carrying a `LocalizedText` component.
pub(crate) fn refresh_all_texts(world: &mut World) {
    let mut state: SystemState<(
        Res<TranslationInfos>,
        Res<AssetServer>,
        Commands,
        Query<(Entity, &mut Text, Option<&mut TextFont>, &LocalizedText)>,
        Option<Res<DefaultFontConfig>>,
    )> = SystemState::new(world);

    let (translation_infos, asset_server, mut commands, mut query, default_font) = state.get_mut(world).unwrap();

    for (entity, mut text, mut text_font, localized) in &mut query {
        apply_localization_to_entity(
            entity,
            &mut text,
            text_font.as_deref_mut(),
            localized,
            &translation_infos,
            &asset_server,
            &mut commands,
            &default_font
        );
    }

    state.apply(world);
}
