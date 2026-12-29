//! Audio: carga de música/SFX y volúmenes.

use bevy::audio::Volume;
use bevy::prelude::*;

pub(crate) const VOLUMEN_MUSICA: f32 = 0.18;
pub(crate) const VOLUMEN_DISPARO: f32 = 0.16;
pub(crate) const VOLUMEN_IMPACTO: f32 = 0.20;
pub(crate) const VOLUMEN_SALTO: f32 = 0.18;
pub(crate) const VOLUMEN_MONEDA: f32 = 0.16;
pub(crate) const VOLUMEN_META: f32 = 0.24;
#[derive(Resource)]
pub(crate) struct RecursosAudio {
    pub(crate) disparo: Handle<AudioSource>,
    pub(crate) impacto: Handle<AudioSource>,
    pub(crate) salto: Handle<AudioSource>,
    pub(crate) moneda: Handle<AudioSource>,
    pub(crate) meta: Handle<AudioSource>,
}
pub(crate) fn cargar_audio(commands: &mut Commands, activos: &AssetServer) {
    let musica = activos.load("audio/musica.ogg");
    let disparo = activos.load("audio/disparo.ogg");
    let impacto = activos.load("audio/impacto.ogg");
    let salto = activos.load("audio/salto.ogg");
    let moneda = activos.load("audio/moneda.ogg");
    let meta = activos.load("audio/meta.ogg");
    commands.insert_resource(RecursosAudio {
        disparo,
        impacto,
        salto,
        moneda,
        meta,
    });
    commands.spawn((
        AudioPlayer::new(musica),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(VOLUMEN_MUSICA)),
    ));
    info!(
        "Audio: musica en bucle (volumen {VOLUMEN_MUSICA}) y SFX de disparo e impacto preparados"
    );
    info!("Audio de plataformas: salto, moneda y meta preparados");
}
pub(crate) fn reproducir_salto(commands: &mut Commands, audio: &RecursosAudio) {
    commands.spawn((
        AudioPlayer::new(audio.salto.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_SALTO)),
    ));
}
pub(crate) fn reproducir_moneda(commands: &mut Commands, audio: &RecursosAudio) {
    commands.spawn((
        AudioPlayer::new(audio.moneda.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_MONEDA)),
    ));
}
pub(crate) fn reproducir_meta(commands: &mut Commands, audio: &RecursosAudio) {
    commands.spawn((
        AudioPlayer::new(audio.meta.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_META)),
    ));
}

#[cfg(test)]
mod pruebas {
    use std::fs;
    use std::path::Path;

    #[test]
    fn recursos_de_audio_existen() {
        for nombre in [
            "musica.ogg",
            "disparo.ogg",
            "impacto.ogg",
            "salto.ogg",
            "moneda.ogg",
            "meta.ogg",
        ] {
            let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("audio")
                .join(nombre);
            assert!(ruta.is_file(), "falta {ruta:?}");
            assert!(fs::metadata(&ruta).unwrap().len() > 1000);
        }
    }
}
