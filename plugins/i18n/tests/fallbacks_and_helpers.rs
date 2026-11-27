mod common;

use bevy::prelude::*;
use bevy_fluent_dynamic::{LocalizedText, MissingKeyFallback, TranslationInfos};

#[test]
fn test_non_ui_helpers_t_and_t_args() {
    let mut app = common::create_test_app();
    common::wait_until_ready(&mut app);

    let i18n = app.world().resource::<TranslationInfos>();

    assert_eq!(i18n.t("hello"), "Hello World!");
    assert_eq!(i18n.t("non-existent-key"), "non-existent-key");

    let plain = i18n.t_args(
        "greeting",
        &[("name", "Bob".into()), ("coins", 3.into())],
        true,
    );
    assert_eq!(plain, "Welcome, Bob! You have 3 coins.");

    let isolated = i18n.t_args(
        "greeting",
        &[("name", "Bob".into()), ("coins", 3.into())],
        false,
    );
    assert!(isolated.contains('\u{2068}') && isolated.contains('\u{2069}'));
}

#[test]
fn test_missing_key_fallback_strategies() {
    let mut app = common::create_test_app();
    common::wait_until_ready(&mut app);

    let show_key_entity = app
        .world_mut()
        .spawn((Text::new("initial"), LocalizedText::new("missing-menu-item")))
        .id();

    let custom_fallback_entity = app
        .world_mut()
        .spawn((
            Text::new("initial"),
            LocalizedText::new("missing-custom").with_fallback("Custom Fallback Text"),
        ))
        .id();

    app.update();

    assert_eq!(
        app.world().get::<Text>(show_key_entity).unwrap().0,
        "missing-menu-item"
    );
    assert_eq!(
        app.world().get::<Text>(custom_fallback_entity).unwrap().0,
        "Custom Fallback Text"
    );

    app.world_mut()
        .resource_mut::<TranslationInfos>()
        .set_missing_key_fallback(MissingKeyFallback::Placeholder("[MISSING]".into()));

    let placeholder_entity = app
        .world_mut()
        .spawn((Text::new("initial"), LocalizedText::new("another-missing")))
        .id();
    app.update();

    assert_eq!(
        app.world().get::<Text>(placeholder_entity).unwrap().0,
        "[MISSING]"
    );

    app.world_mut()
        .resource_mut::<TranslationInfos>()
        .set_missing_key_fallback(MissingKeyFallback::KeepCurrent);

    let keep_current_entity = app
        .world_mut()
        .spawn((
            Text::new("Pre-filled English text"),
            LocalizedText::new("yet-another-missing"),
        ))
        .id();
    app.update();

    assert_eq!(
        app.world().get::<Text>(keep_current_entity).unwrap().0,
        "Pre-filled English text"
    );
}
