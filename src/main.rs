//! Arena Bevy — Tranche 6 · Arena 3D jugable
//!
//! Sobre el juego configurable y la escena 3D del tranche 5: arena 3D jugable
//! con oleadas, disparo y apuntado, colisiones, HUD, pausa, derrota y reintento.
//! Reutiliza los recursos de partida (vida, oleada, puntaje, récord) y la
//! configuración TOML del modo 2D. En Wasm se usan los valores por defecto
//! embebidos y el récord se queda en 0 (no hay sistema de archivos síncrono en
//! el navegador).
//!
//! La física sigue siendo propia (sin Rapier): distancias y segmentos en el
//! plano de juego, tanto en 2D como en 3D.

use std::collections::HashSet;
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::io;
use std::io::Write;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Component;
use std::path::{Path, PathBuf};

use bevy::audio::Volume;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button as BotonWidget};
use serde::Deserialize;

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

const VELOCIDAD_JUGADOR: f32 = 320.0; // píxeles por segundo
const RADIO_JUGADOR: f32 = 18.0; // hitbox circular, algo menor que el sprite de 64×64
const VIDA_MAXIMA: i32 = 100;
const ENFRIAMIENTO_GOLPE: f32 = 0.85; // segundos de invulnerabilidad tras un impacto
const INTERVALO_DISPARO: f32 = 0.10; // 10 disparos por segundo como máximo
const VELOCIDAD_PROYECTIL: f32 = 1100.0;
const RADIO_PROYECTIL: f32 = 5.0;
const DISTANCIA_BOCA: f32 = 30.0; // el proyectil nace delante del morro
const ZONA_MUERTA_MANDO: f32 = 0.2;

// ---------------------------------------------------------------------------
// Enemigos, oleadas, puntaje y partículas
// ---------------------------------------------------------------------------

const RADIO_ENEMIGO: f32 = 13.0;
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
const PARTICULAS_POR_BAJA: u32 = 7;
const DURACION_PARTICULA: f32 = 0.5;
const VARIACION_VELOCIDAD_DEFECTO: f32 = 0.10;

const INTERVALO_FPS: f32 = 1.0;

// Arena 3D: 30 px de la arena 2D equivalen a 1 unidad 3D.
const ESCALA_3D: f32 = 1.0 / 30.0;
const MITAD_ANCHO_3D: f32 = MITAD_ANCHO_ARENA * ESCALA_3D;
const MITAD_ALTO_3D: f32 = MITAD_ALTO_ARENA * ESCALA_3D;
const ALTURA_NAVE_3D: f32 = 0.35;
const ALTURA_ENEMIGO_3D: f32 = 0.42;
const ALTURA_PROYECTIL_3D: f32 = 0.62;
const ALTURA_PARTICULA_3D: f32 = 0.5;
const CAMARA_3D_POSICION: Vec3 = Vec3::new(0.0, 30.0, 28.0);
const CAMARA_3D_OBJETIVO: Vec3 = Vec3::new(0.0, 0.0, -0.4);

// ---------------------------------------------------------------------------
// Audio y guardado
// ---------------------------------------------------------------------------

const VOLUMEN_MUSICA: f32 = 0.18;
const VOLUMEN_DISPARO: f32 = 0.16;
const VOLUMEN_IMPACTO: f32 = 0.20;
const VERSION_GUARDADO: u32 = 1;
const GUARDADO_ESPERA: f32 = 0.3; // segundos de debounce antes de escribir el récord
const VERSION_CONFIG: u32 = 1;

