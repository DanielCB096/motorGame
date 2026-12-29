//! Mini juego de plataformas 3D de un nivel con cámara fija inclinada.
//! La física y las colisiones se comparten con el nivel 2D en
//! `plataformas_comun`; la cámara/luces/primitivas salen de `mundo3d`.

use bevy::prelude::*;

use crate::audio::{RecursosAudio, reproducir_meta, reproducir_moneda, reproducir_salto};
use crate::comun::{EstadoJuego, Pausa, ZONA_MUERTA_MANDO};
use crate::config::{ConfigCaja3d, ConfigJuego, ConfigPlataformas3d};
use crate::modelo_jugador::{
    MIRADA_BASE_MODELO, MODELO_JUGADOR_GLTF, RecursosModeloJugador, al_instanciar_modelo_jugador,
    transform_modelo_jugador,
};
use crate::mundo3d::{ESCALA_3D, agregar_iluminacion, crear_cubo};
use crate::plataformas_comun::{
    CajaFisica, CuerpoFisico, ProgresoPlataformas, RADIO_MONEDA, aplicar_salto, debe_reaparecer,
    en_meta, fijar_velocidad_horizontal, integrar_cuerpo, limitar_x, limitar_z, monedas_tocadas,
    reaparecer,
};
use crate::record::RecordPlataformas3d;

#[derive(Component, Clone, Copy)]
pub(crate) struct EntidadPlataformas3d;

#[derive(Component)]
pub(crate) struct MonedaPlataforma3d {
    logica: Vec3,
}

#[derive(Component)]
pub(crate) struct CuerpoJugador3d {
    pub(crate) cuerpo: CuerpoFisico,
}

#[derive(Component)]
pub(crate) struct PivoteJugador3d;

fn desplazamiento_y(cfg: &ConfigPlataformas3d) -> f32 {
    -(cfg.suelo.y + cfg.suelo.alto * 0.5)
}

fn a_mundo(logica: Vec3, desplazamiento: f32) -> Vec3 {
    Vec3::new(
        logica.x * ESCALA_3D,
        (logica.y + desplazamiento) * ESCALA_3D,
        logica.z * ESCALA_3D,
    )
}

fn tamano_mundo(ancho: f32, alto: f32, fondo: f32) -> Vec3 {
    Vec3::new(ancho * ESCALA_3D, alto * ESCALA_3D, fondo * ESCALA_3D)
}

fn caja_desde_config(caja: &ConfigCaja3d) -> CajaFisica {
    CajaFisica::nueva(
        Vec3::new(caja.x, caja.y, caja.z),
        caja.ancho,
        caja.fondo,
        caja.alto,
    )
}

fn solidos_3d(cfg: &ConfigPlataformas3d) -> Vec<CajaFisica> {
    let mut solidos = Vec::with_capacity(cfg.bloques.len() + 1);
    solidos.push(caja_desde_config(&cfg.suelo));
    solidos.extend(cfg.bloques.iter().map(caja_desde_config));
    solidos
}

fn material(color: Color, metallic: f32, perceptual_roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        metallic,
        perceptual_roughness,
        ..default()
    }
}

