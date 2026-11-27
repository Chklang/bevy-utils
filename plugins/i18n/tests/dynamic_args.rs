mod common;

use bevy::prelude::*;
use bevy_fluent_dynamic::{LocaleCommandsExt, LocalizedText};
use unic_langid::langid;

#[test]
fn test_dynamic_arguments_and_in_place_mutation() {
    let mut app = common::create_test_app();
    common::wait_until_ready(&mut app);

    let entity = app
        .world_mut()
        .spawn((
            Text::new("placeholder"),
            LocalizedText::new("greeting")
                .with_arg("name", "Alice")
                .with_arg("coins", 1),
        ))
        .id();
    app.update();

    let initial = &app.world().get::<Text>(entity).unwrap().0;
    assert!(
        initial.contains("Alice") && initial.contains("1 coin"),
        "Expected init text with '1 coin', got: '{initial}'"
    );

    app.world_mut()
        .get_mut::<LocalizedText>(entity)
        .unwrap()
        .set_arg("coins", 5);
    app.update();

    let updated = &app.world().get::<Text>(entity).unwrap().0;
    assert!(
        updated.contains("Alice") && updated.contains('5') && updated.contains("coins"),
        "Expected updated text with '5' and 'coins', got: '{updated}'"
    );

    app.world_mut().commands().set_locale(langid!("fr-FR"));
    app.update();

    let french = &app.world().get::<Text>(entity).unwrap().0;
    assert!(
        french.contains("Bienvenue") && french.contains('5') && french.contains("pièces"),
        "Expected French text with '5' and 'pièces', got: '{french}'"
    );

    app.world_mut()
        .get_mut::<LocalizedText>(entity)
        .unwrap()
        .set_key("farewell");
    app.update();

    assert_eq!(app.world().get::<Text>(entity).unwrap().0, "Au revoir !");
}
