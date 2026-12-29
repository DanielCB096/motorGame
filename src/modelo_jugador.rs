//! Modelo glTF del jugador de plataformas 3D: carga, grafo de animaciones y
//! transiciones Idle/Running_A/Jump_Idle. La primitiva del Tranche 9 queda como
//! alternativa cuando `plataformas_3d.usar_modelo_gltf` es `false`.

use std::time::Duration;

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::comun::{EstadoJuego, Pausa};
use crate::config::ConfigJuego;
use crate::mundo3d::ESCALA_3D;
use crate::plataformas3d::CuerpoJugador3d;

pub(crate) const MODELO_JUGADOR_GLTF: &str = "modelos/knight.glb";
pub(crate) const ESCALA_MODELO_JUGADOR: f32 = 0.62;
/// El modelo se exporta mirando a +Z; el movimiento se orienta con atan2(x, z).
pub(crate) const MIRADA_BASE_MODELO: f32 = 0.0;
const ANIM_IDLE: &str = "Idle";
const ANIM_CORRER: &str = "Running_A";
const ANIM_AIRE: &str = "Jump_Idle";

#[derive(Clone, Copy)]
struct NodosAnimacionJugador {
    idle: AnimationNodeIndex,
    correr: AnimationNodeIndex,
    aire: AnimationNodeIndex,
}

#[derive(Resource, Default)]
pub(crate) struct RecursosModeloJugador {
    inicializado: bool,
    pub(crate) habilitado: bool,
    gltf: Option<Handle<Gltf>>,
    grafo: Option<Handle<AnimationGraph>>,
    animaciones: Option<NodosAnimacionJugador>,
}

/// Marca el `AnimationPlayer` que Bevy crea dentro de la escena glTF.
#[derive(Component)]
pub(crate) struct AnimacionJugador;

pub(crate) fn preparar_carga_modelo_jugador(
    mut modelo: ResMut<RecursosModeloJugador>,
    activos: Res<AssetServer>,
    config: Res<ConfigJuego>,
) {
    if modelo.inicializado {
        return;
    }
    let habilitado = config.datos.plataformas_3d.usar_modelo_gltf;
    modelo.inicializado = true;
    modelo.habilitado = habilitado;
    if habilitado {
        modelo.gltf = Some(activos.load(MODELO_JUGADOR_GLTF));
        info!("Modelo glTF del jugador: cargando {MODELO_JUGADOR_GLTF}");
    } else {
        info!("Modelo glTF del jugador desactivado por config; se usara la primitiva");
    }
}

/// Construye el grafo en cuanto el `Gltf` y sus clips están cargados.
pub(crate) fn construir_grafo_modelo_jugador(
    mut modelo: ResMut<RecursosModeloJugador>,
    activos: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut grafos: ResMut<Assets<AnimationGraph>>,
) {
    if !modelo.habilitado || modelo.grafo.is_some() {
        return;
    }
    let Some(handle) = modelo.gltf.as_ref() else {
        return;
    };
    if !activos.is_loaded_with_dependencies(handle) {
        return;
    }
    let Some(gltf) = gltfs.get(handle) else {
        return;
    };
    let clips: Option<Vec<_>> = [ANIM_IDLE, ANIM_CORRER, ANIM_AIRE]
        .iter()
        .map(|nombre| gltf.named_animations.get(*nombre).cloned())
        .collect();
    let Some(clips) = clips else {
        error!(
            "El modelo {MODELO_JUGADOR_GLTF} no contiene las animaciones esperadas: {ANIM_IDLE}, {ANIM_CORRER}, {ANIM_AIRE}"
        );
        modelo.habilitado = false;
        return;
    };
    let (grafo, nodos) = AnimationGraph::from_clips(clips);
    let Some(&idle) = nodos.first() else {
        return;
    };
    modelo.grafo = Some(grafos.add(grafo));
    modelo.animaciones = Some(NodosAnimacionJugador {
        idle,
        correr: nodos[1],
        aire: nodos[2],
    });
    info!(
        "Modelo glTF del jugador cargado: {} animaciones en el archivo; conectando Idle, Running_A y Jump_Idle",
        gltf.animations.len()
    );
}

/// Marca el reproductor de la escena recién instanciada. La escena del GLB
/// crea su propio `AnimationPlayer` hijo; el jugador físico solo es el padre
/// de la raíz `WorldAssetRoot`.
pub(crate) fn al_instanciar_modelo_jugador(
    listo: On<WorldInstanceReady>,
    mut commands: Commands,
    hijos: Query<&Children>,
    reproductores: Query<Entity, With<AnimationPlayer>>,
) {
    if reproductores.contains(listo.entity) {
        commands.entity(listo.entity).insert(AnimacionJugador);
    }
    for entidad in hijos.iter_descendants(listo.entity) {
        if reproductores.contains(entidad) {
            commands.entity(entidad).insert(AnimacionJugador);
        }
    }
}

