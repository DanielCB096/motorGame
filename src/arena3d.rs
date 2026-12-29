//! Arena 3D jugable: escenario, cámara, movimiento, combate y oleadas.

use std::collections::HashSet;

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::arena2d::{distancia_segmento_a_punto, posicion_en_perimetro};
use crate::audio::{RecursosAudio, VOLUMEN_DISPARO, VOLUMEN_IMPACTO};
use crate::comun::{
    Aparicion, Azar, CadenciaDisparo, Camara3dJuego, DISTANCIA_APARICION_MINIMA, Enemigo,
    EstadoJuego, Jugador, MITAD_ALTO_ARENA, MITAD_ANCHO_ARENA, Oleada, Particula, Pausa, Proyectil,
    Puntaje, Puntero, SaludJugador, ZONA_MUERTA_MANDO,
};
use crate::config::ConfigJuego;
use crate::record::Record;

pub(crate) const ESCALA_3D: f32 = 1.0 / 30.0;
pub(crate) const MITAD_ANCHO_3D: f32 = MITAD_ANCHO_ARENA * ESCALA_3D;
pub(crate) const MITAD_ALTO_3D: f32 = MITAD_ALTO_ARENA * ESCALA_3D;
pub(crate) const ALTURA_NAVE_3D: f32 = 0.35;
pub(crate) const ALTURA_ENEMIGO_3D: f32 = 0.42;
pub(crate) const ALTURA_PROYECTIL_3D: f32 = 0.62;
pub(crate) const ALTURA_PARTICULA_3D: f32 = 0.5;
pub(crate) const CAMARA_3D_POSICION: Vec3 = Vec3::new(0.0, 30.0, 28.0);
pub(crate) const CAMARA_3D_OBJETIVO: Vec3 = Vec3::new(0.0, 0.0, -0.4);
#[derive(Component)]
pub(crate) struct EntidadEscena3d;
#[derive(Component)]
pub(crate) struct Nave3D;
#[derive(Resource)]
pub(crate) struct RecursosArena3d {
    pub(crate) cubo: Handle<Mesh>,
    pub(crate) esfera_proyectil: Handle<Mesh>,
    pub(crate) esfera_particula: Handle<Mesh>,
    pub(crate) material_enemigo: Handle<StandardMaterial>,
    pub(crate) material_proyectil: Handle<StandardMaterial>,
    pub(crate) material_particula: Handle<StandardMaterial>,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn iniciar_arena_3d(
    mut commands: Commands,
    config: Res<ConfigJuego>,
    antiguas: Query<Entity, With<EntidadEscena3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiales: ResMut<Assets<StandardMaterial>>,
    mut salud: ResMut<SaludJugador>,
    mut puntaje: ResMut<Puntaje>,
    mut oleada: ResMut<Oleada>,
    mut aparicion: ResMut<Aparicion>,
    mut cadencia: ResMut<CadenciaDisparo>,
    mut pausa: ResMut<Pausa>,
    mut record: ResMut<Record>,
    mut azar: ResMut<Azar>,
) {
    // Reintentar desde Derrota3d vuelve a entrar en Escena3d: se limpia la
    // arena anterior y se reinician los mismos recursos que usa la partida 2D.
    for entidad in &antiguas {
        commands.entity(entidad).despawn();
    }
    *salud = SaludJugador::nueva(config.datos.jugador.vida);
    *puntaje = Puntaje::default();
    *oleada = Oleada::nueva(&config.datos, &mut azar);
    *aparicion = Aparicion::nueva(&config.datos.enemigos);
    *cadencia = CadenciaDisparo::nueva(config.datos.jugador.intervalo_disparo);
    pausa.activa = false;
    record.nuevo_en_partida = false;

    let cubo = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let esfera_proyectil = meshes.add(Sphere::new(0.17));
    let esfera_particula = meshes.add(Sphere::new(0.085));
    let oro = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.68, 0.22),
        metallic: 0.35,
        perceptual_roughness: 0.32,
        ..default()
    });
    let oro_oscuro = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.42, 0.12),
        metallic: 0.3,
        perceptual_roughness: 0.42,
        ..default()
    });
    let cabina = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.74, 0.95),
        metallic: 0.45,
        perceptual_roughness: 0.12,
        ..default()
    });
    let motor = materiales.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.38, 0.12),
        ..default()
    });
    let suelo = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.055, 0.085, 0.15),
        metallic: 0.15,
        perceptual_roughness: 0.78,
        ..default()
    });
    let baliza = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.5, 0.72),
        metallic: 0.25,
        perceptual_roughness: 0.35,
        ..default()
    });
    let material_enemigo = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.22, 0.18),
        metallic: 0.2,
        perceptual_roughness: 0.4,
        ..default()
    });
    let material_proyectil = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.92, 1.0),
        unlit: true,
        ..default()
    });
    let material_particula = materiales.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.55, 0.18),
        unlit: true,
        ..default()
    });
    commands.insert_resource(RecursosArena3d {
        cubo: cubo.clone(),
        esfera_proyectil: esfera_proyectil.clone(),
        esfera_particula: esfera_particula.clone(),
        material_enemigo,
        material_proyectil,
        material_particula,
    });

    // Modelo de la nave: un padre Nave3D con piezas (primitivas) hijas.
    commands
        .spawn((
            EntidadEscena3d,
            Nave3D,
            Jugador {
                radio: config.datos.jugador.radio * ESCALA_3D,
                enfriamiento_golpe: 0.0,
            },
            Transform::from_xyz(0.0, ALTURA_NAVE_3D, 0.0),
            Visibility::default(),
        ))
        .with_children(|nave| {
            nave.spawn((
                Mesh3d(cubo.clone()),
                MeshMaterial3d(oro.clone()),
                Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::new(1.0, 0.35, 2.0)),
            ));
            nave.spawn((
                Mesh3d(cubo.clone()),
                MeshMaterial3d(oro.clone()),
                Transform::from_xyz(0.0, 0.35, -1.15).with_scale(Vec3::new(0.55, 0.25, 0.55)),
            ));
            for lado in [-1.0_f32, 1.0] {
                nave.spawn((
                    Mesh3d(cubo.clone()),
                    MeshMaterial3d(oro_oscuro.clone()),
                    Transform::from_xyz(lado * 0.88, 0.24, 0.25)
                        .with_scale(Vec3::new(1.0, 0.14, 0.85)),
                ));
                nave.spawn((
                    Mesh3d(cubo.clone()),
                    MeshMaterial3d(motor.clone()),
                    Transform::from_xyz(lado * 0.35, 0.31, 1.05)
                        .with_scale(Vec3::new(0.22, 0.2, 0.25)),
                ));
            }
            nave.spawn((
                Mesh3d(cubo.clone()),
                MeshMaterial3d(cabina.clone()),
                Transform::from_xyz(0.0, 0.56, -0.3).with_scale(Vec3::new(0.5, 0.25, 0.75)),
            ));
        });

    // Suelo con margen, borde visible de la arena y cuatro balizas en las esquinas.
    commands.spawn((
        EntidadEscena3d,
        Mesh3d(cubo.clone()),
        MeshMaterial3d(suelo),
        Transform::from_xyz(0.0, -0.15, 0.0).with_scale(Vec3::new(
            MITAD_ANCHO_3D * 2.0 + 4.0,
            0.3,
            MITAD_ALTO_3D * 2.0 + 4.0,
        )),
    ));
    for (x, z, escala) in [
        (
            0.0,
            MITAD_ALTO_3D,
            Vec3::new(MITAD_ANCHO_3D * 2.0, 0.06, 0.14),
        ),
        (
            0.0,
            -MITAD_ALTO_3D,
            Vec3::new(MITAD_ANCHO_3D * 2.0, 0.06, 0.14),
        ),
        (
            MITAD_ANCHO_3D,
            0.0,
            Vec3::new(0.14, 0.06, MITAD_ALTO_3D * 2.0),
        ),
        (
            -MITAD_ANCHO_3D,
            0.0,
            Vec3::new(0.14, 0.06, MITAD_ALTO_3D * 2.0),
        ),
    ] {
        commands.spawn((
            EntidadEscena3d,
            Mesh3d(cubo.clone()),
            MeshMaterial3d(baliza.clone()),
            Transform::from_xyz(x, 0.06, z).with_scale(escala),
        ));
    }
    for (x, z) in [
        (-(MITAD_ANCHO_3D + 0.6), -(MITAD_ALTO_3D + 0.6)),
        (-(MITAD_ANCHO_3D + 0.6), MITAD_ALTO_3D + 0.6),
        (MITAD_ANCHO_3D + 0.6, -(MITAD_ALTO_3D + 0.6)),
        (MITAD_ANCHO_3D + 0.6, MITAD_ALTO_3D + 0.6),
    ] {
        commands.spawn((
            EntidadEscena3d,
            Mesh3d(cubo.clone()),
            MeshMaterial3d(baliza.clone()),
            Transform::from_xyz(x, 0.9, z).with_scale(Vec3::new(0.34, 1.8, 0.34)),
        ));
    }
    commands.spawn((
        EntidadEscena3d,
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(6.0, 18.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        EntidadEscena3d,
        PointLight {
            color: Color::srgb(0.35, 0.72, 1.0),
            intensity: 1_800_000.0,
            range: 40.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-8.0, 7.0, -8.0),
    ));
    info!(
        "Arena 3D iniciada: oleada {} con {} enemigos",
        oleada.numero, oleada.total
    );
}
pub(crate) fn rotacion_hacia_3d(direccion: Vec3) -> Quat {
    if let Some(dir) = direccion.try_normalize() {
        // El morro de la nave apunta a -Z; se gira sobre Y para mirar a `dir`.
        Quat::from_rotation_y((-dir.x).atan2(-dir.z))
    } else {
        Quat::IDENTITY
    }
}
/// Pasa un punto del plano de la arena 2D (píxeles) al plano XZ de la arena 3D.
pub(crate) fn posicion_3d_desde_2d(punto: Vec2) -> Vec3 {
    Vec3::new(punto.x * ESCALA_3D, ALTURA_ENEMIGO_3D, -punto.y * ESCALA_3D)
}
pub(crate) fn mover_nave_3d(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    config: Res<ConfigJuego>,
    mut nave: Single<(&mut Transform, &mut Jugador), With<Nave3D>>,
) {
    let dt = tiempo.delta_secs();
    nave.1.enfriamiento_golpe = (nave.1.enfriamiento_golpe - dt).max(0.0);

    let mut direccion = Vec3::ZERO;
    if teclas.pressed(KeyCode::KeyW) || teclas.pressed(KeyCode::ArrowUp) {
        direccion.z -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyS) || teclas.pressed(KeyCode::ArrowDown) {
        direccion.z += 1.0;
    }
    if teclas.pressed(KeyCode::KeyA) || teclas.pressed(KeyCode::ArrowLeft) {
        direccion.x -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyD) || teclas.pressed(KeyCode::ArrowRight) {
        direccion.x += 1.0;
    }
    for mando in &mandos {
        let stick = mando.left_stick();
        if stick.length() > ZONA_MUERTA_MANDO {
            direccion.x += stick.x;
            direccion.z -= stick.y;
        }
        let dpad = mando.dpad();
        direccion.x += dpad.x;
        direccion.z -= dpad.y;
    }

    if let Some(dir) = direccion.try_normalize() {
        let desplazamiento = dir * config.datos.jugador.velocidad * ESCALA_3D * dt;
        nave.0.translation += desplazamiento;
        nave.0.rotation = rotacion_hacia_3d(dir);
    }
    let max_x = MITAD_ANCHO_3D - nave.1.radio;
    let max_z = MITAD_ALTO_3D - nave.1.radio;
    nave.0.translation.x = nave.0.translation.x.clamp(-max_x, max_x);
    nave.0.translation.z = nave.0.translation.z.clamp(-max_z, max_z);
    nave.0.translation.y = ALTURA_NAVE_3D;
}
/// Disparo 3D: ratón o stick derecho apuntan con un rayo al plano de juego;
/// Espacio, Sur o RT usan apuntado asistido al enemigo más cercano.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn apuntar_y_disparar_3d(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    mut eventos_cursor: MessageReader<CursorMoved>,
    mut puntero: ResMut<Puntero>,
    mandos: Query<&Gamepad>,
    ventana: Single<&Window>,
    camara: Single<(&Camera, &GlobalTransform), With<Camara3dJuego>>,
    mut jugador: Single<(&mut Transform, &Jugador), With<Nave3D>>,
    enemigos: Query<&Transform, (With<Enemigo>, With<EntidadEscena3d>, Without<Nave3D>)>,
    mut cadencia: ResMut<CadenciaDisparo>,
    mut commands: Commands,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    arena: Res<RecursosArena3d>,
) {
    for evento in eventos_cursor.read() {
        puntero.ultima_posicion = Some(evento.position);
    }

    let posicion = Vec2::new(jugador.0.translation.x, jugador.0.translation.z);

    // El cursor se proyecta sobre el plano horizontal de la nave.
    let dir_cursor = ventana
        .cursor_position()
        .or(puntero.ultima_posicion)
        .and_then(|cursor| {
            let rayo = camara.0.viewport_to_world(camara.1, cursor).ok()?;
            let distancia = rayo.intersect_plane(
                Vec3::new(0.0, ALTURA_NAVE_3D, 0.0),
                InfinitePlane3d::new(Vec3::Y),
            )?;
            let punto = rayo.get_point(distancia);
            (Vec2::new(punto.x, punto.z) - posicion).try_normalize()
        });

    let dir_auto = enemigos
        .iter()
        .map(|tf| Vec2::new(tf.translation.x, tf.translation.z) - posicion)
        .filter(|delta| delta.length_squared() > 0.0)
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .and_then(|delta| delta.try_normalize());

    let pide_auto = teclas.pressed(KeyCode::Space);
    let mut dir_stick = None;
    let mut boton_sur = false;
    let mut gatillo_derecho = false;
    for mando in &mandos {
        let stick = mando.right_stick();
        if stick.length() > ZONA_MUERTA_MANDO {
            // El stick apunta hacia arriba (eje Y positivo); en la arena 3D
            // "arriba" en pantalla es -Z.
            dir_stick = Vec2::new(stick.x, -stick.y).try_normalize();
        }
        boton_sur |= mando.pressed(GamepadButton::South);
        gatillo_derecho |= mando.get(GamepadButton::RightTrigger2).unwrap_or(0.0) > 0.5;
    }

    let autoapuntar = (pide_auto || boton_sur || gatillo_derecho) && dir_auto.is_some();
    let disparando = autoapuntar || dir_stick.is_some() || raton.pressed(MouseButton::Left);

    if let Some(dir) = dir_auto
        .filter(|_| autoapuntar)
        .or(dir_stick)
        .or(dir_cursor)
    {
        jugador.0.rotation = rotacion_hacia_3d(Vec3::new(dir.x, 0.0, dir.y));
    }

    if !disparando {
        cadencia.0.reset();
        return;
    }

    cadencia.0.tick(tiempo.delta());
    if !cadencia.0.just_finished() {
        return;
    }

    let direccion = if autoapuntar {
        dir_auto
    } else if let Some(dir) = dir_stick {
        Some(dir)
    } else {
        dir_cursor
    };
    let Some(direccion) = direccion else {
        return;
    };

    let boca = config.datos.jugador.distancia_boca * ESCALA_3D;
    let origen = Vec3::new(
        jugador.0.translation.x + direccion.x * boca,
        ALTURA_PROYECTIL_3D,
        jugador.0.translation.z + direccion.y * boca,
    );
    commands.spawn((
        EntidadEscena3d,
        Proyectil {
            velocidad: direccion * config.datos.jugador.velocidad_proyectil * ESCALA_3D,
            radio: config.datos.proyectil.radio * ESCALA_3D,
        },
        Mesh3d(arena.esfera_proyectil.clone()),
        MeshMaterial3d(arena.material_proyectil.clone()),
        Transform::from_translation(origen),
    ));
    commands.spawn((
        AudioPlayer::new(audio.disparo.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_DISPARO)),
    ));
}
pub(crate) fn mover_proyectiles_3d(
    mut commands: Commands,
    tiempo: Res<Time>,
    mut proyectiles: Query<(Entity, &Proyectil, &mut Transform), With<EntidadEscena3d>>,
) {
    let dt = tiempo.delta_secs();
    for (entidad, proyectil, mut tf) in &mut proyectiles {
        tf.translation.x += proyectil.velocidad.x * dt;
        tf.translation.z += proyectil.velocidad.y * dt;
        if tf.translation.x.abs() > MITAD_ANCHO_3D + 1.0
            || tf.translation.z.abs() > MITAD_ALTO_3D + 1.0
        {
            commands.entity(entidad).despawn();
        }
    }
}
#[allow(clippy::type_complexity)]
pub(crate) fn mover_enemigos_3d(
    tiempo: Res<Time>,
    jugador: Single<&Transform, (With<Nave3D>, Without<Enemigo>)>,
    mut enemigos: Query<(&mut Transform, &Enemigo), (With<EntidadEscena3d>, Without<Nave3D>)>,
) {
    let dt = tiempo.delta_secs();
    let jugador_pos = Vec2::new(jugador.translation.x, jugador.translation.z);
    for (mut tf, enemigo) in &mut enemigos {
        let pos = Vec2::new(tf.translation.x, tf.translation.z);
        let Some(dir) = (jugador_pos - pos).try_normalize() else {
            continue;
        };
        tf.translation.x += dir.x * enemigo.velocidad * dt;
        tf.translation.z += dir.y * enemigo.velocidad * dt;
    }
}
pub(crate) fn crear_particulas_3d(
    commands: &mut Commands,
    azar: &mut Azar,
    posicion: Vec3,
    cantidad: u32,
    duracion: f32,
    arena: &RecursosArena3d,
) {
    for i in 0..cantidad {
        let angulo =
            (i as f32 / cantidad.max(1) as f32) * std::f32::consts::TAU + azar.rango(-0.35, 0.35);
        let velocidad = azar.rango(70.0, 210.0) * ESCALA_3D;
        commands.spawn((
            EntidadEscena3d,
            Particula {
                velocidad: Vec2::from_angle(angulo) * velocidad,
                vida: duracion,
                duracion,
            },
            Mesh3d(arena.esfera_particula.clone()),
            MeshMaterial3d(arena.material_particula.clone()),
            Transform::from_translation(Vec3::new(posicion.x, ALTURA_PARTICULA_3D, posicion.z)),
        ));
    }
}
pub(crate) fn animar_particulas_3d(
    tiempo: Res<Time>,
    mut commands: Commands,
    mut particulas: Query<(Entity, &mut Particula, &mut Transform), With<EntidadEscena3d>>,
) {
    let dt = tiempo.delta_secs();
    for (entidad, mut particula, mut tf) in &mut particulas {
        particula.vida -= dt;
        if particula.vida <= 0.0 {
            commands.entity(entidad).despawn();
            continue;
        }
        particula.velocidad *= (1.0 - 2.2 * dt).max(0.0);
        tf.translation.x += particula.velocidad.x * dt;
        tf.translation.z += particula.velocidad.y * dt;
        let proporcion = (particula.vida / particula.duracion).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(0.55 + 0.65 * proporcion);
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn gestionar_oleadas_3d(
    mut commands: Commands,
    tiempo: Res<Time>,
    mut oleada: ResMut<Oleada>,
    mut aparicion: ResMut<Aparicion>,
    mut puntaje: ResMut<Puntaje>,
    mut azar: ResMut<Azar>,
    mut record: ResMut<Record>,
    config: Res<ConfigJuego>,
    arena: Res<RecursosArena3d>,
    jugador: Single<&Transform, With<Nave3D>>,
) {
    if oleada.por_generar == 0 && oleada.vivos == 0 {
        let bonus = u64::from(oleada.numero) * config.datos.enemigos.bonus_por_oleada;
        puntaje.0 += bonus;
        record.anotar(puntaje.0);
        info!(
            "Oleada {} superada: +{} puntos (total {})",
            oleada.numero, bonus, puntaje.0
        );
        oleada.numero = oleada.numero.saturating_add(1);
        oleada.total = config.datos.total_enemigos_oleada(oleada.numero);
        oleada.por_generar = oleada.total;
        oleada.inicio_perimetro = azar.flotante();
        aparicion.pausa.reset();
        aparicion.cadencia.reset();
        info!("Oleada {}: {} enemigos", oleada.numero, oleada.total);
        return;
    }

    aparicion.pausa.tick(tiempo.delta());
    if !aparicion.pausa.is_finished() {
        return;
    }
    aparicion.cadencia.tick(tiempo.delta());
    if !aparicion.cadencia.just_finished() {
        return;
    }
    if oleada.por_generar == 0 || oleada.vivos >= config.datos.enemigos.max_activos {
        return;
    }

    let indice = oleada.total.saturating_sub(oleada.por_generar);
    let base = oleada.inicio_perimetro + (indice as f32 + 0.5) / oleada.total.max(1) as f32;
    let jitter = azar.rango(-0.3, 0.3) / oleada.total.max(1) as f32;
    let mut avance = base + jitter;
    let jugador_pos = Vec2::new(jugador.translation.x, jugador.translation.z);
    let mut posicion = posicion_3d_desde_2d(posicion_en_perimetro(avance));
    for _ in 0..6 {
        if Vec2::new(posicion.x, posicion.z).distance(jugador_pos)
            >= DISTANCIA_APARICION_MINIMA * ESCALA_3D
        {
            break;
        }
        avance += 0.23;
        posicion = posicion_3d_desde_2d(posicion_en_perimetro(avance));
    }

    commands.spawn((
        EntidadEscena3d,
        Enemigo {
            velocidad: config.datos.velocidad_enemigo(oleada.numero, &mut azar) * ESCALA_3D,
            radio: config.datos.enemigos.radio * ESCALA_3D,
            dano: config.datos.enemigos.dano,
        },
        Mesh3d(arena.cubo.clone()),
        MeshMaterial3d(arena.material_enemigo.clone()),
        Transform::from_translation(posicion)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
            .with_scale(Vec3::new(0.66, 0.30, 0.66)),
    ));

    oleada.por_generar -= 1;
    oleada.vivos += 1;
    oleada.pico_vivos = oleada.pico_vivos.max(oleada.vivos);

    if oleada.vivos >= 100 && !oleada.hito_cien_anunciado {
        oleada.hito_cien_anunciado = true;
        info!(
            "HITO: {} enemigos activos simultaneos en la oleada {}",
            oleada.vivos, oleada.numero
        );
    }
    if oleada.por_generar == 0 {
        info!(
            "Oleada {} desplegada: {} enemigos en pantalla (activos: {})",
            oleada.numero, oleada.total, oleada.vivos
        );
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn colisiones_proyectil_enemigo_3d(
    mut commands: Commands,
    tiempo: Res<Time>,
    proyectiles: Query<(Entity, &Proyectil, &Transform), With<EntidadEscena3d>>,
    enemigos: Query<(Entity, &Enemigo, &Transform), With<EntidadEscena3d>>,
    mut oleada: ResMut<Oleada>,
    mut puntaje: ResMut<Puntaje>,
    mut record: ResMut<Record>,
    mut azar: ResMut<Azar>,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    arena: Res<RecursosArena3d>,
) {
    let dt = tiempo.delta_secs();
    let mut impactados = HashSet::new();
    let mut posiciones_bajas = Vec::new();

    for (entidad_proyectil, proyectil, tf) in &proyectiles {
        let actual = Vec2::new(tf.translation.x, tf.translation.z);
        let anterior = actual - proyectil.velocidad * dt;
        for (entidad_enemigo, enemigo, tf_enemigo) in &enemigos {
            if impactados.contains(&entidad_enemigo) {
                continue;
            }
            let centro = Vec2::new(tf_enemigo.translation.x, tf_enemigo.translation.z);
            if distancia_segmento_a_punto(anterior, actual, centro)
                <= proyectil.radio + enemigo.radio
            {
                impactados.insert(entidad_enemigo);
                posiciones_bajas.push(tf_enemigo.translation);
                commands.entity(entidad_enemigo).despawn();
                commands.entity(entidad_proyectil).despawn();
                break;
            }
        }
    }

    if !impactados.is_empty() {
        let bajas = impactados.len() as u32;
        oleada.vivos = oleada.vivos.saturating_sub(bajas);
        puntaje.0 += u64::from(bajas) * config.datos.enemigos.puntos_por_baja;
        record.anotar(puntaje.0);
        for posicion in posiciones_bajas {
            crear_particulas_3d(
                &mut commands,
                &mut azar,
                posicion,
                config.datos.enemigos.particulas_por_baja,
                config.datos.enemigos.duracion_particula,
                &arena,
            );
        }
        commands.spawn((
            AudioPlayer::new(audio.impacto.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_IMPACTO)),
        ));
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn colisiones_enemigo_jugador_3d(
    mut commands: Commands,
    mut salud: ResMut<SaludJugador>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    record: Res<Record>,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    mut jugador: Single<(&Transform, &mut Jugador), With<Nave3D>>,
    enemigos: Query<(&Transform, &Enemigo), (With<EntidadEscena3d>, Without<Jugador>)>,
) {
    let pos_jugador = Vec2::new(jugador.0.translation.x, jugador.0.translation.z);
    let radio_jugador = jugador.1.radio;
    let mut golpe = None;

    for (tf_enemigo, enemigo) in &enemigos {
        let distancia = pos_jugador.distance(Vec2::new(
            tf_enemigo.translation.x,
            tf_enemigo.translation.z,
        ));
        if distancia <= radio_jugador + enemigo.radio {
            golpe = Some(enemigo.dano);
            break;
        }
    }

    let Some(dano) = golpe else {
        return;
    };
    if jugador.1.enfriamiento_golpe > 0.0 {
        return;
    }

    jugador.1.enfriamiento_golpe = config.datos.jugador.enfriamiento_golpe;
    salud.actual = (salud.actual - dano).max(0);
    info!("Impacto 3D: vida {}/{}", salud.actual, salud.maxima);
    commands.spawn((
        AudioPlayer::new(audio.impacto.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(VOLUMEN_IMPACTO))
            .with_speed(0.65),
    ));
    if salud.actual == 0 {
        siguiente.set(EstadoJuego::Derrota3d);
        info!(
            "Derrota 3D: oleada {}, puntaje {}, record {}",
            oleada.numero, puntaje.0, record.maximo
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::comun::{ALTO_ARENA, ANCHO_ARENA};

    #[test]
    fn rotacion_nave_3d_apunta_en_la_direccion_de_movimiento() {
        for direccion in [
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.6, 0.0, -0.8).normalize(),
        ] {
            let giro = rotacion_hacia_3d(direccion);
            let morro = giro * Vec3::NEG_Z;
            assert!(
                (morro - direccion).length() < 1e-4,
                "{direccion:?} -> {morro:?}"
            );
        }
    }

    #[test]
    fn arena_3d_conserva_la_escala_y_los_limites_de_la_arena_2d() {
        assert!((MITAD_ANCHO_3D * 2.0 - ANCHO_ARENA * ESCALA_3D).abs() < 0.001);
        assert!((MITAD_ALTO_3D * 2.0 - ALTO_ARENA * ESCALA_3D).abs() < 0.001);
        let centro = posicion_3d_desde_2d(Vec2::ZERO);
        assert_eq!(centro.x, 0.0);
        assert_eq!(centro.z, 0.0);
        assert_eq!(centro.y, ALTURA_ENEMIGO_3D);
        // El eje Y de la arena 2D (arriba) se convierte en -Z (lejos de la cámara).
        assert_eq!(
            posicion_3d_desde_2d(Vec2::new(30.0, 60.0)).z,
            -60.0 * ESCALA_3D
        );
        for i in 0..100 {
            let p = posicion_3d_desde_2d(posicion_en_perimetro(i as f32 / 100.0));
            assert!(p.x.abs() <= MITAD_ANCHO_3D + 0.001, "{p:?}");
            assert!(p.z.abs() <= MITAD_ALTO_3D + 0.001, "{p:?}");
        }
    }
}
