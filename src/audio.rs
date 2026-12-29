//! Audio: carga de música/SFX y volúmenes.

use bevy::audio::Volume;
use bevy::prelude::*;

pub(crate) const VOLUMEN_MUSICA: f32 = 0.18;
pub(crate) const VOLUMEN_DISPARO: f32 = 0.16;
pub(crate) const VOLUMEN_IMPACTO: f32 = 0.20;
#[derive(Resource)]
pub(crate) struct RecursosAudio {
    pub(crate) disparo: Handle<AudioSource>,
    pub(crate) impacto: Handle<AudioSource>,
}
pub(crate) fn cargar_audio(commands: &mut Commands, activos: &AssetServer) {
    let musica = activos.load("audio/musica.ogg");
    let disparo = activos.load("audio/disparo.ogg");
    let impacto = activos.load("audio/impacto.ogg");
    commands.insert_resource(RecursosAudio { disparo, impacto });
    commands.spawn((
        AudioPlayer::new(musica),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(VOLUMEN_MUSICA)),
    ));
    info!(
        "Audio: musica en bucle (volumen {VOLUMEN_MUSICA}) y SFX de disparo e impacto preparados"
    );
}

#[cfg(test)]
mod pruebas {
    use std::fs;
    use std::path::Path;

    #[test]
    fn recursos_de_audio_existen() {
        for nombre in ["musica.ogg", "disparo.ogg", "impacto.ogg"] {
            let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("audio")
                .join(nombre);
            assert!(ruta.is_file(), "falta {ruta:?}");
            assert!(fs::metadata(&ruta).unwrap().len() > 1000);
        }
    }
}
