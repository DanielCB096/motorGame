//! Arena Bevy — Tranche 2 · Núcleo 2D
//!
//! Cámara cenital fija, arena con límites, jugador, enemigos que persiguen,
//! proyectiles, colisiones círculo-círculo, vida/daño, oleadas crecientes y HUD.
//! La física es propia (sin Rapier): solo distancias y segmentos en 2D.

use std::collections::HashSet;

use bevy::prelude::*;

// ---------------------------------------------------------------------------
// Ventana y arena
// ---------------------------------------------------------------------------

const ANCHO_VENTANA: u32 = 1280;
const ALTO_VENTANA: u32 = 720;

const ANCHO_ARENA: f32 = 1280.0;
const ALTO_ARENA: f32 = 720.0;
const MITAD_ANCHO_ARENA: f32 = ANCHO_ARENA * 0.5;
const MITAD_ALTO_ARENA: f32 = ALTO_ARENA * 0.5;
const GROSOR_BORDE: f32 = 4.0;

// ---------------------------------------------------------------------------
// Jugador y disparo
// ---------------------------------------------------------------------------

const VELOCIDAD_JUGADOR: f32 = 320.0; // píxeles por segundo (igual que tranche 1)
const RADIO_JUGADOR: f32 = 18.0; // hitbox circular, algo menor que el sprite de 64×64
const VIDA_MAXIMA: i32 = 100;
const ENFRIAMIENTO_GOLPE: f32 = 0.85; // segundos de invulnerabilidad tras un impacto
const INTERVALO_DISPARO: f32 = 0.10; // 10 disparos por segundo como máximo
const VELOCIDAD_PROYECTIL: f32 = 1100.0;
const RADIO_PROYECTIL: f32 = 5.0;
const DISTANCIA_BOCA: f32 = 30.0; // el proyectil nace delante del morro
const ZONA_MUERTA_MANDO: f32 = 0.2;

// ---------------------------------------------------------------------------
// Enemigos, oleadas y puntaje
// ---------------------------------------------------------------------------

const RADIO_ENEMIGO: f32 = 13.0;
const TAMANO_ENEMIGO: f32 = 22.0;
const DANO_ENEMIGO: i32 = 10;
const VELOCIDAD_BASE_ENEMIGO: f32 = 74.0;
const VELOCIDAD_EXTRA_POR_OLEADA: f32 = 6.0;
const MAX_ENEMIGOS_ACTIVOS: u32 = 240;
const ENEMIGOS_INICIALES: u32 = 20;
const ENEMIGOS_EXTRA_POR_OLEADA: u32 = 15; // oleada 7 = 110 enemigos
const PAUSA_ENTRE_OLEADAS: f32 = 1.25;
const CADENCIA_APARICION: f32 = 0.02;
const MARGEN_PERIMETRO: f32 = 30.0; // los enemigos nacen dentro del borde
const DISTANCIA_APARICION_MINIMA: f32 = 150.0; // no nacer encima del jugador
const PUNTOS_POR_BAJA: u64 = 10;
const BONUS_POR_OLEADA: u64 = 50; // multiplicado por el número de oleada

const INTERVALO_FPS: f32 = 1.0;

// ---------------------------------------------------------------------------
// Componentes y recursos
// ---------------------------------------------------------------------------

#[derive(Component)]
struct Jugador {
    radio: f32,
    enfriamiento_golpe: f32,
}

#[derive(Component)]
struct Enemigo {
    velocidad: f32,
    radio: f32,
    dano: i32,
}

#[derive(Component)]
struct Proyectil {
    velocidad: Vec2,
    radio: f32,
}

#[derive(Component, Clone, Copy)]
enum CampoHud {
    Vida,
    Oleada,
    Puntos,
}

#[derive(Component)]
struct OverlayDerrota;

#[derive(Component)]
struct TextoDerrota;