fn crear_caja_visual(
    commands: &mut Commands,
    caja: &ConfigCaja3d,
    cubo: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    desplazamiento: f32,
) {
    commands.spawn((
        EntidadPlataformas3d,
        Mesh3d(cubo.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(a_mundo(Vec3::new(caja.x, caja.y, caja.z), desplazamiento))
            .with_scale(tamano_mundo(caja.ancho, caja.alto, caja.fondo)),
    ));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn iniciar_plataformas3d(
    mut commands: Commands,
    activos: Res<AssetServer>,
    config: Res<ConfigJuego>,
    antiguas: Query<Entity, With<EntidadPlataformas3d>>,
    modelo: Res<RecursosModeloJugador>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiales: ResMut<Assets<StandardMaterial>>,
    mut progreso: ResMut<ProgresoPlataformas>,
    mut pausa: ResMut<Pausa>,
    mut record: ResMut<RecordPlataformas3d>,
) {
    for entidad in &antiguas {
        commands.entity(entidad).despawn();
    }
    let cfg = &config.datos.plataformas_3d;
    *progreso = ProgresoPlataformas {
        tiempo: 0.0,
        monedas: 0,
        total_monedas: cfg.monedas.len() as u32,
    };
    pausa.activa = false;
    record.nuevo_en_partida = false;
    let desplazamiento = desplazamiento_y(cfg);

    let cubo = crear_cubo(&mut meshes);
    let malla_moneda = meshes.add(Sphere::new(RADIO_MONEDA * ESCALA_3D));
    let material_suelo = materiales.add(material(Color::srgb(0.065, 0.10, 0.18), 0.15, 0.78));
    let material_bloque = materiales.add(material(Color::srgb(0.15, 0.35, 0.56), 0.28, 0.38));
    let material_borde = materiales.add(material(Color::srgb(0.42, 0.76, 0.98), 0.25, 0.28));
    let material_moneda = materiales.add(material(Color::srgb(1.0, 0.80, 0.24), 0.55, 0.22));
    // El cuerpo del jugador es un cian plano (unlit) para que se lea bien
    // sobre las cajas y para que la E2E pueda localizarlo por color.
    let material_jugador = materiales.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.82, 0.98),
        unlit: true,
        ..default()
    });
    let material_visor = materiales.add(material(Color::srgb(0.03, 0.10, 0.18), 0.10, 0.30));
    let material_poste = materiales.add(material(Color::srgb(0.85, 0.90, 0.96), 0.40, 0.25));
    let material_meta = materiales.add(material(Color::srgb(0.25, 0.90, 0.48), 0.25, 0.30));

    crear_caja_visual(
        &mut commands,
        &cfg.suelo,
        &cubo,
        &material_suelo,
        desplazamiento,
    );
    for bloque in &cfg.bloques {
        crear_caja_visual(
            &mut commands,
            bloque,
            &cubo,
            &material_bloque,
            desplazamiento,
        );
        let alto_borde = 4.0_f32;
        let borde = ConfigCaja3d {
            x: bloque.x,
            y: bloque.y + bloque.alto * 0.5 + alto_borde * 0.5,
            z: bloque.z,
            ancho: bloque.ancho + 4.0,
            alto: alto_borde,
            fondo: bloque.fondo + 4.0,
        };
        crear_caja_visual(
            &mut commands,
            &borde,
            &cubo,
            &material_borde,
            desplazamiento,
        );
    }
    for moneda in &cfg.monedas {
        let logica = Vec3::new(moneda.x, moneda.y, moneda.z);
        commands.spawn((
            EntidadPlataformas3d,
            MonedaPlataforma3d { logica },
            Mesh3d(malla_moneda.clone()),
            MeshMaterial3d(material_moneda.clone()),
            Transform::from_translation(a_mundo(logica, desplazamiento)),
        ));
    }

    let meta = &cfg.meta;
    let poste = ConfigCaja3d {
        x: meta.x - meta.ancho * 0.5 + 3.0,
        y: meta.y,
        z: meta.z,
        ancho: 6.0,
        alto: meta.alto,
        fondo: 6.0,
    };
    crear_caja_visual(
        &mut commands,
        &poste,
        &cubo,
        &material_poste,
        desplazamiento,
    );
    let ancho_bandera = (meta.ancho - 8.0).max(8.0);
    let alto_bandera = (meta.alto * 0.35).max(12.0);
    let bandera = ConfigCaja3d {
        x: poste.x + ancho_bandera * 0.5,
        y: meta.y + meta.alto * 0.5 - 6.0 - alto_bandera * 0.5,
        z: meta.z,
        ancho: ancho_bandera,
        alto: alto_bandera,
        fondo: 4.0,
    };
    crear_caja_visual(
        &mut commands,
        &bandera,
        &cubo,
        &material_meta,
        desplazamiento,
    );

    let logica_inicio = Vec3::new(cfg.inicio.x, cfg.inicio.y, cfg.inicio.z);
    let cuerpo = CuerpoFisico {
        posicion: logica_inicio,
        velocidad: Vec3::ZERO,
        ancho: cfg.ancho_jugador,
        alto: cfg.alto_jugador,
        fondo: cfg.fondo_jugador,
        en_suelo: false,
    };
    commands
        .spawn((
            EntidadPlataformas3d,
            CuerpoJugador3d { cuerpo },
            Transform::from_translation(a_mundo(logica_inicio, desplazamiento)),
            Visibility::default(),
        ))
        .with_children(|padre| {
            padre
                .spawn((PivoteJugador3d, Transform::IDENTITY, Visibility::default()))
                .with_children(|pivote| {
                    if modelo.habilitado {
                        pivote
                            .spawn((
                                WorldAssetRoot(activos.load(
                                    GltfAssetLabel::Scene(0).from_asset(MODELO_JUGADOR_GLTF),
                                )),
                                transform_modelo_jugador(cfg.alto_jugador),
                            ))
                            .observe(al_instanciar_modelo_jugador);
                    } else {
                        pivote
                            .spawn((
                                Mesh3d(cubo.clone()),
                                MeshMaterial3d(material_jugador),
                                Transform::from_scale(tamano_mundo(
                                    cfg.ancho_jugador,
                                    cfg.alto_jugador,
                                    cfg.fondo_jugador,
                                )),
                            ))
                            .with_children(|visual| {
                                visual.spawn((
                                    Mesh3d(cubo.clone()),
                                    MeshMaterial3d(material_visor),
                                    Transform::from_xyz(0.0, 0.20, 0.505)
                                        .with_scale(Vec3::new(0.62, 0.16, 0.035)),
                                ));
                            });
                    }
                });
        });

    agregar_iluminacion(&mut commands, EntidadPlataformas3d);
    info!(
        "Plataformas 3D iniciadas: {} bloques, {} monedas, meta en ({:.0}, {:.0}, {:.0})",
        cfg.bloques.len(),
        cfg.monedas.len(),
        cfg.meta.x,
        cfg.meta.y,
        cfg.meta.z
    );
}

