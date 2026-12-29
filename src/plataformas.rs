//! Mini juego de plataformas 2D de un nivel. La física y la lógica de
//! plataformas viven en `plataformas_comun` y se comparten con el nivel 3D.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use crate::audio::{RecursosAudio, reproducir_meta, reproducir_moneda, reproducir_salto};
use crate::comun::{EstadoJuego, Pausa, ZONA_MUERTA_MANDO};
use crate::config::{ConfigJuego, ConfigRect};
use crate::plataformas_comun::{
    CajaFisica, CuerpoFisico, ProgresoPlataformas, RADIO_MONEDA, aplicar_salto, debe_reaparecer,
    en_meta, fijar_velocidad_horizontal, integrar_cuerpo, limitar_x, monedas_tocadas, reaparecer,
    solidos_2d,
};
use crate::record::RecordPlataformas;

const Z_FONDO: f32 = -8.0;
const Z_PLATAFORMA: f32 = 0.0;
const Z_META: f32 = 1.0;
const Z_MONEDA: f32 = 2.0;
const Z_JUGADOR: f32 = 3.0;
const COLOR_FONDO: Color = Color::srgb(0.035, 0.050, 0.085);
const COLOR_SUELO: Color = Color::srgb(0.15, 0.22, 0.34);
const COLOR_BLOQUE: Color = Color::srgb(0.20, 0.33, 0.48);
const COLOR_BORDE_BLOQUE: Color = Color::srgb(0.46, 0.76, 0.96);
const COLOR_MONEDA: Color = Color::srgb(1.0, 0.82, 0.25);
const COLOR_JUGADOR: Color = Color::srgb(0.32, 0.88, 0.95);
const COLOR_POSTE: Color = Color::srgb(0.85, 0.90, 0.95);
const COLOR_META: Color = Color::srgb(0.35, 0.92, 0.50);

#[derive(Component)]
pub(crate) struct EntidadPlataformas;

#[derive(Component)]
pub(crate) struct MonedaPlataforma;

#[derive(Component)]
pub(crate) struct CuerpoJugador {
    pub(crate) cuerpo: CuerpoFisico,
}

fn crear_rectangulo_visual(
    commands: &mut Commands,
    rect: &ConfigRect,
    color: Color,
    resaltar_borde: bool,
) {
    commands.spawn((
        EntidadPlataformas,
        Sprite::from_color(color, Vec2::new(rect.ancho, rect.alto)),
        Transform::from_xyz(rect.x, rect.y, Z_PLATAFORMA),
    ));
    if resaltar_borde {
        commands.spawn((
            EntidadPlataformas,
            Sprite::from_color(COLOR_BORDE_BLOQUE, Vec2::new(rect.ancho, 4.0)),
            Transform::from_xyz(rect.x, rect.y + rect.alto * 0.5 - 2.0, Z_PLATAFORMA + 0.1),
        ));
    }
}