#[derive(Resource, PartialEq, Eq, Clone, Copy, Default)]
enum EstadoJuego {
    #[default]
    Jugando,
    Derrota,
}

#[derive(Resource)]
struct SaludJugador {
    actual: i32,
    maxima: i32,
}

impl Default for SaludJugador {
    fn default() -> Self {
        Self {
            actual: VIDA_MAXIMA,
            maxima: VIDA_MAXIMA,
        }
    }
}

#[derive(Resource, Default)]
struct Puntaje(u64);

#[derive(Resource)]
struct Oleada {
    numero: u32,
    total: u32,
    por_generar: u32,
    vivos: u32,
    pico_vivos: u32,
    inicio_perimetro: f32,
    hito_cien_anunciado: bool,
}

impl Default for Oleada {
    fn default() -> Self {
        let total = total_enemigos_oleada(1);
        Self {
            numero: 1,
            total,
            por_generar: total,
            vivos: 0,
            pico_vivos: 0,
            inicio_perimetro: 0.0,
            hito_cien_anunciado: false,
        }
    }
}

#[derive(Resource)]
struct Aparicion {
    pausa: Timer,
    cadencia: Timer,
}

impl Default for Aparicion {
    fn default() -> Self {
        Self {
            pausa: Timer::from_seconds(PAUSA_ENTRE_OLEADAS, TimerMode::Once),
            cadencia: Timer::from_seconds(CADENCIA_APARICION, TimerMode::Repeating),
        }
    }
}

#[derive(Resource)]
struct CadenciaDisparo(Timer);

impl Default for CadenciaDisparo {
    fn default() -> Self {
        Self(Timer::from_seconds(INTERVALO_DISPARO, TimerMode::Repeating))
    }
}

/// Generador xorshift64* determinista: evita añadir una dependencia solo por azar.
#[derive(Resource)]
struct Azar {
    estado: u64,
}

impl Default for Azar {
    fn default() -> Self {
        Self {
            estado: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

impl Azar {
    fn siguiente_u64(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Número uniforme en [0, 1).
    fn flotante(&mut self) -> f32 {
        (self.siguiente_u64() >> 40) as f32 / (1u32 << 24) as f32
    }

    fn rango(&mut self, minimo: f32, maximo: f32) -> f32 {
        minimo + (maximo - minimo) * self.flotante()
    }
}

#[derive(Resource, Default)]
struct ContadorFps {
    tiempo: f32,
    fotogramas: u32,
    ultimo: f32,
}

#[derive(Resource, Default)]
struct UltimoTitulo(String);

/// Última posición conocida del cursor en la ventana. Se actualiza con los
/// eventos `CursorMoved` para que el apuntado siga funcionando aunque el cursor
/// salga un instante de la ventana (o quede ocluida por otra aplicación).
#[derive(Resource, Default)]
struct Puntero {
    ultima_posicion: Option<Vec2>,
}

// ---------------------------------------------------------------------------
// Arranque
// ---------------------------------------------------------------------------

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.028, 0.036, 0.065)))
        .init_resource::<ContadorFps>()
        .init_resource::<UltimoTitulo>()
        .init_resource::<Puntero>()
        .init_resource::<EstadoJuego>()
        .init_resource::<SaludJugador>()
        .init_resource::<Puntaje>()
        .init_resource::<Oleada>()
        .init_resource::<Aparicion>()
        .init_resource::<CadenciaDisparo>()
        .init_resource::<Azar>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arena Bevy · Tranche 2".into(),
                resolution: (ANCHO_VENTANA, ALTO_VENTANA).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, iniciar)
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
                mostrar_derrota,
                actualizar_hud,
                mostrar_fps,
            )
                .chain(),
        )
        .run();
}

