//! Arena Bevy — Tranche 1 · Base
//!
//! Ventana + loop, entrada de teclado (WASD y flechas) y mando (stick izquierdo + cruceta),
//! y un sprite que se mueve por la pantalla sin salirse de la ventana.
//! Sin enemigos, disparos ni HUD todavía: eso llega en el tranche 2.

use bevy::prelude::*;

const ANCHO_VENTANA: u32 = 1280;
const ALTO_VENTANA: u32 = 720;
const VELOCIDAD: f32 = 320.0; // píxeles por segundo
const TAMANO_SPRITE: f32 = 64.0;
const ZONA_MUERTA_MANDO: f32 = 0.2; // el stick por debajo de esto no mueve
const INTERVALO_FPS: f32 = 1.0; // segundos entre actualizaciones del título

#[derive(Component)]
struct Jugador;

/// Acumulador para calcular los FPS y mostrarlos en el título de la ventana.
#[derive(Resource, Default)]
struct ContadorFps {
    tiempo: f32,
    fotogramas: u32,
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.055, 0.07, 0.12)))
        .init_resource::<ContadorFps>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arena Bevy · Tranche 1".into(),
                resolution: (ANCHO_VENTANA, ALTO_VENTANA).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, iniciar)
        .add_systems(Update, (mover_jugador, limitar_a_ventana, mostrar_fps).chain())
        .run();
}

fn iniciar(mut commands: Commands, activos: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn((
        Jugador,
        Sprite::from_image(activos.load("sprite.png")),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

/// Lee teclado (WASD + flechas) y mando (stick izquierdo + cruceta) y mueve el sprite.
fn mover_jugador(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    mut jugador: Single<&mut Transform, With<Jugador>>,
) {
    let mut direccion = Vec2::ZERO;

    // Teclado: WASD y flechas.
    if teclas.pressed(KeyCode::KeyA) || teclas.pressed(KeyCode::ArrowLeft) {
        direccion.x -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyD) || teclas.pressed(KeyCode::ArrowRight) {
        direccion.x += 1.0;
    }
    if teclas.pressed(KeyCode::KeyW) || teclas.pressed(KeyCode::ArrowUp) {
        direccion.y += 1.0;
    }
    if teclas.pressed(KeyCode::KeyS) || teclas.pressed(KeyCode::ArrowDown) {
        direccion.y -= 1.0;
    }

    // Mando: stick izquierdo con zona muerta + cruceta (si hay alguno conectado).
    for mando in &mandos {
        let stick = mando.left_stick();
        if stick.length() > ZONA_MUERTA_MANDO {
            direccion += stick;
        }
        direccion += mando.dpad();
    }

    // Normalizar para que moverse en diagonal no sea más rápido.
    if let Some(dir) = direccion.try_normalize() {
        jugador.translation += (dir * VELOCIDAD * tiempo.delta_secs()).extend(0.0);
    }
}

/// Mantiene el sprite dentro de la ventana usando su borde (no su centro).
fn limitar_a_ventana(
    ventana: Single<&Window>,
    mut jugador: Single<&mut Transform, With<Jugador>>,
) {
    let mitad = TAMANO_SPRITE * 0.5;
    let max_x = (ventana.width() * 0.5 - mitad).max(0.0);
    let max_y = (ventana.height() * 0.5 - mitad).max(0.0);
    jugador.translation.x = jugador.translation.x.clamp(-max_x, max_x);
    jugador.translation.y = jugador.translation.y.clamp(-max_y, max_y);
}

/// Pinta los FPS en el título de la ventana y los registra en consola una vez por segundo.
fn mostrar_fps(
    tiempo: Res<Time>,
    mut contador: ResMut<ContadorFps>,
    mut ventana: Single<&mut Window>,
) {
    contador.tiempo += tiempo.delta_secs();
    contador.fotogramas += 1;
    if contador.tiempo >= INTERVALO_FPS {
        let fps = contador.fotogramas as f32 / contador.tiempo;
        ventana.title = format!("Arena Bevy · Tranche 1 · {fps:.0} FPS");
        info!("FPS: {fps:.1}");
        contador.tiempo = 0.0;
        contador.fotogramas = 0;
    }
}