pub(crate) fn iniciar_plataformas(
    mut commands: Commands,
    config: Res<ConfigJuego>,
    antiguas: Query<Entity, With<EntidadPlataformas>>,
    mut progreso: ResMut<ProgresoPlataformas>,
    mut pausa: ResMut<Pausa>,
    mut record: ResMut<RecordPlataformas>,
) {
    for entidad in &antiguas {
        commands.entity(entidad).despawn();
    }
    let cfg = &config.datos.plataformas;
    *progreso = ProgresoPlataformas {
        tiempo: 0.0,
        monedas: 0,
        total_monedas: cfg.monedas.len() as u32,
    };
    pausa.activa = false;
    record.nuevo_en_partida = false;

    // Fondo opaco que tapa el escenario 2D de la arena (que vive detrás, en z=-10/-9).
    commands.spawn((
        EntidadPlataformas,
        Sprite::from_color(COLOR_FONDO, Vec2::new(cfg.ancho_nivel, cfg.alto_nivel)),
        Transform::from_xyz(0.0, 0.0, Z_FONDO),
    ));
    crear_rectangulo_visual(&mut commands, &cfg.suelo, COLOR_SUELO, false);
    for bloque in &cfg.bloques {
        crear_rectangulo_visual(&mut commands, bloque, COLOR_BLOQUE, true);
    }
    for moneda in &cfg.monedas {
        commands.spawn((
            EntidadPlataformas,
            MonedaPlataforma,
            Sprite::from_color(COLOR_MONEDA, Vec2::splat(RADIO_MONEDA * 2.0)),
            Transform {
                translation: Vec3::new(moneda.x, moneda.y, Z_MONEDA),
                rotation: Quat::from_rotation_z(FRAC_PI_4),
                ..default()
            },
        ));
    }

    // Meta visible: poste y bandera; la colisión es el rectángulo `meta`.
    let meta = &cfg.meta;
    commands.spawn((
        EntidadPlataformas,
        Sprite::from_color(COLOR_POSTE, Vec2::new(6.0, meta.alto)),
        Transform::from_xyz(meta.x - meta.ancho * 0.5 + 3.0, meta.y, Z_META),
    ));
    let ancho_bandera = (meta.ancho - 8.0).max(8.0);
    let alto_bandera = (meta.alto * 0.35).max(12.0);
    commands.spawn((
        EntidadPlataformas,
        Sprite::from_color(COLOR_META, Vec2::new(ancho_bandera, alto_bandera)),
        Transform::from_xyz(
            meta.x - meta.ancho * 0.5 + 3.0 + ancho_bandera * 0.5,
            meta.y + meta.alto * 0.5 - 6.0 - alto_bandera * 0.5,
            Z_META + 0.1,
        ),
    ));

    commands.spawn((
        EntidadPlataformas,
        CuerpoJugador {
            cuerpo: CuerpoFisico {
                posicion: Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0),
                velocidad: Vec3::ZERO,
                ancho: cfg.ancho_jugador,
                alto: cfg.alto_jugador,
                fondo: 1.0,
                en_suelo: false,
            },
        },
        Sprite::from_color(
            COLOR_JUGADOR,
            Vec2::new(cfg.ancho_jugador, cfg.alto_jugador),
        ),
        Transform::from_xyz(cfg.inicio.x, cfg.inicio.y, Z_JUGADOR),
    ));
    info!(
        "Plataformas iniciada: {} bloques, {} monedas, meta en ({:.0}, {:.0})",
        cfg.bloques.len(),
        cfg.monedas.len(),
        cfg.meta.x,
        cfg.meta.y
    );
}

pub(crate) fn mover_jugador_plataformas(
    mut commands: Commands,
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    config: Res<ConfigJuego>,
    audio: Res<RecursosAudio>,
    mut jugador: Single<(&mut Transform, &mut CuerpoJugador)>,
) {
    let cfg = &config.datos.plataformas;
    let dt = tiempo.delta_secs().min(1.0 / 30.0);

    let mut direccion = 0.0_f32;
    if teclas.pressed(KeyCode::KeyA) || teclas.pressed(KeyCode::ArrowLeft) {
        direccion -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyD) || teclas.pressed(KeyCode::ArrowRight) {
        direccion += 1.0;
    }
    let mut saltar = teclas.just_pressed(KeyCode::Space)
        || teclas.just_pressed(KeyCode::KeyW)
        || teclas.just_pressed(KeyCode::ArrowUp);
    for mando in &mandos {
        let stick = mando.left_stick();
        if stick.x.abs() > ZONA_MUERTA_MANDO {
            direccion += stick.x;
        }
        direccion += mando.dpad().x;
        saltar |= mando.just_pressed(GamepadButton::South);
    }

    let cuerpo = &mut jugador.1.cuerpo;
    fijar_velocidad_horizontal(
        cuerpo,
        Vec2::new(direccion.clamp(-1.0, 1.0), 0.0),
        cfg.velocidad,
    );
    if aplicar_salto(cuerpo, saltar, cfg.velocidad_salto) {
        reproducir_salto(&mut commands, &audio);
    }

    let solidos = solidos_2d(cfg);
    integrar_cuerpo(cuerpo, dt, cfg.gravedad, &solidos);
    limitar_x(cuerpo, cfg.ancho_nivel);
    if debe_reaparecer(cuerpo, cfg.alto_nivel) {
        reaparecer(cuerpo, Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0));
        info!("Plataformas: caida; reaparicion en el inicio");
    }
    let posicion = cuerpo.posicion;
    jugador.0.translation.x = posicion.x;
    jugador.0.translation.y = posicion.y;
    jugador.0.translation.z = Z_JUGADOR;
}