fn iniciar(
    mut commands: Commands,
    activos: Res<AssetServer>,
    mut oleada: ResMut<Oleada>,
    mut azar: ResMut<Azar>,
) {
    commands.spawn(Camera2d);

    // Suelo y bordes de la arena (cámara cenital fija, 1 unidad = 1 píxel lógico).
    let color_suelo = Color::srgb(0.075, 0.102, 0.172);
    let color_borde = Color::srgb(0.24, 0.52, 0.72);
    commands.spawn((
        Sprite::from_color(color_suelo, Vec2::new(ANCHO_ARENA, ALTO_ARENA)),
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    commands.spawn((
        Sprite::from_color(color_borde, Vec2::new(ANCHO_ARENA, GROSOR_BORDE)),
        Transform::from_xyz(0.0, MITAD_ALTO_ARENA - GROSOR_BORDE * 0.5, -9.0),
    ));
    commands.spawn((
        Sprite::from_color(color_borde, Vec2::new(ANCHO_ARENA, GROSOR_BORDE)),
        Transform::from_xyz(0.0, -MITAD_ALTO_ARENA + GROSOR_BORDE * 0.5, -9.0),
    ));
    commands.spawn((
        Sprite::from_color(color_borde, Vec2::new(GROSOR_BORDE, ALTO_ARENA)),
        Transform::from_xyz(-MITAD_ANCHO_ARENA + GROSOR_BORDE * 0.5, 0.0, -9.0),
    ));
    commands.spawn((
        Sprite::from_color(color_borde, Vec2::new(GROSOR_BORDE, ALTO_ARENA)),
        Transform::from_xyz(MITAD_ANCHO_ARENA - GROSOR_BORDE * 0.5, 0.0, -9.0),
    ));

    commands.spawn((
        Jugador {
            radio: RADIO_JUGADOR,
            enfriamiento_golpe: 0.0,
        },
        Sprite::from_image(activos.load("sprite.png")),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    crear_hud(&mut commands);

    oleada.inicio_perimetro = azar.flotante();
    info!(
        "Arena Bevy · Tranche 2 · empieza la oleada {} con {} enemigos",
        oleada.numero, oleada.total
    );
}

fn crear_hud(commands: &mut Commands) {
    let tamano_hud = 28.0;
    let sombra = TextShadow {
        offset: Vec2::new(0.0, 2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.85),
    };

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(26.0), Val::Px(16.0)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|barra| {
            barra.spawn((
                Text::new("VIDA 100/100"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(0.50, 0.96, 0.88)),
                sombra,
                CampoHud::Vida,
            ));
            barra.spawn((
                Text::new("OLEADA 1 | ENEMIGOS 20"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(1.0, 0.82, 0.42)),
                sombra,
                CampoHud::Oleada,
            ));
            barra.spawn((
                Text::new("PUNTOS 000000"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(0.93, 0.95, 1.0)),
                sombra,
                CampoHud::Puntos,
            ));
        });

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            bottom: Val::Px(14.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|pie| {
            pie.spawn((
                Text::new("WASD/flechas: mover  |  raton: apuntar  |  clic o Espacio: disparar"),
                TextFont::from_font_size(18.0),
                TextColor(Color::srgb(0.64, 0.71, 0.83)),
                sombra,
            ));
        });

    // La pantalla de derrota es parte mínima del estado de partida; el menú,
    // reinicio y pausa completos llegarán en el tranche 3.
    commands
        .spawn((
            OverlayDerrota,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.012, 0.018, 0.038, 0.84)),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                Text::new("DERROTA"),
                TextFont::from_font_size(76.0),
                TextColor(Color::srgb(1.0, 0.36, 0.33)),
                sombra,
            ));
            overlay.spawn((
                Text::new("Oleada 1 | 0 puntos"),
                TextFont::from_font_size(30.0),
                TextColor(Color::srgb(0.92, 0.95, 1.0)),
                sombra,
                TextoDerrota,
            ));
        });
}

// ---------------------------------------------------------------------------
// Movimiento del jugador
// ---------------------------------------------------------------------------

