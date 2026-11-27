use bevy::prelude::*;
use i18n::{FontConfig, LocalizedFont, LocalizedText};
use unic_langid::langid;

fn spawn_dialog(mut commands: Commands) {
    let dialog_font = LocalizedFont::new("fonts/pixel_latin.ttf")
        .with_size(18.0)
        .with_isolating(false)
        // Simple path override for Japanese (inherits size 18.0 and isolating = false)
        .with_locale_font(langid!("ja"), "fonts/noto_sans_jp.ttf")
        // Full override for Arabic (larger size + Unicode isolating enabled for RTL)
        .with_locale_override(
            langid!("ar"),
            FontConfig::new("fonts/noto_sans_arabic.ttf")
                .with_size(22.0)
                .with_isolating(true),
        );

    commands.spawn((
        Text::new("..."),
        LocalizedText::new("dialog-intro")
            .with_arg("hero", "Link")
            .with_font(dialog_font),
    ));
}
