//! Arena 2D: jugador, enemigos, proyectiles, oleadas, colisiones y partículas.

use std::collections::HashSet;

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::audio::{RecursosAudio, VOLUMEN_DISPARO, VOLUMEN_IMPACTO};
use crate::comun::{
    ALTO_ARENA, ANCHO_ARENA, Aparicion, Azar, CadenciaDisparo, Camara2dJuego,
    DISTANCIA_APARICION_MINIMA, Enemigo, EstadoJuego, Jugador, MARGEN_PERIMETRO, MITAD_ALTO_ARENA,
    MITAD_ANCHO_ARENA, Oleada, Particula, Pausa, Proyectil, Puntaje, Puntero, SaludJugador,
    ZONA_MUERTA_MANDO,
};
use crate::config::ConfigJuego;
use crate::record::Record;

#[derive(Component)]
pub(crate) struct EntidadJuego;
#[derive(Resource)]
pub(crate) struct SpritesJuego {
    pub(crate) jugador: Handle<Image>,
    pub(crate) enemigo: Handle<Image>,
    pub(crate) proyectil: Handle<Image>,
    pub(crate) particula: Handle<Image>,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn iniciar_partida(
    mut commands: Commands,
    config: Res<ConfigJuego>,
    sprites: Res<SpritesJuego>,
    antiguas: Query<Entity, With<EntidadJuego>>,
    mut salud: ResMut<SaludJugador>,
    mut puntaje: ResMut<Puntaje>,
    mut oleada: ResMut<Oleada>,
    mut aparicion: ResMut<Aparicion>,
    mut cadencia: ResMut<CadenciaDisparo>,
    mut pausa: ResMut<Pausa>,
    mut record: ResMut<Record>,
    mut azar: ResMut<Azar>,
) {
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

    commands.spawn((
        EntidadJuego,
        Jugador {
            radio: config.datos.jugador.radio,
            enfriamiento_golpe: 0.0,
        },
        Sprite::from_image(sprites.jugador.clone()),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
    info!(
        "Partida iniciada: oleada {} con {} enemigos",
        oleada.numero, oleada.total
    );
}
pub(crate) fn mover_jugador(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    config: Res<ConfigJuego>,
    mut jugador: Single<(&mut Transform, &mut Jugador, &mut Sprite)>,
) {
    let dt = tiempo.delta_secs();
    jugador.1.enfriamiento_golpe = (jugador.1.enfriamiento_golpe - dt).max(0.0);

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
        jugador.0.translation += (dir * config.datos.jugador.velocidad * dt).extend(0.0);
    }

    // Límites de la arena: el centro del jugador nunca sale del área jugable.
    let max_x = MITAD_ANCHO_ARENA - jugador.1.radio;
    let max_y = MITAD_ALTO_ARENA - jugador.1.radio;
    jugador.0.translation.x = jugador.0.translation.x.clamp(-max_x, max_x);
    jugador.0.translation.y = jugador.0.translation.y.clamp(-max_y, max_y);

    // Parpadeo mientras dura la invulnerabilidad tras un golpe.
    let alfa = if jugador.1.enfriamiento_golpe > 0.0
        && (jugador.1.enfriamiento_golpe * 18.0) as i32 % 2 == 0
    {
        0.45
    } else {
        1.0
    };
    jugador.2.color = Color::srgba(1.0, 1.0, 1.0, alfa);
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn apuntar_y_disparar(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    mut eventos_cursor: MessageReader<CursorMoved>,
    mut puntero: ResMut<Puntero>,
    mandos: Query<&Gamepad>,
    ventana: Single<&Window>,
    // Desde el tranche 5 hay dos cámaras (2D y 3D). Sin este filtro, `Single`
    // deja de ser único y Bevy omite el sistema de disparo 2D.
    camara: Single<(&Camera, &GlobalTransform), With<Camara2dJuego>>,
    mut jugador: Single<(&mut Transform, &mut Sprite), (With<Jugador>, Without<Enemigo>)>,
    enemigos: Query<&Transform, (With<Enemigo>, Without<Jugador>)>,
    mut cadencia: ResMut<CadenciaDisparo>,
    mut commands: Commands,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    sprites: Res<SpritesJuego>,
) {
    for evento in eventos_cursor.read() {
        puntero.ultima_posicion = Some(evento.position);
    }

    let posicion = jugador.0.translation.truncate();

    // Dirección hacia el cursor (sirve para apuntar aunque no se esté disparando).
    let dir_cursor = ventana
        .cursor_position()
        .or(puntero.ultima_posicion)
        .and_then(|cursor| camara.0.viewport_to_world_2d(camara.1, cursor).ok())
        .map(|mundo| mundo - posicion)
        .and_then(|delta| delta.try_normalize());

    // Objetivo más cercano para el disparo asistido (Espacio / mando).
    let dir_auto = enemigos
        .iter()
        .map(|tf| tf.translation.truncate() - posicion)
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
            dir_stick = stick.try_normalize();
        }
        boton_sur |= mando.pressed(GamepadButton::South);
        gatillo_derecho |= mando.get(GamepadButton::RightTrigger2).unwrap_or(0.0) > 0.5;
    }

    let autoapuntar = (pide_auto || boton_sur || gatillo_derecho) && dir_auto.is_some();
    let disparando = autoapuntar || dir_stick.is_some() || raton.pressed(MouseButton::Left);

    // El sprite original apunta hacia arriba (+Y); se gira hacia la dirección de tiro.
    if let Some(dir) = dir_auto
        .filter(|_| autoapuntar)
        .or(dir_stick)
        .or(dir_cursor)
    {
        jugador.0.rotation = Quat::from_rotation_z(-dir.x.atan2(dir.y));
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

    commands.spawn((
        EntidadJuego,
        Proyectil {
            velocidad: direccion * config.datos.jugador.velocidad_proyectil,
            radio: config.datos.proyectil.radio,
        },
        Sprite::from_image(sprites.proyectil.clone()),
        Transform {
            translation: (posicion + direccion * config.datos.jugador.distancia_boca).extend(3.0),
            rotation: Quat::from_rotation_z(-direccion.x.atan2(direccion.y)),
            ..default()
        },
    ));
    commands.spawn((
        AudioPlayer::new(audio.disparo.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_DISPARO)),
    ));
}
pub(crate) fn mover_proyectiles(
    mut commands: Commands,
    tiempo: Res<Time>,
    mut proyectiles: Query<(Entity, &Proyectil, &mut Transform)>,
) {
    let dt = tiempo.delta_secs();
    for (entidad, proyectil, mut tf) in &mut proyectiles {
        tf.translation += (proyectil.velocidad * dt).extend(0.0);
        let pos = tf.translation.truncate();
        if pos.x.abs() > MITAD_ANCHO_ARENA + 24.0 || pos.y.abs() > MITAD_ALTO_ARENA + 24.0 {
            commands.entity(entidad).despawn();
        }
    }
}
/// Punto sobre el perímetro interior de la arena. `progreso` da la vuelta completa con 1.0.
pub(crate) fn posicion_en_perimetro(progreso: f32) -> Vec2 {
    let ancho = ANCHO_ARENA - 2.0 * MARGEN_PERIMETRO;
    let alto = ALTO_ARENA - 2.0 * MARGEN_PERIMETRO;
    let x0 = -ancho * 0.5;
    let y0 = alto * 0.5;
    let s = progreso.rem_euclid(1.0) * (2.0 * (ancho + alto));

    if s < ancho {
        Vec2::new(x0 + s, y0)
    } else if s < ancho + alto {
        Vec2::new(x0 + ancho, y0 - (s - ancho))
    } else if s < 2.0 * ancho + alto {
        Vec2::new(x0 + ancho - (s - ancho - alto), y0 - alto)
    } else {
        Vec2::new(x0, y0 - alto + (s - 2.0 * ancho - alto))
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn gestionar_oleadas(
    mut commands: Commands,
    tiempo: Res<Time>,
    mut oleada: ResMut<Oleada>,
    mut aparicion: ResMut<Aparicion>,
    mut puntaje: ResMut<Puntaje>,
    mut azar: ResMut<Azar>,
    mut record: ResMut<Record>,
    config: Res<ConfigJuego>,
    sprites: Res<SpritesJuego>,
    jugador: Single<&Transform, With<Jugador>>,
) {
    // Si ya no queda nada por aparecer ni enemigos vivos, la oleada está limpia.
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

    // Reparto uniforme por el perímetro con un pequeño jitter para que no se solapen.
    let indice = oleada.total.saturating_sub(oleada.por_generar);
    let base = oleada.inicio_perimetro + (indice as f32 + 0.5) / oleada.total.max(1) as f32;
    let jitter = azar.rango(-0.3, 0.3) / oleada.total.max(1) as f32;
    let mut avance = base + jitter;
    let jugador_pos = jugador.translation.truncate();
    let mut posicion = posicion_en_perimetro(avance);
    for _ in 0..6 {
        if posicion.distance(jugador_pos) >= DISTANCIA_APARICION_MINIMA {
            break;
        }
        avance += 0.23;
        posicion = posicion_en_perimetro(avance);
    }

    // Un cuadrado girado 45°: visualmente un rombo, con hitbox circular propia.
    commands.spawn((
        EntidadJuego,
        Enemigo {
            velocidad: config.datos.velocidad_enemigo(oleada.numero, &mut azar),
            radio: config.datos.enemigos.radio,
            dano: config.datos.enemigos.dano,
        },
        Sprite::from_image(sprites.enemigo.clone()),
        Transform::from_xyz(posicion.x, posicion.y, 1.0),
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
#[allow(clippy::type_complexity)]
pub(crate) fn mover_enemigos(
    tiempo: Res<Time>,
    jugador: Single<&Transform, (With<Jugador>, Without<Enemigo>)>,
    mut enemigos: Query<(&mut Transform, &Enemigo), (Without<Jugador>, With<Enemigo>)>,
) {
    let dt = tiempo.delta_secs();
    let jugador_pos = jugador.translation.truncate();
    for (mut tf, enemigo) in &mut enemigos {
        let pos = tf.translation.truncate();
        let Some(dir) = (jugador_pos - pos).try_normalize() else {
            continue;
        };
        tf.translation += (dir * enemigo.velocidad * dt).extend(0.0);
    }
}
pub(crate) fn crear_particulas(
    commands: &mut Commands,
    azar: &mut Azar,
    posicion: Vec2,
    cantidad: u32,
    duracion: f32,
    sprite: &Handle<Image>,
) {
    for i in 0..cantidad {
        let angulo =
            (i as f32 / cantidad.max(1) as f32) * std::f32::consts::TAU + azar.rango(-0.35, 0.35);
        let velocidad = azar.rango(70.0, 210.0);
        commands.spawn((
            EntidadJuego,
            Particula {
                velocidad: Vec2::from_angle(angulo) * velocidad,
                vida: duracion,
                duracion,
            },
            Sprite::from_image(sprite.clone()),
            Transform::from_xyz(posicion.x, posicion.y, 5.0),
        ));
    }
}
pub(crate) fn animar_particulas(
    tiempo: Res<Time>,
    mut commands: Commands,
    mut particulas: Query<(Entity, &mut Particula, &mut Transform, &mut Sprite)>,
) {
    let dt = tiempo.delta_secs();
    for (entidad, mut particula, mut tf, mut sprite) in &mut particulas {
        particula.vida -= dt;
        if particula.vida <= 0.0 {
            commands.entity(entidad).despawn();
            continue;
        }
        particula.velocidad *= (1.0 - 2.2 * dt).max(0.0);
        tf.translation += (particula.velocidad * dt).extend(0.0);
        let proporcion = (particula.vida / particula.duracion).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, proporcion);
        tf.scale = Vec3::splat(0.55 + 0.65 * proporcion);
    }
}
/// Distancia mínima entre el segmento `a`-`b` y el punto `p`.
pub(crate) fn distancia_segmento_a_punto(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let ab = b - a;
    let denominador = ab.length_squared();
    let t = if denominador > f32::EPSILON {
        ((p - a).dot(ab) / denominador).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a + ab * t).distance(p)
}
/// Barrido del proyectil (posición anterior → actual) contra el círculo del enemigo.
/// Evita que una bala rápida atraviese un enemigo entre dos fotogramas.
#[allow(clippy::too_many_arguments)]
pub(crate) fn colisiones_proyectil_enemigo(
    mut commands: Commands,
    tiempo: Res<Time>,
    proyectiles: Query<(Entity, &Proyectil, &Transform)>,
    enemigos: Query<(Entity, &Enemigo, &Transform)>,
    mut oleada: ResMut<Oleada>,
    mut puntaje: ResMut<Puntaje>,
    mut record: ResMut<Record>,
    mut azar: ResMut<Azar>,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    sprites: Res<SpritesJuego>,
) {
    let dt = tiempo.delta_secs();
    let mut impactados = HashSet::new();
    let mut posiciones_bajas = Vec::new();

    for (entidad_proyectil, proyectil, tf) in &proyectiles {
        let actual = tf.translation.truncate();
        let anterior = actual - proyectil.velocidad * dt;
        for (entidad_enemigo, enemigo, tf_enemigo) in &enemigos {
            if impactados.contains(&entidad_enemigo) {
                continue;
            }
            let centro = tf_enemigo.translation.truncate();
            if distancia_segmento_a_punto(anterior, actual, centro)
                <= proyectil.radio + enemigo.radio
            {
                impactados.insert(entidad_enemigo);
                posiciones_bajas.push(centro);
                commands.entity(entidad_enemigo).despawn();
                commands.entity(entidad_proyectil).despawn();
                break; // una bala solo impacta al primer enemigo que encuentra
            }
        }
    }

    if !impactados.is_empty() {
        let bajas = impactados.len() as u32;
        oleada.vivos = oleada.vivos.saturating_sub(bajas);
        puntaje.0 += u64::from(bajas) * config.datos.enemigos.puntos_por_baja;
        record.anotar(puntaje.0);
        for posicion in posiciones_bajas {
            crear_particulas(
                &mut commands,
                &mut azar,
                posicion,
                config.datos.enemigos.particulas_por_baja,
                config.datos.enemigos.duracion_particula,
                &sprites.particula,
            );
        }
        commands.spawn((
            AudioPlayer::new(audio.impacto.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(VOLUMEN_IMPACTO)),
        ));
    }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn colisiones_enemigo_jugador(
    mut commands: Commands,
    mut salud: ResMut<SaludJugador>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    record: Res<Record>,
    audio: Res<RecursosAudio>,
    config: Res<ConfigJuego>,
    mut jugador: Single<(&Transform, &mut Jugador)>,
    enemigos: Query<(&Transform, &Enemigo)>,
) {
    let pos_jugador = jugador.0.translation.truncate();
    let radio_jugador = jugador.1.radio;
    let mut golpe = None;

    for (tf_enemigo, enemigo) in &enemigos {
        let distancia = pos_jugador.distance(tf_enemigo.translation.truncate());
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
    info!("Impacto: vida {}/{}", salud.actual, salud.maxima);
    commands.spawn((
        AudioPlayer::new(audio.impacto.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(VOLUMEN_IMPACTO))
            .with_speed(0.65),
    ));
    if salud.actual == 0 {
        siguiente.set(EstadoJuego::Derrota);
        info!(
            "Derrota: oleada {}, puntaje {}, record {}",
            oleada.numero, puntaje.0, record.maximo
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn perimetro_queda_dentro_de_la_arena() {
        for i in 0..100 {
            let p = posicion_en_perimetro(i as f32 / 100.0);
            assert!(p.x.abs() <= MITAD_ANCHO_ARENA - 20.0);
            assert!(p.y.abs() <= MITAD_ALTO_ARENA - 20.0);
        }
        let ancho = ANCHO_ARENA - 2.0 * MARGEN_PERIMETRO;
        let alto = ALTO_ARENA - 2.0 * MARGEN_PERIMETRO;
        let perimetro = 2.0 * (ancho + alto);
        let p = posicion_en_perimetro(0.0);
        assert!((p.x + ancho * 0.5).abs() < 0.001);
        assert!((p.y - alto * 0.5).abs() < 0.001);
        let p = posicion_en_perimetro(ancho / perimetro);
        assert!((p.x - ancho * 0.5).abs() < 0.001);
        assert!((p.y - alto * 0.5).abs() < 0.001);
        let p = posicion_en_perimetro((ancho + alto * 0.5) / perimetro);
        assert!((p.x - ancho * 0.5).abs() < 0.001);
        assert!(p.y.abs() < 0.001);
        let p = posicion_en_perimetro((2.0 * ancho + alto * 1.5) / perimetro);
        assert!((p.x + ancho * 0.5).abs() < 0.001);
        assert!(p.y.abs() < 0.001);
    }

    #[test]
    fn segmento_detecta_impacto_en_el_recorrido() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(100.0, 0.0);
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(50.0, 10.0)) <= 15.0);
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(50.0, 40.0)) > 15.0);
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(-30.0, 0.0)) > 15.0);
    }
}