fn mover_jugador(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    estado: Res<EstadoJuego>,
    mut jugador: Single<(&mut Transform, &mut Jugador, &mut Sprite)>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }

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
        jugador.0.translation += (dir * VELOCIDAD_JUGADOR * dt).extend(0.0);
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

// ---------------------------------------------------------------------------
// Apuntado y disparo
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn apuntar_y_disparar(
    tiempo: Res<Time>,
    teclas: Res<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    mut eventos_cursor: MessageReader<CursorMoved>,
    mut puntero: ResMut<Puntero>,
    mandos: Query<&Gamepad>,
    ventana: Single<&Window>,
    camara: Single<(&Camera, &GlobalTransform)>,
    mut jugador: Single<(&mut Transform, &mut Sprite), (With<Jugador>, Without<Enemigo>)>,
    enemigos: Query<&Transform, (With<Enemigo>, Without<Jugador>)>,
    mut cadencia: ResMut<CadenciaDisparo>,
    mut commands: Commands,
    estado: Res<EstadoJuego>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }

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
        Proyectil {
            velocidad: direccion * VELOCIDAD_PROYECTIL,
            radio: RADIO_PROYECTIL,
        },
        Sprite::from_color(Color::srgb(0.50, 0.95, 1.0), Vec2::new(5.0, 18.0)),
        Transform {
            translation: (posicion + direccion * DISTANCIA_BOCA).extend(3.0),
            rotation: Quat::from_rotation_z(-direccion.x.atan2(direccion.y)),
            ..default()
        },
    ));
}

fn mover_proyectiles(
    mut commands: Commands,
    tiempo: Res<Time>,
    estado: Res<EstadoJuego>,
    mut proyectiles: Query<(Entity, &Proyectil, &mut Transform)>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }
    let dt = tiempo.delta_secs();
    for (entidad, proyectil, mut tf) in &mut proyectiles {
        tf.translation += (proyectil.velocidad * dt).extend(0.0);
        let pos = tf.translation.truncate();
        if pos.x.abs() > MITAD_ANCHO_ARENA + 24.0 || pos.y.abs() > MITAD_ALTO_ARENA + 24.0 {
            commands.entity(entidad).despawn();
        }
    }
}

// ---------------------------------------------------------------------------
// Enemigos y oleadas
// ---------------------------------------------------------------------------

fn total_enemigos_oleada(numero: u32) -> u32 {
    ENEMIGOS_INICIALES
        .saturating_add(ENEMIGOS_EXTRA_POR_OLEADA.saturating_mul(numero.saturating_sub(1)))
}

