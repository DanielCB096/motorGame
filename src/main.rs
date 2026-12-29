//! Arena Bevy — Tranche 10 · arena 2D/3D y plataformas 2D/3D.
//!
//! Este archivo solo declara los módulos y registra plugins, recursos, estados y
//! sistemas. La lógica de juego vive en `config`, `comun`, `arena2d`, `arena3d`,
//! `hud`, `audio`, `record`, `inicio`, `mundo3d`, `plataformas_comun`,
//! `plataformas` y `plataformas3d`.

mod arena2d;
mod arena3d;
mod audio;
mod comun;
mod config;
mod hud;
mod inicio;
mod modelo_jugador;
mod mundo3d;
mod plataformas;
mod plataformas3d;
mod plataformas_comun;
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
use crate::modelo_jugador::{
    RecursosModeloJugador, animar_jugador_modelo, configurar_animaciones_modelo,
    construir_grafo_modelo_jugador, pausar_animaciones_modelo, preparar_carga_modelo_jugador,
};
use crate::plataformas::{
    comprobar_meta_plataformas, iniciar_plataformas, mover_jugador_plataformas,
    recoger_monedas_plataformas,
};
use crate::plataformas_comun::{ProgresoPlataformas, actualizar_tiempo_plataformas};
use crate::plataformas3d::{
    comprobar_meta_plataformas3d, iniciar_plataformas3d, mover_jugador_plataformas3d,
    orientar_jugador_plataformas3d, recoger_monedas_plataformas3d,
};
use crate::record::{Record, RecordPlataformas, RecordPlataformas3d, guardar_record_si_toca};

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
        .init_resource::<RecordPlataformas3d>()
        .init_resource::<ProgresoPlataformas>()
        .init_resource::<RecursosModeloJugador>()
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
                        title: "Arena Bevy · Tranche 10".into(),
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
        .add_systems(
            OnEnter(EstadoJuego::Plataformas3d),
            (
                preparar_carga_modelo_jugador,
                iniciar_plataformas3d,
                activar_camara_3d,
            )
                .chain(),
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
                actualizar_tiempo_plataformas,
                mover_jugador_plataformas3d,
                orientar_jugador_plataformas3d,
                recoger_monedas_plataformas3d,
                comprobar_meta_plataformas3d,
                animar_jugador_modelo,
            )
                .chain()
                .run_if(in_state(EstadoJuego::Plataformas3d))
                .run_if(partida_sin_pausa)
                .in_set(FaseUpdate::Simulacion),
        )
        .add_systems(
            Update,
            (
                construir_grafo_modelo_jugador,
                configurar_animaciones_modelo,
                pausar_animaciones_modelo,
            )
                .chain(),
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
