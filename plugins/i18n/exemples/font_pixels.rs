use bevy::prelude::*;
use i18n::{LocalizedFont, LocalizedText};

fn spawn_pixel_hud(mut commands: Commands) {
    // Configure a bitmap/pixel font that doesn't support Unicode directional isolation marks
    let pixel_font = LocalizedFont::new("fonts/pixel_art.ttf")
        .with_size(16.0)
        .with_isolating(false);

    commands.spawn((
        Text::new("..."),
        LocalizedText::new("greeting")
            .with_arg("name", "Alice")
            .with_arg("coins", 5)
            .with_font(pixel_font),
    ));
}
