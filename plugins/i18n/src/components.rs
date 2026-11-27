use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use fluent_bundle::{FluentArgs, FluentValue};
use std::borrow::Cow;

use crate::{
    font::{DefaultFontConfig, LocalizedFont},
    resources::TranslationInfos,
};

/// Owned, `'static` representation of a Fluent argument value stored inside ECS components.
#[derive(Debug, Clone, PartialEq)]
pub enum FluentArgValue {
    String(String),
    Number(f64),
}

impl FluentArgValue {
    pub(crate) fn to_fluent_value(&self) -> FluentValue<'_> {
        match self {
            Self::String(s) => FluentValue::String(Cow::Borrowed(s.as_str())),
            Self::Number(n) => FluentValue::Number((*n).into()),
        }
    }
}

impl From<&str> for FluentArgValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for FluentArgValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

macro_rules! impl_from_numeric {
    ($($t:ty),*) => {
        $(
            impl From<$t> for FluentArgValue {
                fn from(value: $t) -> Self {
                    Self::Number(value as f64)
                }
            }
        )*
    };
}

impl_from_numeric!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

/// Component attached to `Text` entities to bind them to a Fluent translation key,
/// optional dynamic arguments, optional font metadata, and an optional fallback string.
#[derive(Component, Debug, Clone)]
pub struct LocalizedText {
    key: String,
    args: Vec<(String, FluentArgValue)>,
    font: Option<LocalizedFont>,
    fallback: Option<String>,
}

impl LocalizedText {
    /// Creates a new `LocalizedText` with a Fluent message key and no arguments.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            args: Vec::new(),
            font: None,
            fallback: None,
        }
    }

    /// Builder method to attach a dynamic Fluent argument (e.g., `.with_arg("name", "Alice")`).
    pub fn with_arg(mut self, name: impl Into<String>, value: impl Into<FluentArgValue>) -> Self {
        self.set_arg(name, value);
        self
    }

    /// Builder method to attach font configuration and metadata.
    pub fn with_font(mut self, font: LocalizedFont) -> Self {
        self.font = Some(font);
        self
    }

    /// Builder method to set a custom fallback string if this specific key is missing.
    pub fn with_fallback(mut self, fallback: impl Into<String>) -> Self {
        self.fallback = Some(fallback.into());
        self
    }

    /// Sets or updates the custom fallback string at runtime.
    pub fn set_fallback(&mut self, fallback: Option<impl Into<String>>) {
        self.fallback = fallback.map(Into::into);
    }

    /// Returns the optional per-entity fallback string.
    pub fn fallback(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    /// Sets or updates the font configuration at runtime.
    pub fn set_font(&mut self, font: Option<LocalizedFont>) {
        self.font = font;
    }

    /// Returns the optional font configuration.
    pub fn font(&self) -> Option<&LocalizedFont> {
        self.font.as_ref()
    }

    /// Sets or updates a dynamic argument at runtime.
    ///
    /// Mutating this component automatically triggers a text refresh on the entity.
    pub fn set_arg(&mut self, name: impl Into<String>, value: impl Into<FluentArgValue>) {
        let name = name.into();
        let value = value.into();
        if let Some(existing) = self.args.iter_mut().find(|(k, _)| k == &name) {
            existing.1 = value;
        } else {
            self.args.push((name, value));
        }
    }

    /// Removes a dynamic argument by name if present.
    pub fn remove_arg(&mut self, name: &str) {
        self.args.retain(|(k, _)| k != name);
    }

    /// Changes the translation key at runtime.
    pub fn set_key(&mut self, key: impl Into<String>) {
        self.key = key.into();
    }

    /// Returns the current Fluent message key.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Builds `FluentArgs` when arguments are present.
    pub(crate) fn build_fluent_args(&self) -> Option<FluentArgs<'_>> {
        if self.args.is_empty() {
            return None;
        }

        let mut fluent_args = FluentArgs::with_capacity(self.args.len());
        for (k, v) in &self.args {
            fluent_args.set(k.as_str(), v.to_fluent_value());
        }
        Some(fluent_args)
    }
}

/// Applies the translated string and optional `LocalizedFont` configuration to an entity.
pub(crate) fn apply_localization_to_entity(
    entity: Entity,
    text: &mut Text,
    text_font: Option<&mut TextFont>,
    localized: &LocalizedText,
    translation_infos: &TranslationInfos,
    asset_server: &AssetServer,
    commands: &mut Commands,
    default_font: &Option<Res<DefaultFontConfig>>,
) {
    if let Some(translated) = translation_infos.translate_localized(localized) {
        text.0 = translated;
    }

    let (font_path, font_size) = if let Some(localized_font) = localized.font() {
        let font = localized_font.resolve_for_locale(translation_infos.active_locale());
        (font.path().to_owned(), font.font_size())
    } else if let Some(font) = default_font {
        let font = font.get_default();
        (font.path().to_owned(), font.font_size())
    } else {
        return;
    };
    let font_handle: Handle<Font> = asset_server.load(font_path);

    if let Some(tf) = text_font {
        tf.font = FontSource::Handle(font_handle);
        if let Some(size) = font_size {
            tf.font_size = FontSize::Px(size);
        }
    } else {
        let mut new_tf = TextFont {
            font: FontSource::Handle(font_handle),
            ..default()
        };
        if let Some(size) = font_size {
            new_tf.font_size = FontSize::Px(size);
        }
        commands.entity(entity).insert(new_tf);
    }
}

/// Observer triggered immediately when `LocalizedText` is inserted onto an entity.
pub(crate) fn on_localized_text_inserted(
    trigger: On<Insert<LocalizedText>>,
    mut query: Query<(&mut Text, Option<&mut TextFont>, &LocalizedText)>,
    translation_infos: Res<TranslationInfos>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    default_font: Option<Res<DefaultFontConfig>>,
) {
    if let Ok((mut text, mut text_font, localized)) = query.get_mut(trigger.entity) {
        apply_localization_to_entity(
            trigger.entity,
            &mut text,
            text_font.as_deref_mut(),
            localized,
            &translation_infos,
            &asset_server,
            &mut commands,
            &default_font,
        );
    }
}

/// System reacting to any in-place mutation of `LocalizedText` (e.g., via `set_arg`, `set_key`, or `set_font`).
pub(crate) fn update_changed_localized_texts(
    mut query: Query<
        (Entity, &mut Text, Option<&mut TextFont>, &LocalizedText),
        Changed<LocalizedText>,
    >,
    translation_infos: Res<TranslationInfos>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    default_font: Option<Res<DefaultFontConfig>>,
) {
    for (entity, mut text, mut text_font, localized) in &mut query {
        apply_localization_to_entity(
            entity,
            &mut text,
            text_font.as_deref_mut(),
            localized,
            &translation_infos,
            &asset_server,
            &mut commands,
            &default_font,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_text_builder_and_font() {
        let font = LocalizedFont::new("fonts/pixel.ttf")
            .with_size(24.0)
            .with_isolating(false);

        let mut text = LocalizedText::new("welcome-player")
            .with_arg("name", "Alice")
            .with_arg("score", 42)
            .with_font(font.clone())
            .with_fallback("Fallback");

        assert_eq!(text.key(), "welcome-player");
        assert_eq!(text.args.len(), 2);
        assert_eq!(text.font(), Some(&font));
        assert_eq!(text.fallback(), Some("Fallback"));

        text.set_arg("score", 100);
        assert_eq!(text.args.len(), 2);
        assert_eq!(text.args[1].1, FluentArgValue::Number(100.0));

        text.remove_arg("name");
        assert_eq!(text.args.len(), 1);
    }
}
