use std::time::Duration;

use bevy::time::common_conditions::on_real_timer;
use bevy::{
    asset::AssetMetaCheck,
    color::palettes::css::{BLACK, RED, WHITE},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button, observe},
};
use bevy_fluent::Locale;
use chrono::Local;
use rand::seq::IndexedRandom;
use unic_langid::LanguageIdentifier;

use bevy_fluent_dynamic::{
    FontConfig, I18nPlugin, I18nState, LocaleCommandsExt, LocalizedText, TranslationInfos,
};

use bevy_assets_manifest::{AssetFileType, AssetFiles, AssetsPlugin, ManifestState};

fn main() {
    let default_lang: LanguageIdentifier = "fr-FR".parse().unwrap();
    App::new()
        // Configure default plugin for wasm compatibility
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        // Automatically adapt the game to the browser window size
                        fit_canvas_to_parent: true,
                        // Prevents the browser from blocking keys (space, arrows, etc.)
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        // Load manifest
        .add_plugins(AssetsPlugin::default())
        // Plugin for translation
        .add_plugins(
            I18nPlugin::new().with_default_font(FontConfig::new("fonts/Pacifico-Regular.ttf")),
        )
        .insert_resource(Locale::new(default_lang.clone()).with_default(default_lang))
        // Setup UI & music
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, background_music)
        // Show menu with manifest is loaded (to list all available backgrounds)
        .add_systems(OnEnter(ManifestState::Loaded), setup_menu)
        // Resize background on resive window & animate buttons
        .add_systems(Update, (resize_background_cover, handle_ui_events))
        // Show all translations flags
        .add_systems(OnEnter(I18nState::Ready), spawn_flags_when_loaded)
        // Timer
        .init_resource::<ClockRefreshTimer>()
        .add_systems(
            Update,
            update_system_clock.run_if(on_real_timer(Duration::from_secs(1))),
        )
        .run();
}

fn background_music(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        // Load the background music from the assets/ folder
        AudioPlayer::new(asset_server.load("audio/the_mountain-dark-trailer-637781.mp3")),
        // Configure infinite looping playback for background music
        PlaybackSettings::LOOP,
    ));
}

fn setup_camera(mut commands: Commands) {
    // In Bevy 0.20, spawn the Camera2d component directly
    // IsDefaultUiCamera explicitly tells the UI to target this camera
    commands.spawn((Camera2d, IsDefaultUiCamera));
}

// A marker (Component) to easily target our background image
#[derive(Component)]
struct BackgroundImage;

/// Marker for the top bar that will receive the flags
#[derive(Component)]
struct FlagBar;

#[derive(Component)]
struct ButtonsBar;
#[derive(Component)]
struct ButtonOptions;

/// Component attached to each flag button to store the target language
#[derive(Component)]
struct LanguageButton {
    lang_id: LanguageIdentifier,
}

#[derive(Component)]
struct SystemClockText;

#[derive(Resource)]
#[derive(Default)]
struct ClockRefreshTimer();

fn setup_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    asset_files: Res<AssetFiles>,
) {
    // Load the background texture
    let backgrounds = asset_files
        .list_dir("backgrounds")
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            AssetFileType::Directory(_) => None,
            AssetFileType::File(f) => Some(f),
        })
        .collect::<Vec<_>>();
    let mut rng = rand::rng();
    let background_handle = backgrounds.choose(&mut rng).unwrap();

    let background_handle = asset_server.load(format!("backgrounds/{}", background_handle.name()));

    // 1. PURE background image (covers entire screen)
    commands.spawn((
        ImageNode {
            image: background_handle,
            image_mode: NodeImageMode::Stretch,
            ..Default::default()
        },
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        BackgroundImage,
    ));

    // 1b. Titre du jeu
    commands
        .spawn((Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },))
        .with_children(|parent| {
            // --- SECTION DU HAUT (Titre à 20% du haut/gauche) ---
            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    // Crée l'écartement de 20% par rapport au haut et à la gauche
                    ..default()
                },))
                .with_children(|title_parent| {
                    title_parent.spawn((
                        Text::default(),
                        TextFont {
                            font_size: FontSize::Px(60.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        LocalizedText::new("GAME_TITLE"),
                    ));
                });
        });

    // 2. Boutons de l'interface
    commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|root| {
            // 1. FlagBar positionnée en haut à gauche sans bloquer le reste de l'écran
            root.spawn((
                FlagBar,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(15.0),
                    left: Val::Px(15.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));

            // System clock positioned top-right of the screen
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(15.0),
                    right: Val::Px(15.0),
                    ..default()
                },
                children![(
                    SystemClockText,
                    Text::new(Local::now().format("%H:%M:%S").to_string()),
                    TextFont {
                        font_size: FontSize::Px(28.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    LocalizedText::new("timer-system")
                        .with_arg("time", Local::now().format("%H:%M:%S").to_string())
                )],
            ));

            // Center column of buttons in middle of screen
            root.spawn((
                ButtonsBar,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(15.0),
                    ..default()
                },
                children![
                    (
                        button("start-game"),
                        observe(|_activate: On<Activate>| {
                            println!("Bouton Démarrer cliqué !");
                        }),
                    ),
                    (
                        ButtonOptions,
                        button("options"),
                        observe(|_activate: On<Activate>, mut commands: Commands| {
                            println!("Bouton Options cliqué !");
                            commands.run_system_cached(add_button_test);
                        }),
                    ),
                    (
                        button("exit"),
                        observe(
                            |_activate: On<Activate>, mut app_exit: MessageWriter<AppExit>| {
                                println!("Bouton Quitter cliqué !");
                                app_exit.write(AppExit::Success);
                            }
                        ),
                    ),
                ],
            ));
        });
}

