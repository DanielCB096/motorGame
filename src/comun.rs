//! Piezas compartidas por las arenas 2D y 3D: estados, componentes de juego,
//! recursos (vida, oleada, puntaje, azar), geometría de arena y cámaras.

use bevy::prelude::*;

use crate::config::{
    CADENCIA_APARICION, ConfigEnemigos, ConfigPartida, INTERVALO_DISPARO, PAUSA_ENTRE_OLEADAS,
    VIDA_MAXIMA,
};

pub(crate) const ANCHO_VENTANA: u32 = 1280;
pub(crate) const ALTO_VENTANA: u32 = 720;
pub(crate) const ANCHO_ARENA: f32 = 1280.0;
pub(crate) const ALTO_ARENA: f32 = 720.0;
pub(crate) const MITAD_ANCHO_ARENA: f32 = ANCHO_ARENA * 0.5;
pub(crate) const MITAD_ALTO_ARENA: f32 = ALTO_ARENA * 0.5;
pub(crate) const GROSOR_BORDE: f32 = 4.0;
pub(crate) const ZONA_MUERTA_MANDO: f32 = 0.2;
pub(crate) const MARGEN_PERIMETRO: f32 = 30.0; // los enemigos nacen dentro del borde
pub(crate) const DISTANCIA_APARICION_MINIMA: f32 = 150.0; // no nacer encima del jugador
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum EstadoJuego {
    #[default]
    Menu,
    Jugando,
    Derrota,
    Escena3d,
    Derrota3d,
    Plataformas,
    FinPlataformas,
    Plataformas3d,
    FinPlataformas3d,
}
/// La pausa es un subestado de las partidas (`Jugando`, `Escena3d`,
/// `Plataformas`, `Plataformas3d`): no dispara `OnEnter` y por tanto no reinicia
/// la partida ni destruye las entidades.
#[derive(Resource, Default)]
pub(crate) struct Pausa {
    pub(crate) activa: bool,
}
#[derive(Component)]
pub(crate) struct Camara2dJuego;
#[derive(Component)]
pub(crate) struct Camara3dJuego;
#[derive(Component)]
pub(crate) struct Jugador {
    pub(crate) radio: f32,
    pub(crate) enfriamiento_golpe: f32,
}
#[derive(Component)]
pub(crate) struct Enemigo {
    pub(crate) velocidad: f32,
    pub(crate) radio: f32,
    pub(crate) dano: i32,
}
#[derive(Component)]
pub(crate) struct Proyectil {
    pub(crate) velocidad: Vec2,
    pub(crate) radio: f32,
}
#[derive(Component)]
pub(crate) struct Particula {
    pub(crate) velocidad: Vec2,
    pub(crate) vida: f32,
    pub(crate) duracion: f32,
}
#[derive(Resource)]
pub(crate) struct SaludJugador {
    pub(crate) actual: i32,
    pub(crate) maxima: i32,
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
    pub(crate) fn nueva(vida: i32) -> Self {
        Self {
            actual: vida,
            maxima: vida,
        }
    }
}
#[derive(Resource, Default)]
pub(crate) struct Puntaje(pub(crate) u64);
#[derive(Resource)]
pub(crate) struct Oleada {
    pub(crate) numero: u32,
    pub(crate) total: u32,
    pub(crate) por_generar: u32,
    pub(crate) vivos: u32,
    pub(crate) pico_vivos: u32,
    pub(crate) inicio_perimetro: f32,
    pub(crate) hito_cien_anunciado: bool,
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
    pub(crate) fn nueva(config: &ConfigPartida, azar: &mut Azar) -> Self {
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
pub(crate) struct Aparicion {
    pub(crate) pausa: Timer,
    pub(crate) cadencia: Timer,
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
    pub(crate) fn nueva(enemigos: &ConfigEnemigos) -> Self {
        Self {
            pausa: Timer::from_seconds(enemigos.pausa_entre_oleadas, TimerMode::Once),
            cadencia: Timer::from_seconds(enemigos.intervalo_aparicion, TimerMode::Repeating),
        }
    }
}
#[derive(Resource)]
pub(crate) struct CadenciaDisparo(pub(crate) Timer);
impl Default for CadenciaDisparo {
    fn default() -> Self {
        Self(Timer::from_seconds(INTERVALO_DISPARO, TimerMode::Repeating))
    }
}
impl CadenciaDisparo {
    pub(crate) fn nueva(intervalo: f32) -> Self {
        Self(Timer::from_seconds(intervalo, TimerMode::Repeating))
    }
}
/// Generador xorshift64* determinista: evita añadir una dependencia solo por azar.
#[derive(Resource)]
pub(crate) struct Azar {
    pub(crate) estado: u64,
}
impl Default for Azar {
    fn default() -> Self {
        Self {
            estado: 0x9E37_79B9_7F4A_7C15,
        }
    }
}
impl Azar {
    pub(crate) fn siguiente_u64(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Número uniforme en [0, 1).
    pub(crate) fn flotante(&mut self) -> f32 {
        (self.siguiente_u64() >> 40) as f32 / (1u32 << 24) as f32
    }

    pub(crate) fn rango(&mut self, minimo: f32, maximo: f32) -> f32 {
        minimo + (maximo - minimo) * self.flotante()
    }
}
/// Última posición conocida del cursor en la ventana. Se actualiza con los
/// eventos `CursorMoved` para que el apuntado siga funcionando aunque el cursor
/// salga un instante de la ventana (o quede ocluida por otra aplicación).
#[derive(Resource, Default)]
pub(crate) struct Puntero {
    pub(crate) ultima_posicion: Option<Vec2>,
}
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum FaseUpdate {
    Entrada,
    Simulacion,
    Presentacion,
}
pub(crate) fn partida_sin_pausa(pausa: Res<Pausa>) -> bool {
    !pausa.activa
}
#[allow(clippy::type_complexity)]
pub(crate) fn activar_camara_2d(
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
pub(crate) fn activar_camara_3d(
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

#[cfg(test)]
mod pruebas {
    use super::*;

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
