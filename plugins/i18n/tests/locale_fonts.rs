mod common;

use std::path::Path;
use bevy::{
    prelude::*,
    text::{FontSize, FontSource},
};
use bevy_fluent_dynamic::{FontConfig, LocaleCommandsExt, LocalizedFont, LocalizedText};
use unic_langid::langid;

fn assert_font_path(tf: &TextFont, expected_path: &str) {
    match &tf.font {
        FontSource::Handle(handle) => {
            assert_eq!(handle.path().unwrap().path(), Path::new(expected_path));
        }
        other => panic!("Expected FontSource::Handle, got {:?}", other),
    }
}

#[test]
fn test_localized_font_isolation_and_per_locale_overrides() {
    let mut app = common::create_test_app();
    common::wait_until_ready(&mut app);

    let dialog_font = LocalizedFont::new("fonts/pixel_latin.ttf")
        .with_size(16.0)
        .with_isolating(false)
        .with_locale_override(
            langid!("ja"),
            FontConfig::new("fonts/noto_jp.ttf")
                .with_size(22.0)
                .with_isolating(false),
        );

    let entity = app
        .world_mut()
        .spawn((
            Text::new("placeholder"),
            LocalizedText::new("greeting")
                .with_arg("name", "Alice")
                .with_arg("coins", 2)
                .with_font(dialog_font),
        ))
        .id();
    app.update();

    // 1. Default font & stripped Unicode directional isolation marks
    assert_eq!(
        app.world().get::<Text>(entity).unwrap().0,
        "Welcome, Alice! You have 2 coins."
    );
    let default_tf = app.world().get::<TextFont>(entity).unwrap();
    assert_eq!(default_tf.font_size, FontSize::Px(16.0));
    assert_font_path(default_tf, "fonts/pixel_latin.ttf");

    // 2. Switch to French (no override -> keeps default font)
    app.world_mut().commands().set_locale(langid!("fr-FR"));
    app.update();

    assert_eq!(
        app.world().get::<Text>(entity).unwrap().0,
        "Bienvenue, Alice ! Vous avez 2 pièces."
    );
    assert_font_path(
        app.world().get::<TextFont>(entity).unwrap(),
        "fonts/pixel_latin.ttf",
    );

    // 3. Switch to Japanese (matches `ja` override -> swaps font & size)
    app.world_mut().commands().set_locale(langid!("ja"));
    app.update();

    assert_eq!(
        app.world().get::<Text>(entity).unwrap().0,
        "ようこそ、Aliceさん！コインを2枚持っています。"
    );
    let jp_tf = app.world().get::<TextFont>(entity).unwrap();
    assert_eq!(jp_tf.font_size, FontSize::Px(22.0));
    assert_font_path(jp_tf, "fonts/noto_jp.ttf");
}
