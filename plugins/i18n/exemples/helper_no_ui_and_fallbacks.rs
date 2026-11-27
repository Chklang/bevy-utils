use bevy::prelude::*;
use i18n::{LocalizedText, MissingKeyFallback, TranslationInfos};

// 1. Utilisation hors UI (logs, noms d'objets, titres de fenêtre, etc.)
fn log_game_messages(i18n: Res<TranslationInfos>) {
    // Clé simple -> retourne directement une String
    let title = i18n.t("hello");

    // Clé paramétrée hors UI -> `true` retire les marques Unicode invisibles
    let welcome = i18n.t_args(
        "greeting",
        &[("name", "Alice".into()), ("coins", 12.into())],
        true,
    );

    info!("{title} - {welcome}");
}

// 2. Configuration du fallback global et par entité
fn setup_fallback_examples(
    mut commands: Commands,
    mut i18n: ResMut<TranslationInfos>,
) {
    // Optionnel : changer la stratégie globale (par défaut : MissingKeyFallback::ShowKey)
    i18n.set_missing_key_fallback(MissingKeyFallback::Placeholder("[MISSING]".into()));

    // Utilisera "[MISSING]" si "untranslated-key" n'existe pas
    commands.spawn((
        Text::new("..."),
        LocalizedText::new("untranslated-key"),
    ));

    // Utilisera son propre texte de repli "Default Label" si "another-missing-key" n'existe pas
    commands.spawn((
        Text::new("..."),
        LocalizedText::new("another-missing-key").with_fallback("Default Label"),
    ));
}