pub(crate) fn mover_jugador_plataformas3d(
    mut commands: Commands,
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    config: Res<ConfigJuego>,
    audio: Res<RecursosAudio>,
    mut jugador: Single<(&mut Transform, &mut CuerpoJugador3d)>,
) {
    let cfg = &config.datos.plataformas_3d;
    let dt = tiempo.delta_secs().min(1.0 / 30.0);

    let mut direccion = Vec2::ZERO;
    if teclas.pressed(KeyCode::KeyW) || teclas.pressed(KeyCode::ArrowUp) {
        direccion.y -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyS) || teclas.pressed(KeyCode::ArrowDown) {
        direccion.y += 1.0;
    }
    if teclas.pressed(KeyCode::KeyA) || teclas.pressed(KeyCode::ArrowLeft) {
        direccion.x -= 1.0;
    }
    if teclas.pressed(KeyCode::KeyD) || teclas.pressed(KeyCode::ArrowRight) {
        direccion.x += 1.0;
    }
    let mut saltar = teclas.just_pressed(KeyCode::Space);
    for mando in &mandos {
        let stick = mando.left_stick();
        if stick.length() > ZONA_MUERTA_MANDO {
            direccion.x += stick.x;
            direccion.y -= stick.y;
        }
        let dpad = mando.dpad();
        direccion.x += dpad.x;
        direccion.y -= dpad.y;
        saltar |= mando.just_pressed(GamepadButton::South);
    }

    let cuerpo = &mut jugador.1.cuerpo;
    fijar_velocidad_horizontal(cuerpo, direccion, cfg.velocidad);
    if aplicar_salto(cuerpo, saltar, cfg.velocidad_salto) {
        reproducir_salto(&mut commands, &audio);
    }

    let solidos = solidos_3d(cfg);
    integrar_cuerpo(cuerpo, dt, cfg.gravedad, &solidos);
    limitar_x(cuerpo, cfg.ancho_nivel);
    limitar_z(cuerpo, cfg.fondo_nivel);
    if debe_reaparecer(cuerpo, cfg.alto_nivel) {
        reaparecer(cuerpo, Vec3::new(cfg.inicio.x, cfg.inicio.y, cfg.inicio.z));
        info!("Plataformas 3D: caida; reaparicion en el inicio");
    }
    let posicion = cuerpo.posicion;
    jugador.0.translation = a_mundo(posicion, desplazamiento_y(cfg));
}