fn add_button_test(mut commands: Commands, flag_bar_query: Query<Entity, With<ButtonsBar>>) {
    println!("Spawn OK");

    let Ok(flag_bar_entity) = flag_bar_query.single() else {
        return;
    };

    commands.entity(flag_bar_entity).with_children(|parent| {
        parent.spawn((
            button("start-game"),
            observe(|_activate: On<Activate>, mut commands: Commands| {
                println!("Bouton Options cliqué !");
                commands.run_system_cached(add_button_test);
            }),
        ));
    });
}

fn button(label: &str) -> impl Bundle {
    (
        // The headless button widget. It handles pointer/keyboard input and pressed-state
        // tracking for us; we only provide the look below.
        Button,
        // `Hovered` is used by the picking backend to track if the pointer is over the button.
        Hovered::default(),
        Node {
            width: Val::Px(200.0),
            height: Val::Px(50.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(Color::WHITE),
        BackgroundColor(NORMAL_BUTTON),
        children![(
            Text::default(),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(Color::WHITE),
            TextShadow::default(),
            LocalizedText::new(label),
        )],
    )
}

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);
// UI event listener system that triggers callbacks
fn handle_ui_events(
    mut buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, mut color, mut border_color) in &mut buttons_query {
        match (hovered.get(), pressed) {
            // Pressed (and, since you can only press what you're hovering, also hovered).
            (_, true) => {
                *color = PRESSED_BUTTON.into();
                border_color.set_all(RED);
            }
            // Hovered but not pressed.
            (true, false) => {
                *color = HOVERED_BUTTON.into();
                border_color.set_all(WHITE);
            }
            // Neither hovered nor pressed.
            (false, false) => {
                *color = NORMAL_BUTTON.into();
                border_color.set_all(BLACK);
            }
        }
    }
}

// 3. Update backgrund size with resize window event
fn resize_background_cover(
    windows: Query<&Window>,
    images: Res<Assets<Image>>,
    mut bg_query: Query<(&mut Node, &ImageNode), With<BackgroundImage>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let window_width = window.width();
    let window_height = window.height();

    // Prevent division by zero if window is minimized
    if window_width == 0.0 || window_height == 0.0 {
        return;
    }

    for (mut node, image_node) in &mut bg_query {
        // Get the actual dimensions of the loaded image
        if let Some(image) = images.get(&image_node.image) {
            let image_width = image.width() as f32;
            let image_height = image.height() as f32;

            let window_ratio = window_width / window_height;
            let image_ratio = image_width / image_height;

            if window_ratio > image_ratio {
                // Window is wider than image: clip on width
                node.width = Val::Vw(100.0); // 100% of window width
                let height_needed = window_width / image_ratio;
                node.height = Val::Px(height_needed);

                // Vertical centering (image overflows equally top and bottom)
                node.top = Val::Px((window_height - height_needed) / 2.0);
                node.left = Val::Px(0.0);
            } else {
                // Window is taller than image: clip on height
                node.height = Val::Vh(100.0); // 100% of window height
                let width_needed = window_height * image_ratio;
                node.width = Val::Px(width_needed);

                // Horizontal centering (image overflows equally left and right)
                node.left = Val::Px((window_width - width_needed) / 2.0);
                node.top = Val::Px(0.0);
            }
        }
    }
}

/// 2. Inspect `LoadedFolder` via `AssetServer` to detect `ico.png` and create buttons
fn spawn_flags_when_loaded(
    mut commands: Commands,
    state: Res<TranslationInfos>,
    flag_bar_query: Query<Entity, With<FlagBar>>,
) {
    let Ok(flag_bar_entity) = flag_bar_query.single() else {
        return;
    };

    // Retrieve `LoadedFolder` after loading completes
    let detected_flags = state.langs();

    // Generate button children in top-left bar
    commands.entity(flag_bar_entity).with_children(|top_bar| {
        for (lang_id, icon_handle) in detected_flags {
            top_bar
                .spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        width: Val::Px(48.0),
                        height: Val::Px(32.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Color::WHITE),
                    LanguageButton {
                        lang_id: lang_id.clone(),
                    },
                ))
                .observe(|_activated: On<Activate>, mut commands: Commands| {
                    commands.run_system_cached(handle_language_buttons);
                })
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(icon_handle.clone()),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                    ));
                });
        }
    });
}

fn handle_language_buttons(
    mut commands: Commands,
    locale: ResMut<Locale>,
    pressed_query: Query<&LanguageButton, Added<Pressed>>,
    mut style_query: Query<(&Hovered, &LanguageButton, &mut BorderColor, Has<Pressed>)>,
) {
    // 1. Language change when `Pressed` component is added to button
    for lang_btn in &pressed_query {
        commands.set_locale(lang_btn.lang_id.clone());
    }

    // 2. Visual update (golden border if active, gray on hover, white otherwise)
    for (hovered, lang_btn, mut border_color, is_pressed) in &mut style_query {
        if is_pressed || locale.requested == lang_btn.lang_id {
            *border_color = BorderColor::all(Color::srgb(1.0, 0.8, 0.0));
        } else if hovered.0 {
            *border_color = BorderColor::all(Color::srgb(0.7, 0.7, 0.7));
        } else {
            *border_color = BorderColor::all(Color::WHITE);
        }
    }
}

fn update_system_clock(mut query: Query<&mut LocalizedText, With<SystemClockText>>) {
    let current_time = Local::now().format("%H:%M:%S").to_string();
    for mut text in &mut query {
        text.set_arg("time", current_time.clone());
    }
}
