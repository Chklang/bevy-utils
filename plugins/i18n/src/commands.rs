use bevy::{ecs::system::SystemState, prelude::*};
use bevy_fluent::{Locale, LocalizationBuilder};
use unic_langid::LanguageIdentifier;

use crate::resources::{refresh_all_texts, TranslationInfos};

pub trait LocaleCommandsExt {
    /// Updates the active locale and immediately refreshes all displayed `LocalizedText` entities.
    fn set_locale(&mut self, lang_id: LanguageIdentifier);
}

impl LocaleCommandsExt for Commands<'_, '_> {
    fn set_locale(&mut self, lang_id: LanguageIdentifier) {
        self.queue(move |world: &mut World| {
            if let Some(mut locale) = world.get_resource_mut::<Locale>() {
                *locale = Locale::new(lang_id.clone()).with_default("en-US".parse().unwrap());
            }

            let mut state: SystemState<(LocalizationBuilder, ResMut<TranslationInfos>)> =
                SystemState::new(world);

            let (localization_builder, mut translation_infos) = state.get_mut(world).unwrap();
            let loc = localization_builder.build(&translation_infos.folder_handle);
            translation_infos.localization = loc;
            translation_infos.set_active_locale(lang_id);

            state.apply(world);

            refresh_all_texts(world);
        });
    }
}