/// El pivote visual gira sin tocar la caja de colisión ni la física.
pub(crate) fn orientar_jugador_plataformas3d(
    cuerpo: Single<&CuerpoJugador3d>,
    mut pivote: Single<&mut Transform, With<PivoteJugador3d>>,
) {
    let direccion = Vec2::new(cuerpo.cuerpo.velocidad.x, cuerpo.cuerpo.velocidad.z);
    if direccion.length_squared() > 1.0 {
        let angulo = direccion.x.atan2(direccion.y) + MIRADA_BASE_MODELO;
        pivote.rotation = Quat::from_rotation_y(angulo);
    }
}

pub(crate) fn recoger_monedas_plataformas3d(
    mut commands: Commands,
    mut progreso: ResMut<ProgresoPlataformas>,
    jugador: Single<&CuerpoJugador3d>,
    monedas: Query<(Entity, &MonedaPlataforma3d)>,
    audio: Res<RecursosAudio>,
) {
    let lista: Vec<(Entity, Vec3)> = monedas
        .iter()
        .map(|(entidad, moneda)| (entidad, moneda.logica))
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
            "Moneda de plataformas 3D recogida: {}/{}",
            progreso.monedas, progreso.total_monedas
        );
        reproducir_moneda(&mut commands, &audio);
    }
}

