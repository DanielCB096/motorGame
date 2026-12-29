//! Lógica de plataformas compartida por el nivel 2D y el nivel 3D:
//! cuerpo AABB, gravedad, salto, aterrizaje, monedas, meta, tiempo y récord.

use bevy::prelude::*;

use crate::config::{ConfigPlataformas, ConfigRect};

pub(crate) const RADIO_MONEDA: f32 = 10.0;
pub(crate) const MARGEN_CAIDA: f32 = 80.0;

#[derive(Resource, Default)]
pub(crate) struct ProgresoPlataformas {
    pub(crate) tiempo: f32,
    pub(crate) monedas: u32,
    pub(crate) total_monedas: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CuerpoFisico {
    /// Centro en unidades lógicas: x horizontal, y vertical, z profundidad.
    pub(crate) posicion: Vec3,
    pub(crate) velocidad: Vec3,
    pub(crate) ancho: f32,
    pub(crate) alto: f32,
    pub(crate) fondo: f32,
    pub(crate) en_suelo: bool,
}

/// Caja de colisión en coordenadas lógicas (x, y vertical, z profundidad).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CajaFisica {
    pub(crate) centro: Vec3,
    pub(crate) ancho: f32,
    pub(crate) fondo: f32,
    pub(crate) alto: f32,
}

impl CajaFisica {
    pub(crate) fn nueva(centro: Vec3, ancho: f32, fondo: f32, alto: f32) -> Self {
        Self {
            centro,
            ancho,
            fondo,
            alto,
        }
    }

    pub(crate) fn desde_rect_2d(rect: &ConfigRect) -> Self {
        Self::nueva(Vec3::new(rect.x, rect.y, 0.0), rect.ancho, 1.0, rect.alto)
    }

