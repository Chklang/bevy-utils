mod common;

use bevy::prelude::*;
use bevy_fluent_dynamic::{I18nReady, I18nState, LocaleCommandsExt, LocalizedText, TranslationInfos};
use unic_langid::langid;

#[derive(Resource, Default)]
struct ReadyEventTriggered(bool);

#[test]
fn test_lifecycle_discovery_and_locale_switching() {
    let mut app = common::create_test_app();
    app.init_resource::<ReadyEventTriggered>();

    app.add_observer(

        |_trigger: On<I18nReady>, mut triggered: ResMut<ReadyEventTriggered>| {
            triggered.0 = true;
        },
    );

    assert_eq!(
        *app.world().resource::<State<I18nState>>().get(),
        I18nState::LoadingLocales
    );

    let early_entity = app
        .world_mut()
        .spawn((Text::new("placeholder"), LocalizedText::new("hello")))
        .id();

    common::wait_until_ready(&mut app);

    assert!(app.world().resource::<ReadyEventTriggered>().0);

    let langs = app.world().resource::<TranslationInfos>().langs();
    assert_eq!(langs.len(), 3);
    assert_eq!(langs[0].0, langid!("en-US"));
    assert_eq!(langs[1].0, langid!("fr-FR"));
    assert_eq!(langs[2].0, langid!("ja"));

    assert_eq!(
        app.world().get::<Text>(early_entity).unwrap().0,
        "Hello World!"
    );

    let late_entity = app
        .world_mut()
        .spawn((Text::new("placeholder"), LocalizedText::new("farewell")))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Text>(late_entity).unwrap().0,
        "Goodbye!"
    );

    app.world_mut().commands().set_locale(langid!("fr-FR"));
    app.update();

    assert_eq!(
        app.world().get::<Text>(early_entity).unwrap().0,
        "Bonjour le monde !"
    );
    assert_eq!(
        app.world().get::<Text>(late_entity).unwrap().0,
        "Au revoir !"
    );
}