pub(crate) fn comprobar_meta_plataformas3d(
    mut commands: Commands,
    config: Res<ConfigJuego>,
    jugador: Single<&CuerpoJugador3d>,
    progreso: Res<ProgresoPlataformas>,
    mut record: ResMut<RecordPlataformas3d>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
    audio: Res<RecursosAudio>,
) {
    let meta = caja_desde_config(&config.datos.plataformas_3d.meta);
    if !en_meta(&jugador.cuerpo, &meta) {
        return;
    }
    let tiempo_ms = ((progreso.tiempo * 1000.0).round() as u64).max(1);
    let nuevo_record = record.registrar_tiempo(tiempo_ms);
    info!(
        "Plataformas 3D completadas: tiempo {:.2} s ({} ms), monedas {}/{}, nuevo record: {}",
        progreso.tiempo, tiempo_ms, progreso.monedas, progreso.total_monedas, nuevo_record
    );
    siguiente.set(EstadoJuego::FinPlataformas3d);
    reproducir_meta(&mut commands, &audio);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::config::ConfigPartida;
    use crate::plataformas_comun::MARGEN_CAIDA;

    fn cuerpo(ancho: f32, alto: f32, fondo: f32, posicion: Vec3) -> CuerpoFisico {
        CuerpoFisico {
            posicion,
            velocidad: Vec3::ZERO,
            ancho,
            alto,
            fondo,
            en_suelo: false,
        }
    }

    fn simular(
        cuerpo: &mut CuerpoFisico,
        cfg: &ConfigPlataformas3d,
        segundos: f32,
        dt: f32,
    ) -> f32 {
        let solidos = solidos_3d(cfg);
        let pasos = (segundos / dt).round() as usize;
        let mut pico = cuerpo.posicion.y;
        for _ in 0..pasos {
            integrar_cuerpo(cuerpo, dt, cfg.gravedad, &solidos);
            pico = pico.max(cuerpo.posicion.y);
        }
        pico
    }

    #[test]
    fn aterriza_sobre_una_caja_3d_y_no_en_el_suelo() {
        let cfg = ConfigPartida::default().plataformas_3d;
        let bloque = cfg.bloques[1];
        let mut sobre_caja = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(bloque.x, bloque.y + 180.0, bloque.z),
        );
        simular(&mut sobre_caja, &cfg, 2.0, 1.0 / 120.0);
        let reposo_caja = bloque.y + bloque.alto * 0.5 + cfg.alto_jugador * 0.5;
        assert!(sobre_caja.en_suelo);
        assert!(
            (sobre_caja.posicion.y - reposo_caja).abs() < 0.01,
            "y={}",
            sobre_caja.posicion.y
        );
        assert!(sobre_caja.posicion.y > cfg.suelo.y + 50.0);

        // Misma X/Y pero fuera de la huella Z de la caja: debe caer al suelo.
        let z_fuera = bloque.z + bloque.fondo * 0.5 + cfg.fondo_jugador * 0.5 + 20.0;
        let mut fuera_de_caja = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(bloque.x, bloque.y + 180.0, z_fuera),
        );
        simular(&mut fuera_de_caja, &cfg, 2.0, 1.0 / 120.0);
        let reposo_suelo = cfg.suelo.y + cfg.suelo.alto * 0.5 + cfg.alto_jugador * 0.5;
        assert!(fuera_de_caja.en_suelo);
        assert!(
            (fuera_de_caja.posicion.y - reposo_suelo).abs() < 0.01,
            "y={}",
            fuera_de_caja.posicion.y
        );
    }

    #[test]
    fn caida_fuera_del_nivel_3d_reaparece_en_el_inicio() {
        let cfg = ConfigPartida::default().plataformas_3d;
        let mut c = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(0.0, -(cfg.alto_nivel * 0.5 + MARGEN_CAIDA + 1.0), 0.0),
        );
        assert!(debe_reaparecer(&c, cfg.alto_nivel));
        let inicio = Vec3::new(cfg.inicio.x, cfg.inicio.y, cfg.inicio.z);
        reaparecer(&mut c, inicio);
        assert_eq!(c.posicion, inicio);
        assert_eq!(c.velocidad, Vec3::ZERO);
        assert!(!c.en_suelo);
        let encima = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(0.0, 0.0, 0.0),
        );
        assert!(!debe_reaparecer(&encima, cfg.alto_nivel));
    }

    #[test]
    fn moneda_3d_se_detecta_con_solapamiento() {
        let cfg = ConfigPartida::default().plataformas_3d;
        let monedas: Vec<Vec3> = cfg
            .monedas
            .iter()
            .map(|m| Vec3::new(m.x, m.y, m.z))
            .collect();
        let bloque = cfg.bloques[1];
        let reposo = bloque.y + bloque.alto * 0.5 + cfg.alto_jugador * 0.5;
        let sobre_bloque = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(bloque.x, reposo, 0.0),
        );
        assert!(monedas_tocadas(&sobre_bloque, &monedas).contains(&1));
        let inicio = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(cfg.inicio.x, cfg.inicio.y, cfg.inicio.z),
        );
        assert!(monedas_tocadas(&inicio, &monedas).is_empty());
    }

    #[test]
    fn meta_3d_se_detecta_solo_al_llegar() {
        let cfg = ConfigPartida::default().plataformas_3d;
        let meta = caja_desde_config(&cfg.meta);
        let en_objetivo = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(cfg.meta.x, cfg.meta.y, cfg.meta.z),
        );
        assert!(en_meta(&en_objetivo, &meta));
        let inicio = cuerpo(
            cfg.ancho_jugador,
            cfg.alto_jugador,
            cfg.fondo_jugador,
            Vec3::new(cfg.inicio.x, cfg.inicio.y, cfg.inicio.z),
        );
        assert!(!en_meta(&inicio, &meta));
    }
}