    fn aabb(&self) -> Aabb3 {
        Aabb3::desde_centro(self.centro, self.ancho, self.fondo, self.alto)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Aabb3 {
    min: Vec3,
    max: Vec3,
}

impl Aabb3 {
    fn desde_centro(centro: Vec3, ancho: f32, fondo: f32, alto: f32) -> Self {
        let mitad = Vec3::new(ancho * 0.5, alto * 0.5, fondo * 0.5);
        Self {
            min: centro - mitad,
            max: centro + mitad,
        }
    }

    fn intersecta(&self, otra: &Aabb3) -> bool {
        self.min.x < otra.max.x
            && self.max.x > otra.min.x
            && self.min.y < otra.max.y
            && self.max.y > otra.min.y
            && self.min.z < otra.max.z
            && self.max.z > otra.min.z
    }
}

fn aabb_cuerpo(cuerpo: &CuerpoFisico) -> Aabb3 {
    Aabb3::desde_centro(cuerpo.posicion, cuerpo.ancho, cuerpo.fondo, cuerpo.alto)
}

pub(crate) fn solidos_2d(config: &ConfigPlataformas) -> Vec<CajaFisica> {
    let mut solidos = Vec::with_capacity(config.bloques.len() + 1);
    solidos.push(CajaFisica::desde_rect_2d(&config.suelo));
    solidos.extend(config.bloques.iter().map(CajaFisica::desde_rect_2d));
    solidos
}

/// Integra un paso de física. La gravedad actúa sobre Y; X/Z son el plano
/// horizontal. Solo se aterriza sobre la cara superior de una caja al caer:
/// las plataformas son de un solo sentido y desde abajo se atraviesan.
pub(crate) fn integrar_cuerpo(
    cuerpo: &mut CuerpoFisico,
    dt: f32,
    gravedad: f32,
    solidos: &[CajaFisica],
) {
    cuerpo.posicion.x += cuerpo.velocidad.x * dt;
    cuerpo.posicion.z += cuerpo.velocidad.z * dt;

    let y_anterior = cuerpo.posicion.y;
    cuerpo.velocidad.y -= gravedad * dt;
    cuerpo.posicion.y += cuerpo.velocidad.y * dt;
    cuerpo.en_suelo = false;

    if cuerpo.velocidad.y <= 0.0 {
        let pie_anterior = y_anterior - cuerpo.alto * 0.5;
        let pie_nuevo = cuerpo.posicion.y - cuerpo.alto * 0.5;
        let aabb = aabb_cuerpo(cuerpo);
        let mut aterrizaje = f32::NEG_INFINITY;
        for solido in solidos {
            let caja = solido.aabb();
            let solapa_x = aabb.max.x > caja.min.x && aabb.min.x < caja.max.x;
            let solapa_z = aabb.max.z > caja.min.z && aabb.min.z < caja.max.z;
            let techo = caja.max.y;
            let cruza_techo = pie_anterior >= techo - 0.001 && pie_nuevo <= techo + 0.001;
            if solapa_x && solapa_z && cruza_techo && techo > aterrizaje {
                aterrizaje = techo;
            }
        }
        if aterrizaje.is_finite() {
            cuerpo.posicion.y = aterrizaje + cuerpo.alto * 0.5;
            cuerpo.velocidad.y = 0.0;
            cuerpo.en_suelo = true;
        }
    }
}

pub(crate) fn limitar_x(cuerpo: &mut CuerpoFisico, ancho_nivel: f32) {
    let limite = (ancho_nivel * 0.5 - cuerpo.ancho * 0.5).max(0.0);
    cuerpo.posicion.x = cuerpo.posicion.x.clamp(-limite, limite);
}

pub(crate) fn limitar_z(cuerpo: &mut CuerpoFisico, fondo_nivel: f32) {
    let limite = (fondo_nivel * 0.5 - cuerpo.fondo * 0.5).max(0.0);
    cuerpo.posicion.z = cuerpo.posicion.z.clamp(-limite, limite);
}

pub(crate) fn debe_reaparecer(cuerpo: &CuerpoFisico, alto_nivel: f32) -> bool {
    cuerpo.posicion.y < -(alto_nivel * 0.5 + MARGEN_CAIDA)
}

pub(crate) fn reaparecer(cuerpo: &mut CuerpoFisico, inicio: Vec3) {
    cuerpo.posicion = inicio;
    cuerpo.velocidad = Vec3::ZERO;
    cuerpo.en_suelo = false;
}

/// Aplica la dirección de movimiento en el plano (x, z) con magnitud máxima 1.
pub(crate) fn fijar_velocidad_horizontal(
    cuerpo: &mut CuerpoFisico,
    direccion: Vec2,
    velocidad: f32,
) {
    let dir = if direccion.length_squared() > 1.0 {
        direccion.normalize()
    } else {
        direccion
    };
    cuerpo.velocidad.x = dir.x * velocidad;
    cuerpo.velocidad.z = dir.y * velocidad;
}

/// Devuelve `true` si el salto se aplicó (había suelo y se pidió saltar).
pub(crate) fn aplicar_salto(cuerpo: &mut CuerpoFisico, salto: bool, velocidad_salto: f32) -> bool {
    if salto && cuerpo.en_suelo {
        cuerpo.velocidad.y = velocidad_salto;
        cuerpo.en_suelo = false;
        true
    } else {
        false
    }
}

pub(crate) fn monedas_tocadas(cuerpo: &CuerpoFisico, monedas: &[Vec3]) -> Vec<usize> {
    let cuerpo_aabb = aabb_cuerpo(cuerpo);
    monedas
        .iter()
        .enumerate()
        .filter_map(|(indice, centro)| {
            let moneda = Aabb3::desde_centro(
                *centro,
                RADIO_MONEDA * 2.0,
                RADIO_MONEDA * 2.0,
                RADIO_MONEDA * 2.0,
            );
            cuerpo_aabb.intersecta(&moneda).then_some(indice)
        })
        .collect()
}

pub(crate) fn en_meta(cuerpo: &CuerpoFisico, meta: &CajaFisica) -> bool {
    aabb_cuerpo(cuerpo).intersecta(&meta.aabb())
}

pub(crate) fn formatear_tiempo_ms(ms: u64) -> String {
    let decimas = ms / 100;
    format!(
        "{:02}:{:02}.{}",
        decimas / 600,
        (decimas / 10) % 60,
        decimas % 10
    )
}

pub(crate) fn formatear_tiempo(segundos: f32) -> String {
    formatear_tiempo_ms((segundos.max(0.0) * 1000.0).round() as u64)
}

pub(crate) fn actualizar_tiempo_plataformas(
    tiempo: Res<Time>,
    mut progreso: ResMut<ProgresoPlataformas>,
) {
    progreso.tiempo += tiempo.delta_secs();
}