pub(crate) fn recoger_monedas_plataformas(
    mut commands: Commands,
    mut progreso: ResMut<ProgresoPlataformas>,
    jugador: Single<&CuerpoJugador>,
    monedas: Query<(Entity, &Transform), With<MonedaPlataforma>>,
    audio: Res<RecursosAudio>,
) {
    let lista: Vec<(Entity, Vec3)> = monedas
        .iter()
        .map(|(entidad, tf)| (entidad, Vec3::new(tf.translation.x, tf.translation.y, 0.0)))
        .collect();
    let posiciones: Vec<Vec3> = lista.iter().map(|(_, pos)| *pos).collect();
    let tocadas = monedas_tocadas(&jugador.cuerpo, &posiciones);
    for indice in &tocadas {
        let Some((entidad, _)) = lista.get(*indice) else {
            continue;
        };
        commands.entity(*entidad).despawn();
        progreso.monedas += 1;
    }
    if !tocadas.is_empty() {
        info!(
            "Moneda de plataformas recogida: {}/{}",
            progreso.monedas, progreso.total_monedas
        );
        reproducir_moneda(&mut commands, &audio);
    }
}

pub(crate) fn comprobar_meta_plataformas(
    mut commands: Commands,
    config: Res<ConfigJuego>,
    jugador: Single<&CuerpoJugador>,
    progreso: Res<ProgresoPlataformas>,
    mut record: ResMut<RecordPlataformas>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
    audio: Res<RecursosAudio>,
) {
    let meta = CajaFisica::desde_rect_2d(&config.datos.plataformas.meta);
    if !en_meta(&jugador.cuerpo, &meta) {
        return;
    }
    let tiempo_ms = ((progreso.tiempo * 1000.0).round() as u64).max(1);
    let nuevo_record = record.registrar_tiempo(tiempo_ms);
    info!(
        "Plataformas completadas: tiempo {:.2} s ({} ms), monedas {}/{}, nuevo record: {}",
        progreso.tiempo, tiempo_ms, progreso.monedas, progreso.total_monedas, nuevo_record
    );
    siguiente.set(EstadoJuego::FinPlataformas);
    reproducir_meta(&mut commands, &audio);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::config::{ConfigPartida, ConfigPlataformas};
    use crate::plataformas_comun::{formatear_tiempo, formatear_tiempo_ms};

    fn cuerpo(ancho: f32, alto: f32, posicion: Vec3) -> CuerpoFisico {
        CuerpoFisico {
            posicion,
            velocidad: Vec3::ZERO,
            ancho,
            alto,
            fondo: 1.0,
            en_suelo: false,
        }
    }

    fn simular(cuerpo: &mut CuerpoFisico, cfg: &ConfigPlataformas, segundos: f32, dt: f32) -> f32 {
        let solidos = solidos_2d(cfg);
        let pasos = (segundos / dt).round() as usize;
        let mut pico = cuerpo.posicion.y;
        for _ in 0..pasos {
            integrar_cuerpo(cuerpo, dt, cfg.gravedad, &solidos);
            pico = pico.max(cuerpo.posicion.y);
        }
        pico
    }

    #[test]
    fn gravedad_y_aterrizaje_en_el_suelo() {
        let cfg = ConfigPartida::default().plataformas;
        let mut c = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(-430.0, -250.0, 0.0),
        );
        simular(&mut c, &cfg, 2.0, 1.0 / 120.0);
        let reposo = cfg.suelo.y + cfg.suelo.alto * 0.5 + cfg.alto_jugador * 0.5;
        assert!(c.en_suelo);
        assert!((c.posicion.y - reposo).abs() < 0.01, "y={}", c.posicion.y);
        assert_eq!(c.velocidad.y, 0.0);
    }

    #[test]
    fn salto_sube_y_vuelve_a_aterrizar() {
        let cfg = ConfigPartida::default().plataformas;
        let reposo = cfg.suelo.y + cfg.suelo.alto * 0.5 + cfg.alto_jugador * 0.5;
        let mut c = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            // Fuera del ancho del primer bloque, para volver al suelo.
            Vec3::new(-470.0, reposo, 0.0),
        );
        c.en_suelo = true;
        c.velocidad.y = cfg.velocidad_salto;
        let pico = simular(&mut c, &cfg, 2.0, 1.0 / 120.0);
        assert!(pico > reposo + 60.0, "pico={pico}");
        assert!(c.en_suelo);
        assert!((c.posicion.y - reposo).abs() < 0.01);
    }

    #[test]
    fn aterriza_sobre_un_bloque_y_no_en_el_suelo() {
        let cfg = ConfigPartida::default().plataformas;
        let bloque = cfg.bloques[1];
        let mut c = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(bloque.x, bloque.y + 180.0, 0.0),
        );
        simular(&mut c, &cfg, 2.0, 1.0 / 120.0);
        let reposo = bloque.y + bloque.alto * 0.5 + cfg.alto_jugador * 0.5;
        assert!(c.en_suelo);
        assert!((c.posicion.y - reposo).abs() < 0.01, "y={}", c.posicion.y);
        assert!(c.posicion.y > cfg.suelo.y + 50.0);
    }

    #[test]
    fn monedas_tocadas_detecta_el_solapamiento() {
        let cfg = ConfigPartida::default().plataformas;
        let monedas: Vec<Vec3> = cfg
            .monedas
            .iter()
            .map(|m| Vec3::new(m.x, m.y, 0.0))
            .collect();
        let bloque = cfg.bloques[1];
        let reposo = bloque.y + bloque.alto * 0.5 + cfg.alto_jugador * 0.5;
        let sobre_bloque = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(bloque.x, reposo, 0.0),
        );
        assert!(monedas_tocadas(&sobre_bloque, &monedas).contains(&1));
        let inicio = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0),
        );
        assert!(monedas_tocadas(&inicio, &monedas).is_empty());
    }

    #[test]
    fn meta_se_detecta_solo_al_llegar() {
        let cfg = ConfigPartida::default().plataformas;
        let en_objetivo = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(cfg.meta.x, cfg.meta.y, 0.0),
        );
        let meta = CajaFisica::desde_rect_2d(&cfg.meta);
        assert!(en_meta(&en_objetivo, &meta));
        let inicio = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0),
        );
        assert!(!en_meta(&inicio, &meta));
    }

    #[test]
    fn caida_fuera_del_nivel_reaparece_en_el_inicio() {
        let cfg = ConfigPartida::default().plataformas;
        let mut c = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(
                0.0,
                -(cfg.alto_nivel * 0.5 + crate::plataformas_comun::MARGEN_CAIDA + 1.0),
                0.0,
            ),
        );
        assert!(debe_reaparecer(&c, cfg.alto_nivel));
        reaparecer(&mut c, Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0));
        assert_eq!(c.posicion, Vec3::new(cfg.inicio.x, cfg.inicio.y, 0.0));
        assert_eq!(c.velocidad, Vec3::ZERO);
        assert!(!c.en_suelo);
        let encima = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            Vec3::new(0.0, 0.0, 0.0),
        );
        assert!(!debe_reaparecer(&encima, cfg.alto_nivel));
    }

    #[test]
    fn formato_de_tiempo() {
        assert_eq!(formatear_tiempo_ms(0), "00:00.0");
        assert_eq!(formatear_tiempo_ms(12_340), "00:12.3");
        assert_eq!(formatear_tiempo(65.7), "01:05.7");
    }
}