// ---------------------------------------------------------------------------
// Configuración de partida (TOML en assets/datos/partidas.toml)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigPartida {
    version: u32,
    jugador: ConfigJugador,
    proyectil: ConfigProyectil,
    enemigos: ConfigEnemigos,
    oleadas: ConfigOleadas,
    sprites: ConfigSprites,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigJugador {
    vida: i32,
    velocidad: f32,
    radio: f32,
    intervalo_disparo: f32,
    velocidad_proyectil: f32,
    distancia_boca: f32,
    enfriamiento_golpe: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigProyectil {
    radio: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigEnemigos {
    radio: f32,
    dano: i32,
    puntos_por_baja: u64,
    bonus_por_oleada: u64,
    max_activos: u32,
    intervalo_aparicion: f32,
    pausa_entre_oleadas: f32,
    variacion_velocidad: f32,
    particulas_por_baja: u32,
    duracion_particula: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigOleadas {
    enemigos: Vec<u32>,
    velocidad: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigSprites {
    jugador: String,
    enemigo: String,
    proyectil: String,
    particula: String,
}

impl Default for ConfigPartida {
    fn default() -> Self {
        Self {
            version: VERSION_CONFIG,
            jugador: ConfigJugador {
                vida: VIDA_MAXIMA,
                velocidad: VELOCIDAD_JUGADOR,
                radio: RADIO_JUGADOR,
                intervalo_disparo: INTERVALO_DISPARO,
                velocidad_proyectil: VELOCIDAD_PROYECTIL,
                distancia_boca: DISTANCIA_BOCA,
                enfriamiento_golpe: ENFRIAMIENTO_GOLPE,
            },
            proyectil: ConfigProyectil {
                radio: RADIO_PROYECTIL,
            },
            enemigos: ConfigEnemigos {
                radio: RADIO_ENEMIGO,
                dano: DANO_ENEMIGO,
                puntos_por_baja: PUNTOS_POR_BAJA,
                bonus_por_oleada: BONUS_POR_OLEADA,
                max_activos: MAX_ENEMIGOS_ACTIVOS,
                intervalo_aparicion: CADENCIA_APARICION,
                pausa_entre_oleadas: PAUSA_ENTRE_OLEADAS,
                variacion_velocidad: VARIACION_VELOCIDAD_DEFECTO,
                particulas_por_baja: PARTICULAS_POR_BAJA,
                duracion_particula: DURACION_PARTICULA,
            },
            oleadas: ConfigOleadas {
                enemigos: (0..7)
                    .map(|i| ENEMIGOS_INICIALES + ENEMIGOS_EXTRA_POR_OLEADA * i)
                    .collect(),
                velocidad: (0..7)
                    .map(|i| VELOCIDAD_BASE_ENEMIGO + VELOCIDAD_EXTRA_POR_OLEADA * (i + 1) as f32)
                    .collect(),
            },
            sprites: ConfigSprites {
                jugador: "sprites/jugador.png".into(),
                enemigo: "sprites/enemigo.png".into(),
                proyectil: "sprites/proyectil.png".into(),
                particula: "sprites/particula.png".into(),
            },
        }
    }
}

fn directorio_assets() -> Option<PathBuf> {
    if let Some(ruta) = std::env::var_os("BEVY_ASSET_ROOT")
        && !ruta.is_empty()
    {
        return Some(PathBuf::from(ruta));
    }
    if let Some(ruta) = std::env::var_os("CARGO_MANIFEST_DIR")
        && !ruta.is_empty()
    {
        return Some(PathBuf::from(ruta).join("assets"));
    }
    let junto_al_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    if let Some(ruta) = junto_al_exe
        && ruta.is_dir()
    {
        return Some(ruta);
    }
    let durante_desarrollo = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if durante_desarrollo.is_dir() {
        return Some(durante_desarrollo);
    }
    None
}

fn ruta_configuracion() -> PathBuf {
    if let Some(ruta) = std::env::var_os("ARENA_BEVY_CONFIG_FILE")
        && !ruta.is_empty()
    {
        return PathBuf::from(ruta);
    }
    directorio_assets()
        .unwrap_or_else(|| PathBuf::from("assets"))
        .join("datos")
        .join("partidas.toml")
}

impl ConfigPartida {
    fn indice_oleada(numero: u32) -> usize {
        numero.saturating_sub(1) as usize
    }

    /// Cantidad total de enemigos de una oleada (1-based). Más allá de la lista
    /// configurada se extrapola con la diferencia entre las dos últimas entradas.
    fn total_enemigos_oleada(&self, numero: u32) -> u32 {
        let indice = Self::indice_oleada(numero.max(1));
        let valores = &self.oleadas.enemigos;
        if let Some(valor) = valores.get(indice) {
            return *valor;
        }
        let n = valores.len();
        let ultimo = *valores.last().unwrap_or(&1);
        let delta = if n >= 2 {
            ultimo.saturating_sub(valores[n - 2])
        } else {
            0
        };
        let pasos = indice.saturating_sub(n.saturating_sub(1)) as u64;
        (u64::from(ultimo) + u64::from(delta) * pasos).min(u64::from(u32::MAX)) as u32
    }

    fn velocidad_base_oleada(&self, numero: u32) -> f32 {
        let indice = Self::indice_oleada(numero.max(1));
        let valores = &self.oleadas.velocidad;
        if let Some(valor) = valores.get(indice) {
            return *valor;
        }
        let n = valores.len();
        let ultimo = *valores.last().unwrap_or(&1.0);
        let delta = if n >= 2 { ultimo - valores[n - 2] } else { 0.0 };
        let pasos = indice.saturating_sub(n.saturating_sub(1)) as f32;
        (ultimo + delta * pasos).max(1.0)
    }

    fn velocidad_enemigo(&self, oleada: u32, azar: &mut Azar) -> f32 {
        let base = self.velocidad_base_oleada(oleada);
        let variacion = self.enemigos.variacion_velocidad;
        base * (1.0 + azar.rango(-variacion, variacion))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn validar(&self, raiz_assets: Option<&Path>) -> Vec<String> {
        let mut errores = Vec::new();
        if self.version != VERSION_CONFIG {
            errores.push(format!(
                "version {} no soportada (se espera {VERSION_CONFIG})",
                self.version
            ));
        }
        let j = &self.jugador;
        if !(1..=100_000).contains(&j.vida) {
            errores.push("jugador.vida debe estar entre 1 y 100000".into());
        }
        if !(1.0..=5000.0).contains(&j.velocidad) {
            errores.push("jugador.velocidad debe estar entre 1 y 5000".into());
        }
        if !(1.0..=200.0).contains(&j.radio) {
            errores.push("jugador.radio debe estar entre 1 y 200".into());
        }
        if !(0.01..=10.0).contains(&j.intervalo_disparo) {
            errores.push("jugador.intervalo_disparo debe estar entre 0.01 y 10".into());
        }
        if !(10.0..=10_000.0).contains(&j.velocidad_proyectil) {
            errores.push("jugador.velocidad_proyectil debe estar entre 10 y 10000".into());
        }
        if !(0.0..=500.0).contains(&j.distancia_boca) {
            errores.push("jugador.distancia_boca debe estar entre 0 y 500".into());
        }
        if !(0.0..=30.0).contains(&j.enfriamiento_golpe) {
            errores.push("jugador.enfriamiento_golpe debe estar entre 0 y 30".into());
        }
        if !(0.5..=100.0).contains(&self.proyectil.radio) {
            errores.push("proyectil.radio debe estar entre 0.5 y 100".into());
        }
        let e = &self.enemigos;
        if !(1.0..=200.0).contains(&e.radio) {
            errores.push("enemigos.radio debe estar entre 1 y 200".into());
        }
        if !(0..=1_000_000).contains(&e.dano) {
            errores.push("enemigos.dano debe estar entre 0 y 1000000".into());
        }
        if e.puntos_por_baja > 1_000_000 || e.bonus_por_oleada > 10_000_000 {
            errores.push("enemigos.puntos_por_baja/bonus_por_oleada son demasiado grandes".into());
        }
        if !(1..=2000).contains(&e.max_activos) {
            errores.push("enemigos.max_activos debe estar entre 1 y 2000".into());
        }
        if !(0.005..=10.0).contains(&e.intervalo_aparicion) {
            errores.push("enemigos.intervalo_aparicion debe estar entre 0.005 y 10".into());
        }
        if !(0.0..=30.0).contains(&e.pausa_entre_oleadas) {
            errores.push("enemigos.pausa_entre_oleadas debe estar entre 0 y 30".into());
        }
        if !(0.0..=1.0).contains(&e.variacion_velocidad) {
            errores.push("enemigos.variacion_velocidad debe estar entre 0 y 1".into());
        }
        if e.particulas_por_baja > 100 {
            errores.push("enemigos.particulas_por_baja debe estar entre 0 y 100".into());
        }
        if !(0.05..=10.0).contains(&e.duracion_particula) {
            errores.push("enemigos.duracion_particula debe estar entre 0.05 y 10".into());
        }
        let o = &self.oleadas;
        if o.enemigos.is_empty() || o.enemigos.len() > 100 {
            errores.push("oleadas.enemigos debe tener entre 1 y 100 entradas".into());
        }
        if o.enemigos.len() != o.velocidad.len() {
            errores
                .push("oleadas.enemigos y oleadas.velocidad deben tener la misma longitud".into());
        }
        if o.enemigos.iter().any(|&n| !(1..=2000).contains(&n)) {
            errores.push("cada oleada debe tener entre 1 y 2000 enemigos".into());
        }
        if o.velocidad.iter().any(|&v| !(1.0..=5000.0).contains(&v)) {
            errores.push("cada velocidad de oleada debe estar entre 1 y 5000".into());
        }
        for (nombre, ruta) in [
            ("jugador", &self.sprites.jugador),
            ("enemigo", &self.sprites.enemigo),
            ("proyectil", &self.sprites.proyectil),
            ("particula", &self.sprites.particula),
        ] {
            let path = Path::new(ruta);
            let relativa_segura = !ruta.trim().is_empty()
                && !path.is_absolute()
                && path.components().all(|c| matches!(c, Component::Normal(_)));
            if !relativa_segura {
                errores.push(format!(
                    "sprites.{nombre} debe ser una ruta relativa dentro de assets sin '..'"
                ));
            } else if let Some(raiz) = raiz_assets
                && !raiz.join(path).is_file()
            {
                errores.push(format!("sprites.{nombre}: no existe assets/{ruta}"));
            }
        }
        errores
    }
}

/// Configuración cargada al arrancar, con la ruta usada y un aviso legible si
/// hubo que recurrir a los valores por defecto.
#[derive(Resource)]
struct ConfigJuego {
    datos: ConfigPartida,
    ruta: PathBuf,
    aviso: Option<String>,
}

impl Default for ConfigJuego {
    fn default() -> Self {
        Self::cargar(ruta_configuracion())
    }
}

impl ConfigJuego {
    fn cargar(ruta: PathBuf) -> Self {
        // En el navegador no hay sistema de archivos síncrono: se usan los
        // valores por defecto embebidos, que coinciden con el TOML por defecto.
        #[cfg(target_arch = "wasm32")]
        {
            let _ = &ruta;
            return Self {
                datos: ConfigPartida::default(),
                ruta,
                aviso: None,
            };
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let raiz_assets = directorio_assets();
            let respaldo = |ruta: PathBuf, aviso: String| Self {
                datos: ConfigPartida::default(),
                ruta,
                aviso: Some(aviso),
            };
            let texto = match fs::read_to_string(&ruta) {
                Ok(texto) => texto,
                Err(e) => {
                    return respaldo(
                        ruta,
                        format!(
                            "No se pudo leer la configuracion ({e}); se usan los valores por defecto."
                        ),
                    );
                }
            };
            let datos = match toml::from_str::<ConfigPartida>(&texto) {
                Ok(datos) => datos,
                Err(e) => {
                    return respaldo(
                        ruta,
                        format!(
                            "Configuracion TOML invalida ({e}); se usan los valores por defecto."
                        ),
                    );
                }
            };
            let errores = datos.validar(raiz_assets.as_deref());
            if let Some(primero) = errores.first() {
                return respaldo(
                    ruta,
                    format!(
                        "Configuracion invalida ({}); se usan los valores por defecto.",
                        primero
                    ),
                );
            }
            Self {
                datos,
                ruta,
                aviso: None,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Estados, componentes y recursos
// ---------------------------------------------------------------------------

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum EstadoJuego {
    #[default]
    Menu,
    Jugando,
    Derrota,
    Escena3d,
    Derrota3d,
}

/// La pausa es un subestado de `Jugando`: no dispara `OnEnter(Jugando)` y por
/// tanto no reinicia la partida ni destruye las entidades.
#[derive(Resource, Default)]
struct Pausa {
    activa: bool,
}

#[derive(Component)]
struct EntidadJuego;

#[derive(Component)]
struct EntidadEscena3d;

#[derive(Component)]
struct Nave3D;

#[derive(Component)]
struct Camara2dJuego;

#[derive(Component)]
struct Camara3dJuego;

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

#[derive(Component)]
struct Particula {
    velocidad: Vec2,
    vida: f32,
    duracion: f32,
}

#[derive(Component, Clone, Copy)]
enum Pantalla {
    Hud,
    Pista,
    Menu,
    Pausa,
    Derrota,
}

#[derive(Component, Clone, Copy)]
enum CampoTexto {
    Vida,
    Oleada,
    Puntos,
    RecordMenu,
    AvisoMenu,
    Derrota,
    NuevoRecord,
    Pausa,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum AccionBoton {
    Jugar,
    Escena3d,
    Reanudar,
    VolverAlMenu,
    Reintentar,
}

impl AccionBoton {
    fn es_primaria(self) -> bool {
        matches!(
            self,
            AccionBoton::Jugar | AccionBoton::Reanudar | AccionBoton::Reintentar
        )
    }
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

impl SaludJugador {
    fn nueva(vida: i32) -> Self {
        Self {
            actual: vida,
            maxima: vida,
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
        let total = ConfigPartida::default().total_enemigos_oleada(1);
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

impl Oleada {
    fn nueva(config: &ConfigPartida, azar: &mut Azar) -> Self {
        let total = config.total_enemigos_oleada(1);
        Self {
            numero: 1,
            total,
            por_generar: total,
            vivos: 0,
            pico_vivos: 0,
            inicio_perimetro: azar.flotante(),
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

impl Aparicion {
    fn nueva(enemigos: &ConfigEnemigos) -> Self {
        Self {
            pausa: Timer::from_seconds(enemigos.pausa_entre_oleadas, TimerMode::Once),
            cadencia: Timer::from_seconds(enemigos.intervalo_aparicion, TimerMode::Repeating),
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

impl CadenciaDisparo {
    fn nueva(intervalo: f32) -> Self {
        Self(Timer::from_seconds(intervalo, TimerMode::Repeating))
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

#[derive(Resource)]
struct RecursosAudio {
    disparo: Handle<AudioSource>,
    impacto: Handle<AudioSource>,
}

#[derive(Resource)]
struct SpritesJuego {
    jugador: Handle<Image>,
    enemigo: Handle<Image>,
    proyectil: Handle<Image>,
    particula: Handle<Image>,
}

#[derive(Resource)]
struct RecursosArena3d {
    cubo: Handle<Mesh>,
    esfera_proyectil: Handle<Mesh>,
    esfera_particula: Handle<Mesh>,
    material_enemigo: Handle<StandardMaterial>,
    material_proyectil: Handle<StandardMaterial>,
    material_particula: Handle<StandardMaterial>,
}

// ---------------------------------------------------------------------------
// Récord: dato plano versionado, escritura atómica con respaldo y carga defensiva
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
enum ErrorGuardado {
    NoExiste,
    Corrupto(String),
    VersionNueva(u32),
    Io(String),
}

#[derive(Resource)]
struct Record {
    maximo: u64,
    ruta: PathBuf,
    aviso: Option<String>,
    permite_guardar: bool,
    pendiente: bool,
    espera: f32,
    nuevo_en_partida: bool,
}

impl Default for Record {
    fn default() -> Self {
        Self::cargar(ruta_record())
    }
}

fn ruta_record() -> PathBuf {
    if let Some(ruta) = std::env::var_os("ARENA_BEVY_RECORD_FILE")
        && !ruta.is_empty()
    {
        return PathBuf::from(ruta);
    }
    if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA"))
        && !base.is_empty()
    {
        return PathBuf::from(base).join("ArenaBevy").join("record.json");
    }
    PathBuf::from("arena_bevy_record.json")
}

fn ruta_con_sufijo(ruta: &Path, sufijo: &str) -> PathBuf {
    let mut nombre = ruta.as_os_str().to_os_string();
    nombre.push(sufijo);
    PathBuf::from(nombre)
}

/// Extrae un entero de un objeto JSON plano con claves `"version"` y `"record"`.
/// No es un parser JSON general: el formato es nuestro y solo contiene dos enteros.
#[cfg(not(target_arch = "wasm32"))]
fn extraer_entero_json(texto: &str, clave: &str) -> Option<i64> {
    let patron = format!("\"{clave}\"");
    let pos = texto.find(&patron)? + patron.len();
    let resto = texto[pos..].trim_start().strip_prefix(':')?.trim_start();
    let fin = resto
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(resto.len());
    if fin == 0 {
        return None;
    }
    resto[..fin].parse::<i64>().ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn leer_guardado(ruta: &Path) -> Result<u64, ErrorGuardado> {
    let texto = match fs::read_to_string(ruta) {
        Ok(texto) => texto,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ErrorGuardado::NoExiste),
        Err(e) => return Err(ErrorGuardado::Io(e.to_string())),
    };
    let texto = texto.trim();
    if !(texto.starts_with('{') && texto.ends_with('}')) {
        return Err(ErrorGuardado::Corrupto("no es un objeto JSON".into()));
    }
    let version = extraer_entero_json(texto, "version")
        .ok_or_else(|| ErrorGuardado::Corrupto("falta version".into()))?;
    if version < 1 {
        return Err(ErrorGuardado::Corrupto("version invalida".into()));
    }
    if version > VERSION_GUARDADO as i64 {
        return Err(ErrorGuardado::VersionNueva(version as u32));
    }
    let record = extraer_entero_json(texto, "record")
        .ok_or_else(|| ErrorGuardado::Corrupto("falta record".into()))?;
    if record < 0 {
        return Err(ErrorGuardado::Corrupto("record negativo".into()));
    }
    Ok(record as u64)
}

/// Escribe el récord de forma atómica: `.tmp` con fsync, se conserva el archivo
/// anterior como `.bak` y se renombra el temporal al destino. El loader prueba
/// primero el destino y, si falla, el respaldo.
fn escribir_guardado(ruta: &Path, record: u64) -> Result<(), String> {
    if let Some(padre) = ruta.parent()
        && !padre.as_os_str().is_empty()
    {
        fs::create_dir_all(padre).map_err(|e| format!("crear carpeta: {e}"))?;
    }
    let tmp = ruta_con_sufijo(ruta, ".tmp");
    let bak = ruta_con_sufijo(ruta, ".bak");
    let contenido = format!("{{\"version\":{VERSION_GUARDADO},\"record\":{record}}}\n");
    {
        let mut archivo = fs::File::create(&tmp).map_err(|e| format!("crear temporal: {e}"))?;
        archivo
            .write_all(contenido.as_bytes())
            .map_err(|e| format!("escribir temporal: {e}"))?;
        archivo
            .sync_all()
            .map_err(|e| format!("sincronizar temporal: {e}"))?;
    }
    let existia = ruta.exists();
    if existia {
        if bak.exists() {
            let _ = fs::remove_file(&bak);
        }
        if let Err(e) = fs::rename(ruta, &bak) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("respaldar anterior: {e}"));
        }
    }
    match fs::rename(&tmp, ruta) {
        Ok(()) => Ok(()),
        Err(e) => {
            if existia {
                let _ = fs::rename(&bak, ruta);
            }
            let _ = fs::remove_file(&tmp);
            Err(format!("reemplazar guardado: {e}"))
        }
    }
}

impl Record {
    fn cargar(ruta: PathBuf) -> Self {
        // En Wasm no se lee ni se persiste el récord: el menú lo muestra en 0.
        #[cfg(target_arch = "wasm32")]
        {
            let _ = &ruta;
            return Self {
                maximo: 0,
                ruta,
                aviso: None,
                permite_guardar: false,
                pendiente: false,
                espera: 0.0,
                nuevo_en_partida: false,
            };
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bak = ruta_con_sufijo(&ruta, ".bak");
            let mut record = Self {
                maximo: 0,
                ruta,
                aviso: None,
                permite_guardar: true,
                pendiente: false,
                espera: 0.0,
                nuevo_en_partida: false,
            };
            let resultado_principal = leer_guardado(&record.ruta);
            match resultado_principal {
                Ok(maximo) => record.maximo = maximo,
                Err(ErrorGuardado::NoExiste) => {}
                Err(ErrorGuardado::VersionNueva(version)) => {
                    record.permite_guardar = false;
                    record.aviso = Some(format!(
                        "El record guardado es de la version {version}; no se sobrescribe."
                    ));
                }
                Err(ErrorGuardado::Corrupto(_)) | Err(ErrorGuardado::Io(_)) => {
                    // Principal ilegible: se intenta el respaldo antes de dar el récord por perdido.
                    match leer_guardado(&bak) {
                        Ok(maximo) => {
                            record.maximo = maximo;
                            record.aviso = Some("Se recupero el record desde el respaldo.".into());
                        }
                        Err(ErrorGuardado::VersionNueva(version)) => {
                            record.permite_guardar = false;
                            record.aviso = Some(format!(
                                "El respaldo es de la version {version}; no se sobrescribe."
                            ));
                        }
                        Err(ErrorGuardado::NoExiste) => {
                            record.aviso = Some(
                                "El archivo de record estaba danado; se empieza de cero.".into(),
                            );
                        }
                        Err(ErrorGuardado::Corrupto(_)) | Err(ErrorGuardado::Io(_)) => {
                            record.aviso = Some(
                                "El record y su respaldo no se pudieron leer; se empieza de cero."
                                    .into(),
                            );
                        }
                    }
                }
            }
            record
        }
    }

    fn anotar(&mut self, puntos: u64) {
        if self.permite_guardar && puntos > self.maximo {
            self.maximo = puntos;
            self.nuevo_en_partida = true;
            self.pendiente = true;
            self.espera = GUARDADO_ESPERA;
        }
    }

    fn escribir_pendiente(&mut self) {
        if !self.pendiente {
            return;
        }
        self.pendiente = false;
        if !self.permite_guardar {
            return;
        }
        match escribir_guardado(&self.ruta, self.maximo) {
            Ok(()) => {
                self.aviso = None;
                info!(
                    "Record guardado: {} en {}",
                    self.maximo,
                    self.ruta.display()
                );
            }
            Err(e) => {
                self.aviso = Some("No se pudo guardar el record.".into());
                error!("No se pudo guardar el record: {e}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Arranque
// ---------------------------------------------------------------------------

// En el navegador no hay archivos .meta junto a los assets; sondearlos deja
// 404 en la consola. En Windows se mantiene la comprobación por defecto.
#[cfg(target_arch = "wasm32")]
fn plugin_assets() -> AssetPlugin {
    AssetPlugin {
        meta_check: bevy::asset::AssetMetaCheck::Never,
        ..default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn plugin_assets() -> AssetPlugin {
    AssetPlugin::default()
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.028, 0.036, 0.065)))
        .init_resource::<ContadorFps>()
        .init_resource::<UltimoTitulo>()
        .init_resource::<Puntero>()
        .init_resource::<Pausa>()
        .init_resource::<ConfigJuego>()
        .init_resource::<Record>()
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
                        title: "Arena Bevy · Tranche 6".into(),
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

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum FaseUpdate {
    Entrada,
    Simulacion,
    Presentacion,
}

fn partida_sin_pausa(pausa: Res<Pausa>) -> bool {
    !pausa.activa
}

fn iniciar(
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
        Transform::from_translation(CAMARA_3D_POSICION).looking_at(CAMARA_3D_OBJETIVO, Vec3::Y),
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
        "Arena Bevy · Tranche 6 · menu listo | record {} | archivo {}",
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

fn cargar_audio(commands: &mut Commands, activos: &AssetServer) {
    let musica = activos.load("audio/musica.ogg");
    let disparo = activos.load("audio/disparo.ogg");
    let impacto = activos.load("audio/impacto.ogg");
    commands.insert_resource(RecursosAudio { disparo, impacto });
    commands.spawn((
        AudioPlayer::new(musica),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(VOLUMEN_MUSICA)),
    ));
    info!(
        "Audio: musica en bucle (volumen {VOLUMEN_MUSICA}) y SFX de disparo e impacto preparados"
    );
}

macro_rules! boton_ui {
    ($padre:expr, $texto:expr, $accion:expr) => {{
        $padre
            .spawn((
                BotonWidget,
                ActivateOnPress,
                Hovered::default(),
                $accion,
                Node {
                    width: Val::Px(330.0),
                    height: Val::Px(60.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::px(12.0, 12.0, 12.0, 12.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.16, 0.27)),
            ))
            .with_children(|boton| {
                boton.spawn((
                    Text::new($texto),
                    TextFont::from_font_size(28.0),
                    TextColor(Color::srgb(0.95, 0.97, 1.0)),
                ));
            });
    }};
}

fn crear_interfaz(commands: &mut Commands) {
    let sombra = TextShadow {
        offset: Vec2::new(0.0, 2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.85),
    };
    let tamano_hud = 28.0;

    // --- HUD de partida (vida, oleada con enemigos restantes, puntos) ---
    commands
        .spawn((
            Pantalla::Hud,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(26.0), Val::Px(16.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|barra| {
            barra.spawn((
                Text::new("VIDA 100/100"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(0.50, 0.96, 0.88)),
                sombra,
                CampoTexto::Vida,
            ));
            barra.spawn((
                Text::new("OLEADA 1 | ENEMIGOS 20"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(1.0, 0.82, 0.42)),
                sombra,
                CampoTexto::Oleada,
            ));
            barra.spawn((
                Text::new("PUNTOS 000000"),
                TextFont::from_font_size(tamano_hud),
                TextColor(Color::srgb(0.93, 0.95, 1.0)),
                sombra,
                CampoTexto::Puntos,
            ));
        });

    commands
        .spawn((
            Pantalla::Pista,
            Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            bottom: Val::Px(14.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
            },
        ))
        .with_children(|pie| {
            pie.spawn((
                Text::new("WASD/flechas: mover  |  raton: apuntar  |  clic o Espacio: disparar  |  Esc/P: pausa"),
                TextFont::from_font_size(17.0),
                TextColor(Color::srgb(0.64, 0.71, 0.83)),
                sombra,
            ));
        });

    // --- Menú principal ---
    commands
        .spawn((
            Pantalla::Menu,
            Node {
                display: Display::Flex,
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
            BackgroundColor(Color::srgb(0.012, 0.018, 0.040)),
        ))
        .with_children(|menu| {
            menu.spawn((
                Text::new("ARENA BEVY"),
                TextFont::from_font_size(78.0),
                TextColor(Color::srgb(1.0, 0.82, 0.42)),
                sombra,
            ));
            menu.spawn((
                Text::new("Tranche 6 - Arena 2D + arena 3D"),
                TextFont::from_font_size(24.0),
                TextColor(Color::srgb(0.60, 0.78, 0.93)),
                sombra,
            ));
            menu.spawn((
                Text::new("RECORD: 0"),
                TextFont::from_font_size(30.0),
                TextColor(Color::srgb(0.50, 0.96, 0.88)),
                sombra,
                CampoTexto::RecordMenu,
            ));
            boton_ui!(menu, "JUGAR", AccionBoton::Jugar);
            boton_ui!(menu, "ARENA 3D", AccionBoton::Escena3d);
            menu.spawn((
                Text::new(""),
                TextFont::from_font_size(19.0),
                TextColor(Color::srgb(1.0, 0.70, 0.32)),
                sombra,
                CampoTexto::AvisoMenu,
            ));
            menu.spawn((
                Text::new("WASD/flechas: mover  |  raton: apuntar  |  clic izq. o Espacio: disparar\nElige JUGAR (2D) o ARENA 3D: elimina oleadas y consigue la mayor puntuacion\nEsc/P: pausa  |  Mando: stick izquierdo/derecho, Sur o Start"),
                TextFont::from_font_size(19.0),
                TextColor(Color::srgb(0.72, 0.79, 0.90)),
                sombra,
            ));
            menu.spawn((
                Text::new("Enter / Espacio: jugar 2D  |  3: arena 3D"),
                TextFont::from_font_size(21.0),
                TextColor(Color::srgb(0.95, 0.97, 1.0)),
                sombra,
            ));
        });

    // --- Pausa ---
    commands
        .spawn((
            Pantalla::Pausa,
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
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.010, 0.015, 0.035, 0.80)),
        ))
        .with_children(|pausa| {
            pausa.spawn((
                Text::new("PAUSA"),
                TextFont::from_font_size(76.0),
                TextColor(Color::srgb(0.50, 0.96, 0.88)),
                sombra,
            ));
            pausa.spawn((
                Text::new("Oleada 1 | Puntos 0 | Record 0"),
                TextFont::from_font_size(28.0),
                TextColor(Color::srgb(0.93, 0.95, 1.0)),
                sombra,
                CampoTexto::Pausa,
            ));
            boton_ui!(pausa, "REANUDAR", AccionBoton::Reanudar);
            boton_ui!(pausa, "VOLVER AL MENU", AccionBoton::VolverAlMenu);
            pausa.spawn((
                Text::new("Esc / P: reanudar  |  M: volver al menu"),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.72, 0.79, 0.90)),
                sombra,
            ));
        });

    // --- Derrota ---
    commands
        .spawn((
            Pantalla::Derrota,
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
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.020, 0.010, 0.018, 0.86)),
        ))
        .with_children(|derrota| {
            derrota.spawn((
                Text::new("DERROTA"),
                TextFont::from_font_size(76.0),
                TextColor(Color::srgb(1.0, 0.36, 0.33)),
                sombra,
            ));
            derrota.spawn((
                Text::new("Oleada 1 | Puntos 0 | Record 0"),
                TextFont::from_font_size(28.0),
                TextColor(Color::srgb(0.93, 0.95, 1.0)),
                sombra,
                CampoTexto::Derrota,
            ));
            derrota.spawn((
                Text::new(""),
                TextFont::from_font_size(32.0),
                TextColor(Color::srgb(1.0, 0.82, 0.42)),
                sombra,
                CampoTexto::NuevoRecord,
            ));
            boton_ui!(derrota, "REINTENTAR", AccionBoton::Reintentar);
            boton_ui!(derrota, "VOLVER AL MENU", AccionBoton::VolverAlMenu);
            derrota.spawn((
                Text::new("R / Enter: reintentar"),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.72, 0.79, 0.90)),
                sombra,
            ));
        });
}

// ---------------------------------------------------------------------------
// Transiciones de partida
// ---------------------------------------------------------------------------

#[allow(clippy::type_complexity)]
fn limpiar_partida(
    mut commands: Commands,
    entidades: Query<Entity, Or<(With<EntidadJuego>, With<EntidadEscena3d>)>>,
) {
    for entidad in &entidades {
        commands.entity(entidad).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
fn iniciar_partida(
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

// ---------------------------------------------------------------------------
// Entrada: teclado, mando y botones UI
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Escena 3D mínima: cámara, modelo, luces y movimiento
// ---------------------------------------------------------------------------

#[allow(clippy::type_complexity)]
fn activar_camara_2d(
    mut commands: Commands,
    mut camaras_2d: Query<(Entity, &mut Camera), (With<Camara2dJuego>, Without<Camara3dJuego>)>,
    mut camaras_3d: Query<(Entity, &mut Camera), (With<Camara3dJuego>, Without<Camara2dJuego>)>,
) {
    for (entidad, mut camara) in &mut camaras_2d {
        camara.is_active = true;
        commands.entity(entidad).insert(IsDefaultUiCamera);
    }
    for (entidad, mut camara) in &mut camaras_3d {
        camara.is_active = false;
        commands.entity(entidad).remove::<IsDefaultUiCamera>();
    }
}

#[allow(clippy::type_complexity)]
fn activar_camara_3d(
    mut commands: Commands,
    mut camaras_2d: Query<(Entity, &mut Camera), (With<Camara2dJuego>, Without<Camara3dJuego>)>,
    mut camaras_3d: Query<(Entity, &mut Camera), (With<Camara3dJuego>, Without<Camara2dJuego>)>,
) {
    for (entidad, mut camara) in &mut camaras_3d {
        camara.is_active = true;
        commands.entity(entidad).insert(IsDefaultUiCamera);
    }
    for (entidad, mut camara) in &mut camaras_2d {
        camara.is_active = false;
        commands.entity(entidad).remove::<IsDefaultUiCamera>();
    }
}

#[allow(clippy::too_many_arguments)]
fn iniciar_arena_3d(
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

fn rotacion_hacia_3d(direccion: Vec3) -> Quat {
    if let Some(dir) = direccion.try_normalize() {
        // El morro de la nave apunta a -Z; se gira sobre Y para mirar a `dir`.
        Quat::from_rotation_y((-dir.x).atan2(-dir.z))
    } else {
        Quat::IDENTITY
    }
}

/// Pasa un punto del plano de la arena 2D (píxeles) al plano XZ de la arena 3D.
fn posicion_3d_desde_2d(punto: Vec2) -> Vec3 {
    Vec3::new(punto.x * ESCALA_3D, ALTURA_ENEMIGO_3D, -punto.y * ESCALA_3D)
}

fn mover_nave_3d(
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
fn apuntar_y_disparar_3d(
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

fn mover_proyectiles_3d(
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
fn mover_enemigos_3d(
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

fn crear_particulas_3d(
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

fn animar_particulas_3d(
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
fn gestionar_oleadas_3d(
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
fn colisiones_proyectil_enemigo_3d(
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
fn colisiones_enemigo_jugador_3d(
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

fn controlar_entrada(
    teclas: Res<ButtonInput<KeyCode>>,
    mandos: Query<&Gamepad>,
    estado: Res<State<EstadoJuego>>,
    mut pausa: ResMut<Pausa>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
) {
    let mando_confirmar = mandos
        .iter()
        .any(|m| m.just_pressed(GamepadButton::Start) || m.just_pressed(GamepadButton::South));
    let mando_start = mandos.iter().any(|m| m.just_pressed(GamepadButton::Start));

    match estado.get() {
        EstadoJuego::Menu => {
            if teclas.just_pressed(KeyCode::Digit3) || teclas.just_pressed(KeyCode::Numpad3) {
                siguiente.set(EstadoJuego::Escena3d);
            } else if teclas.just_pressed(KeyCode::Enter)
                || teclas.just_pressed(KeyCode::NumpadEnter)
                || teclas.just_pressed(KeyCode::Space)
                || mando_confirmar
            {
                siguiente.set(EstadoJuego::Jugando);
            }
        }
        EstadoJuego::Jugando => {
            let estaba_pausada = pausa.activa;
            if teclas.just_pressed(KeyCode::Escape)
                || teclas.just_pressed(KeyCode::KeyP)
                || mando_start
            {
                pausa.activa = !pausa.activa;
            } else if estaba_pausada && teclas.just_pressed(KeyCode::KeyM) {
                siguiente.set(EstadoJuego::Menu);
            }
        }
        EstadoJuego::Derrota => {
            // No se acepta Espacio aquí: si el jugador venía manteniéndolo para
            // disparar, no debe reiniciarse la partida sin querer.
            if teclas.just_pressed(KeyCode::KeyR)
                || teclas.just_pressed(KeyCode::Enter)
                || teclas.just_pressed(KeyCode::NumpadEnter)
                || mando_confirmar
            {
                siguiente.set(EstadoJuego::Jugando);
            }
        }
        EstadoJuego::Escena3d => {
            let estaba_pausada = pausa.activa;
            if teclas.just_pressed(KeyCode::Escape)
                || teclas.just_pressed(KeyCode::KeyP)
                || mando_start
            {
                pausa.activa = !pausa.activa;
            } else if estaba_pausada && teclas.just_pressed(KeyCode::KeyM) {
                siguiente.set(EstadoJuego::Menu);
            }
        }
        EstadoJuego::Derrota3d => {
            if teclas.just_pressed(KeyCode::KeyR)
                || teclas.just_pressed(KeyCode::Enter)
                || teclas.just_pressed(KeyCode::NumpadEnter)
                || mando_confirmar
            {
                siguiente.set(EstadoJuego::Escena3d);
            }
        }
    }
}

/// Observador de los botones UI (widget `bevy::ui_widgets::Button`).
fn al_activar_boton(
    evento: On<Activate>,
    botones: Query<&AccionBoton>,
    estado: Res<State<EstadoJuego>>,
    mut siguiente: ResMut<NextState<EstadoJuego>>,
    mut pausa: ResMut<Pausa>,
) {
    let Ok(accion) = botones.get(evento.entity) else {
        return;
    };
    match (*estado.get(), *accion) {
        (EstadoJuego::Menu, AccionBoton::Jugar) => siguiente.set(EstadoJuego::Jugando),
        (EstadoJuego::Menu, AccionBoton::Escena3d) => siguiente.set(EstadoJuego::Escena3d),
        (EstadoJuego::Jugando, AccionBoton::Reanudar) if pausa.activa => {
            pausa.activa = false;
        }
        (EstadoJuego::Jugando, AccionBoton::VolverAlMenu) if pausa.activa => {
            siguiente.set(EstadoJuego::Menu);
        }
        (EstadoJuego::Escena3d, AccionBoton::Reanudar) if pausa.activa => {
            pausa.activa = false;
        }
        (EstadoJuego::Escena3d, AccionBoton::VolverAlMenu) if pausa.activa => {
            siguiente.set(EstadoJuego::Menu);
        }
        (EstadoJuego::Derrota, AccionBoton::Reintentar) => siguiente.set(EstadoJuego::Jugando),
        (EstadoJuego::Derrota, AccionBoton::VolverAlMenu) => siguiente.set(EstadoJuego::Menu),
        (EstadoJuego::Derrota3d, AccionBoton::Reintentar) => {
            siguiente.set(EstadoJuego::Escena3d);
        }
        (EstadoJuego::Derrota3d, AccionBoton::VolverAlMenu) => {
            siguiente.set(EstadoJuego::Menu);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Movimiento del jugador
// ---------------------------------------------------------------------------

fn mover_jugador(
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

fn mover_proyectiles(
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

// ---------------------------------------------------------------------------
// Enemigos, oleadas y partículas
// ---------------------------------------------------------------------------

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

#[allow(clippy::too_many_arguments)]
fn gestionar_oleadas(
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
fn mover_enemigos(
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

fn crear_particulas(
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

fn animar_particulas(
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
#[allow(clippy::too_many_arguments)]
fn colisiones_proyectil_enemigo(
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
fn colisiones_enemigo_jugador(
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

// ---------------------------------------------------------------------------
// Presentación: pantallas, textos, botones, FPS y guardado
// ---------------------------------------------------------------------------

fn actualizar_pantallas(
    estado: Res<State<EstadoJuego>>,
    pausa: Res<Pausa>,
    mut pantallas: Query<(&Pantalla, &mut Node)>,
) {
    for (pantalla, mut nodo) in &mut pantallas {
        let mostrar = match pantalla {
            Pantalla::Hud => matches!(
                estado.get(),
                EstadoJuego::Jugando
                    | EstadoJuego::Escena3d
                    | EstadoJuego::Derrota
                    | EstadoJuego::Derrota3d
            ),
            Pantalla::Pista => matches!(
                estado.get(),
                EstadoJuego::Jugando
                    | EstadoJuego::Escena3d
                    | EstadoJuego::Derrota
                    | EstadoJuego::Derrota3d
            ),
            Pantalla::Menu => *estado.get() == EstadoJuego::Menu,
            Pantalla::Pausa => {
                matches!(estado.get(), EstadoJuego::Jugando | EstadoJuego::Escena3d) && pausa.activa
            }
            Pantalla::Derrota => {
                matches!(estado.get(), EstadoJuego::Derrota | EstadoJuego::Derrota3d)
            }
        };
        let deseado = if mostrar {
            Display::Flex
        } else {
            Display::None
        };
        if nodo.display != deseado {
            nodo.display = deseado;
        }
    }
}

fn actualizar_textos(
    estado: Res<State<EstadoJuego>>,
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    config: Res<ConfigJuego>,
    record: Res<Record>,
    mut textos: Query<(&mut Text, &CampoTexto)>,
) {
    for (mut texto, campo) in &mut textos {
        let nuevo = match campo {
            CampoTexto::Vida => format!("VIDA {:03}/{:03}", salud.actual, salud.maxima),
            CampoTexto::Oleada => format!(
                "OLEADA {} | ENEMIGOS {}",
                oleada.numero,
                oleada.vivos + oleada.por_generar
            ),
            CampoTexto::Puntos => format!("PUNTOS {:06}", puntaje.0),
            CampoTexto::RecordMenu => format!("RECORD: {}", record.maximo),
            CampoTexto::AvisoMenu => {
                let mut avisos = Vec::new();
                if let Some(aviso) = &config.aviso {
                    avisos.push(aviso.clone());
                }
                if let Some(aviso) = &record.aviso {
                    avisos.push(aviso.clone());
                }
                avisos.join("  |  ")
            }
            CampoTexto::Derrota => format!(
                "Oleada {} | Puntos {} | Record {}",
                oleada.numero, puntaje.0, record.maximo
            ),
            CampoTexto::NuevoRecord => {
                if record.nuevo_en_partida
                    && matches!(estado.get(), EstadoJuego::Derrota | EstadoJuego::Derrota3d)
                {
                    "NUEVO RECORD".into()
                } else {
                    String::new()
                }
            }
            CampoTexto::Pausa => format!(
                "Oleada {} | Puntos {} | Record {}",
                oleada.numero, puntaje.0, record.maximo
            ),
        };
        if texto.0 != nuevo {
            texto.0 = nuevo;
        }
    }
}

fn actualizar_botones(
    mut botones: Query<(&AccionBoton, &mut BackgroundColor, Has<Pressed>, &Hovered)>,
) {
    for (accion, mut fondo, pulsado, hovered) in &mut botones {
        let (base, hover, pulsado_color) = if accion.es_primaria() {
            (
                Color::srgb(0.12, 0.40, 0.54),
                Color::srgb(0.18, 0.52, 0.68),
                Color::srgb(0.08, 0.30, 0.42),
            )
        } else {
            (
                Color::srgb(0.12, 0.16, 0.27),
                Color::srgb(0.19, 0.25, 0.41),
                Color::srgb(0.07, 0.10, 0.18),
            )
        };
        let color = if pulsado {
            pulsado_color
        } else if hovered.0 {
            hover
        } else {
            base
        };
        if fondo.0 != color {
            fondo.0 = color;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn mostrar_fps(
    tiempo: Res<Time>,
    mut contador: ResMut<ContadorFps>,
    estado: Res<State<EstadoJuego>>,
    pausa: Res<Pausa>,
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    record: Res<Record>,
    particulas: Query<(), With<Particula>>,
    mut titulo_anterior: ResMut<UltimoTitulo>,
    mut ventana: Single<&mut Window>,
) {
    contador.tiempo += tiempo.delta_secs();
    contador.fotogramas += 1;
    if contador.tiempo >= INTERVALO_FPS {
        let fps = contador.fotogramas as f32 / contador.tiempo;
        contador.ultimo = fps;
        let nombre_estado = match (*estado.get(), pausa.activa) {
            (EstadoJuego::Menu, _) => "menu",
            (EstadoJuego::Derrota, _) => "derrota",
            (EstadoJuego::Derrota3d, _) => "derrota3d",
            (EstadoJuego::Escena3d, true) => "pausa3d",
            (EstadoJuego::Escena3d, false) => "escena3d",
            (EstadoJuego::Jugando, true) => "pausa",
            (EstadoJuego::Jugando, false) => "jugando",
        };
        info!(
            "FPS: {fps:.1} | estado={nombre_estado} | oleada={} | enemigos={} | pico={} | vida={} | puntos={} | record={} | particulas={}",
            oleada.numero,
            oleada.vivos,
            oleada.pico_vivos,
            salud.actual,
            puntaje.0,
            record.maximo,
            particulas.iter().count()
        );
        contador.tiempo = 0.0;
        contador.fotogramas = 0;
    }

    // El título resume el estado (lo usa también la evidencia, sin OCR).
    let titulo = match (*estado.get(), pausa.activa) {
        (EstadoJuego::Menu, _) => format!(
            "Arena Bevy · Tranche 6 · MENU · RECORD {} · {:.0} FPS",
            record.maximo, contador.ultimo
        ),
        (EstadoJuego::Jugando, true) => format!(
            "Arena Bevy · Tranche 6 · PAUSA · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Jugando, false) => format!(
            "Arena Bevy · Tranche 6 · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Escena3d, true) => format!(
            "Arena Bevy · Tranche 6 · PAUSA 3D · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Escena3d, false) => format!(
            "Arena Bevy · Tranche 6 · 3D O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Derrota, _) => format!(
            "Arena Bevy · Tranche 6 · DERROTA · {} pts · RECORD {}{}",
            puntaje.0,
            record.maximo,
            if record.nuevo_en_partida {
                " · NUEVO RECORD"
            } else {
                ""
            }
        ),
        (EstadoJuego::Derrota3d, _) => format!(
            "Arena Bevy · Tranche 6 · DERROTA 3D · {} pts · RECORD {}{}",
            puntaje.0,
            record.maximo,
            if record.nuevo_en_partida {
                " · NUEVO RECORD"
            } else {
                ""
            }
        ),
    };
    if titulo_anterior.0 != titulo {
        titulo_anterior.0 = titulo.clone();
        ventana.title = titulo;
    }
}

fn guardar_record_si_toca(
    tiempo: Res<Time>,
    estado: Res<State<EstadoJuego>>,
    pausa: Res<Pausa>,
    mut record: ResMut<Record>,
) {
    if !record.pendiente {
        return;
    }
    record.espera -= tiempo.delta_secs();
    let jugando_activo =
        matches!(estado.get(), EstadoJuego::Jugando | EstadoJuego::Escena3d) && !pausa.activa;
    // En 3D también se aplica el debounce mientras se juega; en pausa, derrota
    // o menú se fuerza la escritura.
    let forzar = !jugando_activo;
    if record.espera > 0.0 && !forzar {
        return;
    }
    record.escribir_pendiente();
}

// ---------------------------------------------------------------------------
// Pruebas unitarias (lógica pura y guardado; sin ventana ni GPU)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ruta_prueba(nombre: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("pruebas_guardado");
        let _ = fs::create_dir_all(&dir);
        dir.join(format!("{nombre}_{}.json", std::process::id()))
    }

    fn limpiar_guardado(ruta: &Path) {
        let _ = fs::remove_file(ruta);
        let _ = fs::remove_file(ruta_con_sufijo(ruta, ".bak"));
        let _ = fs::remove_file(ruta_con_sufijo(ruta, ".tmp"));
    }

    #[test]
    fn oleada_7_tiene_al_menos_100_enemigos() {
        let config = ConfigPartida::default();
        assert_eq!(config.total_enemigos_oleada(1), 20);
        assert_eq!(config.total_enemigos_oleada(7), 110);
        assert_eq!(config.total_enemigos_oleada(8), 125);
        assert!(config.total_enemigos_oleada(7) >= 100);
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

    #[test]
    fn recursos_de_audio_existen() {
        for nombre in ["musica.ogg", "disparo.ogg", "impacto.ogg"] {
            let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("audio")
                .join(nombre);
            assert!(ruta.is_file(), "falta {ruta:?}");
            assert!(fs::metadata(&ruta).unwrap().len() > 1000);
        }
    }

    #[test]
    fn sprites_por_defecto_existen() {
        let config = ConfigPartida::default();
        for ruta in [
            &config.sprites.jugador,
            &config.sprites.enemigo,
            &config.sprites.proyectil,
            &config.sprites.particula,
        ] {
            let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(ruta);
            assert!(ruta.is_file(), "falta {ruta:?}");
            assert!(fs::metadata(&ruta).unwrap().len() > 80);
        }
    }

    #[test]
    fn config_archivo_real_coincide_con_los_valores_por_defecto() {
        let raiz_assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let ruta = raiz_assets.join("datos").join("partidas.toml");
        let texto = fs::read_to_string(&ruta).expect("falta assets/datos/partidas.toml");
        let desde_archivo: ConfigPartida =
            toml::from_str(&texto).expect("TOML por defecto invalido");
        assert_eq!(desde_archivo, ConfigPartida::default());
        assert!(desde_archivo.validar(Some(&raiz_assets)).is_empty());
        let cargado = ConfigJuego::cargar(ruta);
        assert!(cargado.aviso.is_none());
        assert_eq!(cargado.datos.total_enemigos_oleada(1), 20);
    }

    #[test]
    fn config_extrapola_oleadas_mas_alla_de_la_lista() {
        let mut config = ConfigPartida::default();
        config.oleadas.enemigos = vec![8, 12, 18];
        config.oleadas.velocidad = vec![50.0, 70.0, 100.0];
        assert_eq!(config.total_enemigos_oleada(1), 8);
        assert_eq!(config.total_enemigos_oleada(2), 12);
        assert_eq!(config.total_enemigos_oleada(3), 18);
        assert_eq!(config.total_enemigos_oleada(4), 24);
        assert_eq!(config.total_enemigos_oleada(5), 30);
        assert_eq!(config.velocidad_base_oleada(1), 50.0);
        assert_eq!(config.velocidad_base_oleada(3), 100.0);
        assert_eq!(config.velocidad_base_oleada(4), 130.0);
        // Con una sola entrada, las oleadas siguientes repiten sus valores.
        config.oleadas.enemigos = vec![9];
        config.oleadas.velocidad = vec![75.0];
        assert_eq!(config.total_enemigos_oleada(6), 9);
        assert_eq!(config.velocidad_base_oleada(6), 75.0);
    }

    #[test]
    fn config_rechaza_valores_invalidos() {
        let raiz_assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut config = ConfigPartida::default();
        config.oleadas.enemigos.clear();
        assert!(!config.validar(Some(&raiz_assets)).is_empty());

        let mut config = ConfigPartida::default();
        config.oleadas.velocidad.push(120.0);
        assert!(!config.validar(Some(&raiz_assets)).is_empty());

        let mut config = ConfigPartida::default();
        config.jugador.velocidad = 0.0;
        assert!(!config.validar(Some(&raiz_assets)).is_empty());

        let mut config = ConfigPartida::default();
        config.sprites.enemigo = "../fuera.png".into();
        assert!(!config.validar(Some(&raiz_assets)).is_empty());

        let config = ConfigPartida {
            version: 99,
            ..ConfigPartida::default()
        };
        assert!(config.validar(Some(&raiz_assets))[0].contains("version 99"));
    }

    #[test]
    fn config_inexistente_usa_defaults_con_aviso() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("pruebas_config");
        let _ = fs::create_dir_all(&dir);
        let ruta = dir.join(format!("no_existe_{}.toml", std::process::id()));
        let _ = fs::remove_file(&ruta);
        let cargado = ConfigJuego::cargar(ruta);
        assert_eq!(cargado.datos, ConfigPartida::default());
        assert!(cargado.aviso.is_some());
    }

    #[test]
    fn config_invalida_cae_a_defaults_con_aviso() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("pruebas_config");
        let _ = fs::create_dir_all(&dir);
        let ruta = dir.join(format!("valor_invalido_{}.toml", std::process::id()));
        let texto = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("datos")
                .join("partidas.toml"),
        )
        .unwrap();
        fs::write(&ruta, texto.replace("max_activos = 240", "max_activos = 0")).unwrap();
        let cargado = ConfigJuego::cargar(ruta.clone());
        assert_eq!(cargado.datos, ConfigPartida::default());
        assert!(cargado.aviso.as_deref().unwrap_or("").contains("invalida"));
        let _ = fs::remove_file(&ruta);

        let ruta = dir.join(format!("toml_roto_{}.toml", std::process::id()));
        fs::write(&ruta, "version = 1\n[jugador\n").unwrap();
        let cargado = ConfigJuego::cargar(ruta.clone());
        assert_eq!(cargado.datos, ConfigPartida::default());
        assert!(cargado.aviso.is_some());
        let _ = fs::remove_file(&ruta);
    }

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

    #[test]
    fn record_roundtrip_y_respaldo_del_anterior() {
        let ruta = ruta_prueba("roundtrip");
        limpiar_guardado(&ruta);
        escribir_guardado(&ruta, 1200).unwrap();
        assert_eq!(leer_guardado(&ruta).unwrap(), 1200);
        escribir_guardado(&ruta, 3450).unwrap();
        assert_eq!(leer_guardado(&ruta).unwrap(), 3450);
        assert_eq!(
            leer_guardado(&ruta_con_sufijo(&ruta, ".bak")).unwrap(),
            1200
        );
        let cargado = Record::cargar(ruta.clone());
        assert_eq!(cargado.maximo, 3450);
        assert!(cargado.aviso.is_none());
        assert!(cargado.permite_guardar);
        limpiar_guardado(&ruta);
    }

    #[test]
    fn record_recupera_respaldo_si_el_principal_esta_corrupto() {
        let ruta = ruta_prueba("respaldo");
        limpiar_guardado(&ruta);
        escribir_guardado(&ruta, 1000).unwrap();
        escribir_guardado(&ruta, 2500).unwrap();
        fs::write(&ruta, "{\"version\":1,\"record\":").unwrap();
        assert!(matches!(
            leer_guardado(&ruta),
            Err(ErrorGuardado::Corrupto(_))
        ));
        let cargado = Record::cargar(ruta.clone());
        assert_eq!(cargado.maximo, 1000);
        assert!(cargado.aviso.is_some());
        assert!(cargado.permite_guardar);
        limpiar_guardado(&ruta);
    }

    #[test]
    fn record_rechaza_version_mas_nueva_sin_sobrescribir() {
        let ruta = ruta_prueba("version_nueva");
        limpiar_guardado(&ruta);
        fs::write(&ruta, "{\"version\":99,\"record\":10}\n").unwrap();
        assert!(matches!(
            leer_guardado(&ruta),
            Err(ErrorGuardado::VersionNueva(99))
        ));
        let mut cargado = Record::cargar(ruta.clone());
        assert_eq!(cargado.maximo, 0);
        assert!(!cargado.permite_guardar);
        assert!(cargado.aviso.is_some());
        cargado.anotar(500);
        assert_eq!(cargado.maximo, 0);
        assert!(!cargado.pendiente);
        limpiar_guardado(&ruta);
    }

    #[test]
    fn record_empieza_en_cero_si_no_hay_archivo() {
        let ruta = ruta_prueba("sin_archivo");
        limpiar_guardado(&ruta);
        let cargado = Record::cargar(ruta.clone());
        assert_eq!(cargado.maximo, 0);
        assert!(cargado.aviso.is_none());
        assert!(cargado.permite_guardar);
    }
}
