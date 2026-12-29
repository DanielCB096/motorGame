//! Arranque de la aplicación: plugin de assets, estado inicial, cámara, fondo,
//! audio, sprites, UI y limpieza de entidades de partida.

use bevy::prelude::*;

use crate::arena2d::{EntidadJuego, SpritesJuego};
use crate::arena3d::EntidadEscena3d;
use crate::audio::cargar_audio;
use crate::comun::{
    ALTO_ARENA, ANCHO_ARENA, Azar, Camara2dJuego, Camara3dJuego, GROSOR_BORDE, MITAD_ALTO_ARENA,
    MITAD_ANCHO_ARENA, Oleada,
};
use crate::config::ConfigJuego;
use crate::hud::crear_interfaz;
use crate::mundo3d::transform_camara_3d;
use crate::plataformas::EntidadPlataformas;
use crate::plataformas3d::EntidadPlataformas3d;
use crate::record::Record;

#[cfg(target_arch = "wasm32")]
pub(crate) fn plugin_assets() -> AssetPlugin {
    AssetPlugin {
        meta_check: bevy::asset::AssetMetaCheck::Never,
        ..default()
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn plugin_assets() -> AssetPlugin {
    AssetPlugin::default()
}
pub(crate) fn iniciar(
    mut commands: Commands,
    activos: Res<AssetServer>,
    config: Res<ConfigJuego>,
    record: Res<Record>,
    mut oleada: ResMut<Oleada>,
    mut azar: ResMut<Azar>,
) {
    commands.spawn((Camara2dJuego, Camera2d, IsDefaultUiCamera));
    commands.spawn((
        Camara3dJuego,
        Camera3d::default(),
        AmbientLight {
            color: Color::srgb(0.72, 0.8, 1.0),
            brightness: 180.0,
            ..default()
        },
        Camera {
            is_active: false,
            ..default()
        },
        // Cámara cenital inclinada fija: muestra toda la arena 3D y conserva
        // la correspondencia entre pantalla, ratón y plano de juego.
        transform_camara_3d(),
    ));

    // Suelo y bordes de la arena (cámara cenital fija, 1 unidad = 1 píxel lógico).
    let color_suelo = Color::srgb(0.075, 0.102, 0.172);
    let color_borde = Color::srgb(0.24, 0.52, 0.72);
    commands.spawn((
        Sprite::from_color(color_suelo, Vec2::new(ANCHO_ARENA, ALTO_ARENA)),
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    for (tamano, posicion) in [
        (
            Vec2::new(ANCHO_ARENA, GROSOR_BORDE),
            Vec2::new(0.0, MITAD_ALTO_ARENA - GROSOR_BORDE * 0.5),
        ),
        (
            Vec2::new(ANCHO_ARENA, GROSOR_BORDE),
            Vec2::new(0.0, -MITAD_ALTO_ARENA + GROSOR_BORDE * 0.5),
        ),
        (
            Vec2::new(GROSOR_BORDE, ALTO_ARENA),
            Vec2::new(-MITAD_ANCHO_ARENA + GROSOR_BORDE * 0.5, 0.0),
        ),
        (
            Vec2::new(GROSOR_BORDE, ALTO_ARENA),
            Vec2::new(MITAD_ANCHO_ARENA - GROSOR_BORDE * 0.5, 0.0),
        ),
    ] {
        commands.spawn((
            Sprite::from_color(color_borde, tamano),
            Transform::from_xyz(posicion.x, posicion.y, -9.0),
        ));
    }

    crear_interfaz(&mut commands);
    cargar_audio(&mut commands, &activos);
    commands.insert_resource(SpritesJuego {
        jugador: activos.load(config.datos.sprites.jugador.clone()),
        enemigo: activos.load(config.datos.sprites.enemigo.clone()),
        proyectil: activos.load(config.datos.sprites.proyectil.clone()),
        particula: activos.load(config.datos.sprites.particula.clone()),
    });

    oleada.inicio_perimetro = azar.flotante();
    info!(
        "Configuracion cargada: {} | version {} | {} oleadas | oleada 1: {} enemigos | max activos {}",
        config.ruta.display(),
        config.datos.version,
        config.datos.oleadas.enemigos.len(),
        config.datos.total_enemigos_oleada(1),
        config.datos.enemigos.max_activos
    );
    info!(
        "Sprites: jugador={} | enemigo={} | proyectil={} | particula={}",
        config.datos.sprites.jugador,
        config.datos.sprites.enemigo,
        config.datos.sprites.proyectil,
        config.datos.sprites.particula
    );
    info!(
        "Arena Bevy · Tranche 10 · menu listo | record {} | archivo {}",
        record.maximo,
        record.ruta.display()
    );
    if let Some(aviso) = &config.aviso {
        warn!("Configuracion: {aviso}");
    }
    if let Some(aviso) = &record.aviso {
        warn!("Record: {aviso}");
    }
}
#[allow(clippy::type_complexity)]
pub(crate) fn limpiar_partida(
    mut commands: Commands,
    entidades: Query<
        Entity,
        Or<(
            With<EntidadJuego>,
            With<EntidadEscena3d>,
            With<EntidadPlataformas>,
            With<EntidadPlataformas3d>,
        )>,
    >,
) {
    for entidad in &entidades {
        commands.entity(entidad).despawn();
    }
}
