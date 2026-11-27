use bevy::{
    asset::{
        AssetPlugin,
        io::{AssetSourceBuilder, AssetSourceId, memory::Dir},
    },
    prelude::*,
    state::app::StatesPlugin,
};
use bevy_fluent::{FluentPlugin, Locale};
use bevy_fluent_dynamic::{I18nPlugin, I18nState};
use std::path::Path;
use unic_langid::langid;

pub fn create_test_app() -> App {
    let dir = Dir::default();
    
    // Macro to register a locale in one line
    macro_rules! insert_locale {
        ($lang:expr) => {
            dir.insert_asset(
                Path::new(concat!("locales/", $lang, "/ico.png")),
                b"fake_png_bytes",
            );
            dir.insert_asset(
                Path::new(concat!("locales/", $lang, "/main.ftl")),
                include_bytes!(concat!("fixtures/locales/", $lang, "/main.ftl")).as_slice(),
            );
            dir.insert_asset(
                Path::new(concat!("locales/", $lang, "/main.ftl.ron")),
                include_bytes!(concat!("fixtures/locales/", $lang, "/main.ftl.ron")).as_slice(),
            );
        };
    }

    dir.insert_asset(
        Path::new("manifest.json"),
        include_bytes!("fixtures/manifest.json").as_slice(),
    );

    insert_locale!("en-US");
    insert_locale!("fr-FR");
    insert_locale!("ja");

    dir.insert_asset(Path::new("fonts/pixel_latin.ttf"), b"fake_ttf_latin");
    dir.insert_asset(Path::new("fonts/noto_jp.ttf"), b"fake_ttf_jp");

    let mut app = App::new();

    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || {
            Box::new(bevy::asset::io::memory::MemoryAssetReader { root: dir.clone() })
        }),
    );

    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        StatesPlugin,
        FluentPlugin,
        I18nPlugin::new(),
    ));

    app.insert_resource(Locale::new(langid!("en-US")).with_default(langid!("en-US")));

    app.init_asset::<Image>();
    app.init_asset::<Font>();

    app
}

pub fn wait_until_ready(app: &mut App) {
    for _ in 0..100 {
        app.update();
        if *app.world().resource::<State<I18nState>>().get() == I18nState::Ready {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    let manifest_state = app
        .world()
        .get_resource::<State<bevy_assets_manifest::ManifestState>>()
        .map(|s| format!("{:?}", s.get()));
    let i18n_state = app.world().resource::<State<I18nState>>().get();

    panic!(
        "Plugin failed to transition to I18nState::Ready (ManifestState: {:?}, I18nState: {:?})",
        manifest_state, i18n_state
    );
}
