use bevy::ecs::resource::Resource;
use unic_langid::LanguageIdentifier;

/// Metadata for a specific font file (path, optional size, and Fluent isolating marks setting).
#[derive(Debug, Clone, PartialEq)]
pub struct FontConfig {
    path: String,
    font_size: Option<f32>,
    use_isolating: bool,
}

impl FontConfig {
    /// Creates a new `FontConfig` with Unicode directional isolation enabled by default.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            font_size: None,
            use_isolating: true,
        }
    }

    /// Sets an explicit font size.
    pub fn with_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }

    /// Enables or disables Fluent Unicode directional isolation marks (`\u{2068}` / `\u{2069}`).
    pub fn with_isolating(mut self, use_isolating: bool) -> Self {
        self.use_isolating = use_isolating;
        self
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn font_size(&self) -> Option<f32> {
        self.font_size
    }

    pub fn use_isolating(&self) -> bool {
        self.use_isolating
    }
}

/// Configuration for a font associated with a `LocalizedText` entity,
/// supporting a default font as well as per-locale overrides (e.g., for CJK or RTL scripts).
#[derive(Debug, Clone, PartialEq)]
pub struct LocalizedFont {
    default: FontConfig,
    overrides: Vec<(LanguageIdentifier, FontConfig)>,
}

impl LocalizedFont {
    /// Creates a new `LocalizedFont` with a default fallback font asset path (e.g., `"fonts/pixel.ttf"`).
    pub fn new(default_path: impl Into<String>) -> Self {
        Self {
            default: FontConfig::new(default_path),
            overrides: Vec::new(),
        }
    }

    /// Sets an explicit font size on the default font.
    pub fn with_size(mut self, size: f32) -> Self {
        self.default = self.default.with_size(size);
        self
    }

    /// Enables or disables Unicode directional isolation marks (`\u{2068}` / `\u{2069}`)
    /// on the default font.
    pub fn with_isolating(mut self, use_isolating: bool) -> Self {
        self.default = self.default.with_isolating(use_isolating);
        self
    }

    /// Registers a specific font asset path to use when `locale` is active.
    ///
    /// Inherits `font_size` and `use_isolating` from the default font configuration.
    pub fn with_locale_font(mut self, locale: LanguageIdentifier, path: impl Into<String>) -> Self {
        let cfg = FontConfig {
            path: path.into(),
            font_size: self.default.font_size,
            use_isolating: self.default.use_isolating,
        };
        self.set_locale_override(locale, cfg);
        self
    }

    /// Registers a full `FontConfig` override (custom path, size, and isolating flag)
    /// for a specific `locale`.
    pub fn with_locale_override(mut self, locale: LanguageIdentifier, config: FontConfig) -> Self {
        self.set_locale_override(locale, config);
        self
    }

    /// Inserts or updates a locale override at runtime.
    pub fn set_locale_override(&mut self, locale: LanguageIdentifier, config: FontConfig) {
        if let Some(existing) = self.overrides.iter_mut().find(|(id, _)| id == &locale) {
            existing.1 = config;
        } else {
            self.overrides.push((locale, config));
        }
    }

    /// Resolves the best matching `FontConfig` for the given active `locale`.
    ///
    /// Falls back to exact `LanguageIdentifier` match, then language subtag match (e.g., `"ja"`
    /// matches `"ja-JP"`), and finally to the default `FontConfig`.
    pub fn resolve_for_locale(&self, active_locale: Option<&LanguageIdentifier>) -> &FontConfig {
        if let Some(target) = active_locale {
            if let Some((_, cfg)) = self.overrides.iter().find(|(id, _)| id == target) {
                return cfg;
            }
            if let Some((_, cfg)) = self
                .overrides
                .iter()
                .find(|(id, _)| id.language == target.language)
            {
                return cfg;
            }
        }
        &self.default
    }
}

#[derive(Resource)]
pub struct DefaultFontConfig {
    default_font: FontConfig,
}
impl DefaultFontConfig {
    pub fn new(default_font: FontConfig) -> Self {
        Self { default_font }
    }
    pub fn get_default(&self) -> &FontConfig {
        &self.default_font
    }
}
