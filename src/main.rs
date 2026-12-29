//! Arena Bevy — Tranche 8 · arena 2D/3D y mini juego de plataformas.
//!
//! Este archivo solo declara los módulos y registra plugins, recursos, estados y
//! sistemas. La lógica de juego vive en `config`, `comun`, `arena2d`, `arena3d`,
//! `hud`, `audio`, `record`, `inicio` y `plataformas`.

mod arena2d;
mod arena3d;
mod audio;
mod comun;
mod config;
mod hud;
mod inicio;
mod plataformas;
mod record;

use bevy::prelude::*;

use crate::arena2d::{
    animar_particulas, apuntar_y_disparar, colisiones_enemigo_jugador,
    colisiones_proyectil_enemigo, gestionar_oleadas, iniciar_partida, mover_enemigos,
    mover_jugador, mover_proyectiles,
};
use crate::arena3d::{
    animar_particulas_3d, apuntar_y_disparar_3d, colisiones_enemigo_jugador_3d,
    colisiones_proyectil_enemigo_3d, gestionar_oleadas_3d, iniciar_arena_3d, mover_enemigos_3d,
    mover_nave_3d, mover_proyectiles_3d,
};
use crate::comun::{
    ALTO_VENTANA, ANCHO_VENTANA, Aparicion, Azar, CadenciaDisparo, EstadoJuego, FaseUpdate, Oleada,
    Pausa, Puntaje, Puntero, SaludJugador, activar_camara_2d, activar_camara_3d, partida_sin_pausa,
};
use crate::config::ConfigJuego;
use crate::hud::{
    ContadorFps, UltimoTitulo, actualizar_botones, actualizar_pantallas, actualizar_textos,
    al_activar_boton, controlar_entrada, mostrar_fps,
};
use crate::inicio::{iniciar, limpiar_partida, plugin_assets};
use crate::plataformas::{
    ProgresoPlataformas, actualizar_tiempo_plataformas, comprobar_meta_plataformas,
    iniciar_plataformas, mover_jugador_plataformas, recoger_monedas_plataformas,
};
use crate::record::{Record, RecordPlataformas, guardar_record_si_toca};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.028, 0.036, 0.065)))
        .init_resource::<ContadorFps>()
        .init_resource::<UltimoTitulo>()
        .init_resource::<Puntero>()
        .init_resource::<Pausa>()
        .init_resource::<ConfigJuego>()
        .init_resource::<Record>()
        .init_resource::<RecordPlataformas>()
        .init_resource::<ProgresoPlataformas>()
        .init_resource::<SaludJugador>()
        .init_resource::<Puntaje>()
        .init_resource::<Oleada>()
        .init_resource::<Aparicion>()
        .init_resource::<CadenciaDisparo>()
        .init_resource::<Azar>()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Arena Bevy · Tranche 8".into(),
                        resolution: (ANCHO_VENTANA, ALTO_VENTANA).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(plugin_assets()),
        )
        .init_state::<EstadoJuego>()
        .configure_sets(
            Update,
            (
                FaseUpdate::Entrada,
                FaseUpdate::Simulacion,
                FaseUpdate::Presentacion,
            )
                .chain(),
        )
        .add_systems(Startup, iniciar)
        .add_systems(OnEnter(EstadoJuego::Jugando), iniciar_partida)
        .add_systems(
            OnEnter(EstadoJuego::Menu),
            (limpiar_partida, activar_camara_2d).chain(),
        )
        .add_systems(
            OnEnter(EstadoJuego::Escena3d),
            (iniciar_arena_3d, activar_camara_3d).chain(),
        )
        .add_systems(
            OnEnter(EstadoJuego::Plataformas),
            (iniciar_plataformas, activar_camara_2d).chain(),
        )
        .add_systems(Update, controlar_entrada.in_set(FaseUpdate::Entrada))
        .add_systems(
            Update,
            (
                mover_jugador,
                apuntar_y_disparar,
                mover_proyectiles,
                mover_enemigos,
                colisiones_proyectil_enemigo,
                colisiones_enemigo_jugador,
                gestionar_oleadas,
                animar_particulas,
            )
                .chain()
                .run_if(in_state(EstadoJuego::Jugando))
                .run_if(partida_sin_pausa)
                .in_set(FaseUpdate::Simulacion),
        )
        .add_systems(
            Update,
            (
                mover_nave_3d,
                apuntar_y_disparar_3d,
                mover_proyectiles_3d,
                mover_enemigos_3d,
                colisiones_proyectil_enemigo_3d,
                colisiones_enemigo_jugador_3d,
                gestionar_oleadas_3d,
                animar_particulas_3d,
            )
                .chain()
                .run_if(in_state(EstadoJuego::Escena3d))
                .run_if(partida_sin_pausa)
                .in_set(FaseUpdate::Simulacion),
        )
        .add_systems(
            Update,
            (
                actualizar_tiempo_plataformas,
                mover_jugador_plataformas,
                recoger_monedas_plataformas,
                comprobar_meta_plataformas,
            )
                .chain()
                .run_if(in_state(EstadoJuego::Plataformas))
                .run_if(partida_sin_pausa)
                .in_set(FaseUpdate::Simulacion),
        )
        .add_systems(
            Update,
            (
                actualizar_pantallas,
                actualizar_textos,
                actualizar_botones,
                mostrar_fps,
                guardar_record_si_toca,
            )
                .chain()
                .in_set(FaseUpdate::Presentacion),
        )
        .add_observer(al_activar_boton)
        .run();
}