/// Inserta el grafo y empieza en Idle en cuanto hay jugador y grafo listos.
#[allow(clippy::type_complexity)]
pub(crate) fn configurar_animaciones_modelo(
    mut commands: Commands,
    modelo: Res<RecursosModeloJugador>,
    mut jugadores: Query<
        (
            Entity,
            &mut AnimationPlayer,
            Option<&AnimationGraphHandle>,
            Option<&AnimationTransitions>,
        ),
        With<AnimacionJugador>,
    >,
) {
    let (Some(grafo), Some(nodos)) = (modelo.grafo.as_ref(), modelo.animaciones.as_ref()) else {
        return;
    };
    for (entidad, mut player, grafo_actual, transiciones) in &mut jugadores {
        if grafo_actual.is_some() && transiciones.is_some() {
            continue;
        }
        let mut nuevas = AnimationTransitions::new();
        nuevas
            .play(&mut player, nodos.idle, Duration::ZERO)
            .repeat();
        commands
            .entity(entidad)
            .insert((AnimationGraphHandle(grafo.clone()), nuevas));
        info!("Modelo glTF del jugador listo: Idle/Running_A/Jump_Idle conectadas");
    }
}

/// Idle en suelo quieto, Running_A en suelo moviéndose y Jump_Idle en el aire.
pub(crate) fn animar_jugador_modelo(
    cuerpo: Single<&CuerpoJugador3d>,
    modelo: Res<RecursosModeloJugador>,
    mut jugadores: Query<(&mut AnimationPlayer, &mut AnimationTransitions), With<AnimacionJugador>>,
) {
    let Some(nodos) = modelo.animaciones.as_ref() else {
        return;
    };
    let velocidad_horizontal =
        Vec2::new(cuerpo.cuerpo.velocidad.x, cuerpo.cuerpo.velocidad.z).length_squared();
    let objetivo = if !cuerpo.cuerpo.en_suelo {
        nodos.aire
    } else if velocidad_horizontal > 1.0 {
        nodos.correr
    } else {
        nodos.idle
    };
    for (mut player, mut transiciones) in &mut jugadores {
        if transiciones.get_main_animation() == Some(objetivo) {
            continue;
        }
        transiciones
            .play(&mut player, objetivo, Duration::from_millis(120))
            .repeat();
    }
}

/// La animación se congela con la pausa y en la pantalla de fin.
pub(crate) fn pausar_animaciones_modelo(
    estado: Res<State<EstadoJuego>>,
    pausa: Res<Pausa>,
    mut jugadores: Query<&mut AnimationPlayer, With<AnimacionJugador>>,
) {
    let activo = *estado.get() == EstadoJuego::Plataformas3d && !pausa.activa;
    for mut player in &mut jugadores {
        for (_, animacion) in player.playing_animations_mut() {
            if activo {
                if animacion.is_paused() {
                    animacion.resume();
                }
            } else if !animacion.is_paused() {
                animacion.pause();
            }
        }
    }
}

/// Transform local del modelo dentro del pivote del jugador: pies en el fondo
/// de la caja de colisión y escala para que el personaje mida ~1,45 unidades.
pub(crate) fn transform_modelo_jugador(alto_jugador_logico: f32) -> Transform {
    Transform::from_xyz(0.0, -alto_jugador_logico * ESCALA_3D * 0.5, 0.0)
        .with_scale(Vec3::splat(ESCALA_MODELO_JUGADOR))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn asset_modelo_jugador_es_gltf_valido_y_tiene_animaciones() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let ruta = raiz.join(MODELO_JUGADOR_GLTF);
        let datos = fs::read(&ruta).expect("falta el glTF del jugador");
        assert!(
            datos.len() < 5 * 1024 * 1024,
            "el glTF supera el límite de 5 MiB: {}",
            datos.len()
        );
        assert_eq!(&datos[0..4], b"glTF");
        let version = u32::from_le_bytes(datos[4..8].try_into().unwrap());
        assert_eq!(version, 2);
        let longitud_json = u32::from_le_bytes(datos[12..16].try_into().unwrap()) as usize;
        let tipo_json = u32::from_le_bytes(datos[16..20].try_into().unwrap());
        assert_eq!(tipo_json, 0x4E4F_534A);
        let json = std::str::from_utf8(&datos[20..20 + longitud_json])
            .expect("el chunk JSON del GLB no es UTF-8");
        for nombre in [ANIM_IDLE, ANIM_CORRER, ANIM_AIRE] {
            assert!(
                json.contains(&format!("\"{nombre}\"")),
                "falta la animación {nombre} en el GLB"
            );
        }
        assert!(json.contains("\"animations\""));
        assert!(json.contains("\"knight_texture\""));

        let licencia = fs::read_to_string(raiz.join("modelos").join("LICENCIA.md"))
            .expect("falta la licencia del modelo");
        assert!(licencia.contains("CC0"));
        assert!(licencia.contains("KayKit"));
        let peso_total = datos.len() + licencia.len();
        assert!(
            peso_total < 5 * 1024 * 1024,
            "modelo + licencia superan 5 MiB: {peso_total}"
        );
    }
}
