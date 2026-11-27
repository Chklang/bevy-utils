# `i18n` — Reactive Bevy Fluent Localization Plugin

A lightweight, reactive Bevy (`0.20.1`) plugin that automatically discovers and loads [Project Fluent](https://projectfluent.org) translation files (`.ftl` and `.ftl.ron`) via `bevy_assets_manifest`, and automatically refreshes UI text and fonts whenever variables or active locales change.

---

## Features

- **Automatic Locale Discovery**: Scans `assets/locales/` on startup using `bevy_assets_manifest` and detects valid BCP 47 locale directories (e.g., `en-US`, `fr-FR`, `ja`).
- **WASM Ready**: Built on top of `bevy_assets_manifest` in-memory directory structures, requiring zero direct filesystem access.
- **Locale Icons Support**: Automatically loads each locale's `ico.png` flag/icon for language switcher menus.
- **Reactive Text & Argument Updates**: Any `Text` entity paired with `LocalizedText` automatically updates when spawned, when arguments are mutated via `.set_arg(...)`, or when loading finishes.
- **Per-Locale Font Switching & Metadata**: Attach a `LocalizedFont` to automatically manage `TextFont`, toggle Fluent Unicode directional isolating marks (`\u{2068}` / `\u{2069}`) for pixel/bitmap fonts, and swap fonts per language (e.g., CJK or RTL scripts).
- **Hot-Swappable Locales**: Switch active languages at runtime in a single call with `commands.set_locale(...)` without reloading scenes.

---

## Expected Asset Structure

Place your translations inside `assets/locales/<locale-code>/`. Each folder name must be a valid [BCP 47](https://rfc-editor.org) language identifier and contain an `ico.png` icon alongside your Fluent resources:

```text
assets/
└── locales/
    ├── en-US/
    │   ├── ico.png
    │   ├── main.ftl
    │   └── main.ftl.ron
    ├── fr-FR/
    │   ├── ico.png
    │   ├── main.ftl
    │   └── main.ftl.ron
    └── ja/
        ├── ico.png
        ├── main.ftl
        └── main.ftl.ron
```

### Example Fluent Files

**`assets/locales/en-US/main.ftl`**
```ftl
menu-play = Play
menu-quit = Quit
player-coins = Welcome, { $name }! You have { $coins ->
    no coins
    [one] 1 coin
   *[other] { $coins } coins
}.
```

**`assets/locales/en-US/main.ftl.ron`**
```ron
(
    locale: "en-US",
    resources: [
        "main.ftl",
    ],
)
```

---

## Usage

### 1. Register the Plugin

Add `I18nPlugin` (along with `FluentPlugin` and the `Locale` resource) to your Bevy `App`:

```rust
use bevy::prelude::*;
use bevy_fluent::{FluentPlugin, Locale};
use i18n::{I18nPlugin, I18nState};
use unic_langid::langid;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(FluentPlugin)
        .insert_resource(Locale::new(langid!("en-US")).with_default(langid!("en-US")))
        .add_plugins(I18nPlugin)
        .add_systems(OnEnter(I18nState::Ready), setup_ui)
        .run();
}
```

### 2. Static & Dynamic Localized Text

Attach `LocalizedText` to any `Text` entity. Mutating arguments with `.set_arg(...)` automatically triggers a text refresh on the same frame:

```rust
use bevy::prelude::*;
use i18n::LocalizedText;

fn setup_ui(mut commands: Commands) {
    // Simple static key
    commands.spawn((
        Text::new("..."),
        LocalizedText::new("menu-play"),
    ));

    // Parameterized Fluent message with pluralization
    commands.spawn((
        Text::new("..."),
        LocalizedText::new("player-coins")
            .with_arg("name", "Alice")
            .with_arg("coins", 1),
    ));
}

fn collect_coin(mut query: Query<&mut LocalizedText>) {
    for mut localized in &mut query {
        if localized.key() == "player-coins" {
            // Automatically refreshes the UI Text component
            localized.set_arg("coins", 5);
        }
    }
}
```

### 3. Font Metadata & Per-Locale Font Overrides

Use `LocalizedFont` to attach font metadata directly to a `LocalizedText`. You can disable Fluent's invisible Unicode directional isolation marks (`U+2068`/`U+2069`) for pixel/bitmap fonts that lack those glyphs, and configure automatic font overrides for specific languages:

```rust
use bevy::prelude::*;
use i18n::{FontConfig, LocalizedFont, LocalizedText};
use unic_langid::langid;

fn spawn_hud(mut commands: Commands) {
    let hud_font = LocalizedFont::new("fonts/pixel_latin.ttf")
        .with_size(16.0)
        // Strip \(\u{2068} and \u{2069}\) marks so bitmap fonts don't render missing-glyph boxes
        .with_isolating(false)
        // Inherit size (16.0) & isolating (false), but swap font file when Japanese is active
        .with_locale_font(langid!("ja"), "fonts/noto_sans_jp.ttf")
        // Or provide a full custom FontConfig override for a specific locale
        .with_locale_override(
            langid!("ar"),
            FontConfig::new("fonts/noto_sans_arabic.ttf")
                .with_size(20.0)
                .with_isolating(true),
        );

    commands.spawn((
        Text::new("..."),
        LocalizedText::new("player-coins")
            .with_arg("name", "Alice")
            .with_arg("coins", 3)
            .with_font(hud_font),
    ));
}
```

You can also define a "global font" with plugin initialization
```rust
        .add_plugins(I18nPlugin::new().with_default_font(FontConfig::new("fonts/Pacifico-Regular.ttf")))
```

### 4. Switch Locales at Runtime & List Available Languages

Use `LocaleCommandsExt` to hot-swap the active language (updating both text translations and per-locale fonts), and read `TranslationInfos` to build a language selection menu:

```rust
use bevy::prelude::*;
use i18n::{LocaleCommandsExt, TranslationInfos};
use unic_langid::langid;

fn switch_to_japanese(mut commands: Commands) {
    commands.set_locale(langid!("ja"));
}

fn list_available_languages(translation_infos: Res<TranslationInfos>) {
    for (lang_id, icon_handle) in translation_infos.langs() {
        info!("Available locale: {} (icon: {:?})", lang_id, icon_handle);
    }
}
```

### 5. React to Completion (`I18nReady`)

Schedule systems using `OnEnter(I18nState::Ready)` or attach an observer to the `I18nReady` event:

```rust
use bevy::prelude::*;
use i18n::I18nReady;

fn on_i18n_ready(_trigger: On<I18nReady>) {
    info!("All translations are loaded and ready!");
}
```

---

### 6. Full plugin configuration

 - set global font : `I18nPlugin::new().with_default_font(FontConfig::new("fonts/Pacifico-Regular.ttf")),`
 - set folder path of locales (default is "locales" into "assets") : `I18nPlugin::new().with_locale_dir("other_locales"),`

## Running Tests

Run unit and integration tests from the workspace root:

```bash
cargo test -p i18n
```

---

## License

Licensed under the **WTFPL**. See the `LICENSE` file in the repository root for details.