/// Punto sobre el perímetro interior de la arena. `progreso` da la vuelta completa con 1.0.
fn posicion_en_perimetro(progreso: f32) -> Vec2 {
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

/// Velocidad de cada enemigo según la oleada, con una pequeña variación individual.
fn velocidad_enemigo(oleada: u32, azar: &mut Azar) -> f32 {
    let base = VELOCIDAD_BASE_ENEMIGO + VELOCIDAD_EXTRA_POR_OLEADA * oleada as f32;
    base * azar.rango(0.9, 1.1)
}

#[allow(clippy::too_many_arguments)]
fn gestionar_oleadas(
    mut commands: Commands,
    tiempo: Res<Time>,
    estado: Res<EstadoJuego>,
    mut oleada: ResMut<Oleada>,
    mut aparicion: ResMut<Aparicion>,
    mut puntaje: ResMut<Puntaje>,
    mut azar: ResMut<Azar>,
    jugador: Single<&Transform, With<Jugador>>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }

    // Si ya no queda nada por aparecer ni enemigos vivos, la oleada está limpia.
    if oleada.por_generar == 0 && oleada.vivos == 0 {
        let bonus = oleada.numero as u64 * BONUS_POR_OLEADA;
        puntaje.0 += bonus;
        info!(
            "Oleada {} superada: +{} puntos (total {})",
            oleada.numero, bonus, puntaje.0
        );
        oleada.numero = oleada.numero.saturating_add(1);
        oleada.total = total_enemigos_oleada(oleada.numero);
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
    if oleada.por_generar == 0 || oleada.vivos >= MAX_ENEMIGOS_ACTIVOS {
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
        Enemigo {
            velocidad: velocidad_enemigo(oleada.numero, &mut azar),
            radio: RADIO_ENEMIGO,
            dano: DANO_ENEMIGO,
        },
        Sprite::from_color(Color::srgb(0.95, 0.30, 0.34), Vec2::splat(TAMANO_ENEMIGO)),
        Transform {
            translation: posicion.extend(1.0),
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            ..default()
        },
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
fn mover_enemigos(
    tiempo: Res<Time>,
    estado: Res<EstadoJuego>,
    jugador: Single<&Transform, (With<Jugador>, Without<Enemigo>)>,
    mut enemigos: Query<(&mut Transform, &Enemigo), (Without<Jugador>, With<Enemigo>)>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }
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

// ---------------------------------------------------------------------------
// Colisiones círculo-círculo (física propia)
// ---------------------------------------------------------------------------

/// Distancia mínima entre el segmento `a`-`b` y el punto `p`.
fn distancia_segmento_a_punto(a: Vec2, b: Vec2, p: Vec2) -> f32 {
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
fn colisiones_proyectil_enemigo(
    mut commands: Commands,
    tiempo: Res<Time>,
    estado: Res<EstadoJuego>,
    proyectiles: Query<(Entity, &Proyectil, &Transform)>,
    enemigos: Query<(Entity, &Enemigo, &Transform)>,
    mut oleada: ResMut<Oleada>,
    mut puntaje: ResMut<Puntaje>,
) {
    if *estado != EstadoJuego::Jugando {
        return;
    }
    let dt = tiempo.delta_secs();
    let mut impactados = HashSet::new();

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
                commands.entity(entidad_enemigo).despawn();
                commands.entity(entidad_proyectil).despawn();
                break; // una bala solo impacta al primer enemigo que encuentra
            }
        }
    }

    if !impactados.is_empty() {
        let bajas = impactados.len() as u32;
        oleada.vivos = oleada.vivos.saturating_sub(bajas);
        puntaje.0 += u64::from(bajas) * PUNTOS_POR_BAJA;
    }
}

fn colisiones_enemigo_jugador(
    mut salud: ResMut<SaludJugador>,
    mut estado_juego: ResMut<EstadoJuego>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    mut jugador: Single<(&Transform, &mut Jugador)>,
    enemigos: Query<(&Transform, &Enemigo)>,
) {
    if *estado_juego != EstadoJuego::Jugando {
        return;
    }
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

    jugador.1.enfriamiento_golpe = ENFRIAMIENTO_GOLPE;
    salud.actual = (salud.actual - dano).max(0);
    info!("Impacto: vida {}/{}", salud.actual, salud.maxima);
    if salud.actual == 0 {
        *estado_juego = EstadoJuego::Derrota;
        info!("Derrota: oleada {}, puntaje {}", oleada.numero, puntaje.0);
    }
}

fn mostrar_derrota(
    estado: Res<EstadoJuego>,
    mut overlay: Single<&mut Node, With<OverlayDerrota>>,
    mut subtitulo: Query<&mut Text, With<TextoDerrota>>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
) {
    if *estado != EstadoJuego::Derrota {
        return;
    }
    if overlay.display != Display::Flex {
        overlay.display = Display::Flex;
    }
    let nuevo = format!("Oleada {} | {} puntos", oleada.numero, puntaje.0);
    if let Ok(mut texto) = subtitulo.single_mut()
        && texto.0 != nuevo
    {
        texto.0 = nuevo;
    }
}

// ---------------------------------------------------------------------------
// HUD y FPS
// ---------------------------------------------------------------------------

fn actualizar_hud(
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    mut campos: Query<(&mut Text, &CampoHud)>,
) {
    for (mut texto, campo) in &mut campos {
        let nuevo = match campo {
            CampoHud::Vida => format!("VIDA {:03}/{:03}", salud.actual, salud.maxima),
            CampoHud::Oleada => format!(
                "OLEADA {} | ENEMIGOS {}",
                oleada.numero,
                oleada.vivos + oleada.por_generar
            ),
            CampoHud::Puntos => format!("PUNTOS {:06}", puntaje.0),
        };
        if texto.0 != nuevo {
            texto.0 = nuevo;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn mostrar_fps(
    tiempo: Res<Time>,
    mut contador: ResMut<ContadorFps>,
    estado: Res<EstadoJuego>,
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    mut titulo_anterior: ResMut<UltimoTitulo>,
    mut ventana: Single<&mut Window>,
) {
    contador.tiempo += tiempo.delta_secs();
    contador.fotogramas += 1;
    if contador.tiempo >= INTERVALO_FPS {
        let fps = contador.fotogramas as f32 / contador.tiempo;
        contador.ultimo = fps;
        info!(
            "FPS: {fps:.1} | estado={} | oleada={} | enemigos={} | pico={} | vida={} | puntos={}",
            if *estado == EstadoJuego::Jugando {
                "jugando"
            } else {
                "derrota"
            },
            oleada.numero,
            oleada.vivos,
            oleada.pico_vivos,
            salud.actual,
            puntaje.0
        );
        contador.tiempo = 0.0;
        contador.fotogramas = 0;
    }

    // El título refleja el estado en cuanto cambia (útil para la evidencia
    // automática, que lee oleada y enemigos activos sin depender de OCR).
    let titulo = if *estado == EstadoJuego::Derrota {
        format!("Arena Bevy · Tranche 2 · DERROTA · {} puntos", puntaje.0)
    } else {
        format!(
            "Arena Bevy · Tranche 2 · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        )
    };
    if titulo_anterior.0 != titulo {
        titulo_anterior.0 = titulo.clone();
        ventana.title = titulo;
    }
}

// ---------------------------------------------------------------------------
// Pruebas unitarias de la lógica pura (sin ventana ni GPU)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn oleada_7_tiene_al_menos_100_enemigos() {
        assert_eq!(total_enemigos_oleada(1), 20);
        assert_eq!(total_enemigos_oleada(7), 110);
        assert!(total_enemigos_oleada(7) >= 100);
    }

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
        // Esquina superior derecha: se recorre primero todo el borde superior.
        let p = posicion_en_perimetro(ancho / perimetro);
        assert!((p.x - ancho * 0.5).abs() < 0.001);
        assert!((p.y - alto * 0.5).abs() < 0.001);
        // Punto medio del borde derecho.
        let p = posicion_en_perimetro((ancho + alto * 0.5) / perimetro);
        assert!((p.x - ancho * 0.5).abs() < 0.001);
        assert!(p.y.abs() < 0.001);
        // Punto medio del borde izquierdo, ya cerrando la vuelta.
        let p = posicion_en_perimetro((2.0 * ancho + alto * 1.5) / perimetro);
        assert!((p.x + ancho * 0.5).abs() < 0.001);
        assert!(p.y.abs() < 0.001);
    }

    #[test]
    fn segmento_detecta_impacto_en_el_recorrido() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(100.0, 0.0);
        // Un enemigo sobre la trayectoria a mitad del fotograma se detecta.
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(50.0, 10.0)) <= 15.0);
        // Fuera del radio no hay impacto.
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(50.0, 40.0)) > 15.0);
        // Detrás del origen tampoco.
        assert!(distancia_segmento_a_punto(a, b, Vec2::new(-30.0, 0.0)) > 15.0);
    }

    #[test]
    fn azar_es_determinista_y_queda_en_rango() {
        let mut a = Azar::default();
        let mut b = Azar::default();
        for _ in 0..1000 {
            let x = a.flotante();
            let y = b.flotante();
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
    }
}
