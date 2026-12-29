//! Configuración de partida: TOML, validación y valores por defecto.

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Component;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::Deserialize;

use crate::comun::Azar;

pub(crate) const VELOCIDAD_JUGADOR: f32 = 320.0; // píxeles por segundo
pub(crate) const RADIO_JUGADOR: f32 = 18.0; // hitbox circular, algo menor que el sprite de 64×64
pub(crate) const VIDA_MAXIMA: i32 = 100;
pub(crate) const ENFRIAMIENTO_GOLPE: f32 = 0.85; // segundos de invulnerabilidad tras un impacto
pub(crate) const INTERVALO_DISPARO: f32 = 0.10; // 10 disparos por segundo como máximo
pub(crate) const VELOCIDAD_PROYECTIL: f32 = 1100.0;
pub(crate) const RADIO_PROYECTIL: f32 = 5.0;
pub(crate) const DISTANCIA_BOCA: f32 = 30.0; // el proyectil nace delante del morro
pub(crate) const RADIO_ENEMIGO: f32 = 13.0;
pub(crate) const DANO_ENEMIGO: i32 = 10;
pub(crate) const VELOCIDAD_BASE_ENEMIGO: f32 = 74.0;
pub(crate) const VELOCIDAD_EXTRA_POR_OLEADA: f32 = 6.0;
pub(crate) const MAX_ENEMIGOS_ACTIVOS: u32 = 240;
pub(crate) const ENEMIGOS_INICIALES: u32 = 20;
pub(crate) const ENEMIGOS_EXTRA_POR_OLEADA: u32 = 15; // oleada 7 = 110 enemigos
pub(crate) const PAUSA_ENTRE_OLEADAS: f32 = 1.25;
pub(crate) const CADENCIA_APARICION: f32 = 0.02;
pub(crate) const PUNTOS_POR_BAJA: u64 = 10;
pub(crate) const BONUS_POR_OLEADA: u64 = 50; // multiplicado por el número de oleada
pub(crate) const PARTICULAS_POR_BAJA: u32 = 7;
pub(crate) const DURACION_PARTICULA: f32 = 0.5;
pub(crate) const VARIACION_VELOCIDAD_DEFECTO: f32 = 0.10;
pub(crate) const VERSION_CONFIG: u32 = 1;
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigPartida {
    pub(crate) version: u32,
    pub(crate) jugador: ConfigJugador,
    pub(crate) proyectil: ConfigProyectil,
    pub(crate) enemigos: ConfigEnemigos,
    pub(crate) oleadas: ConfigOleadas,
    pub(crate) sprites: ConfigSprites,
    // Opcional para no invalidar los TOML de los tranches 4 y 6 que no lo traen.
    #[serde(default)]
    pub(crate) plataformas: ConfigPlataformas,
    // Opcional para no invalidar los TOML de los tranches anteriores al 9.
    #[serde(default)]
    pub(crate) plataformas_3d: ConfigPlataformas3d,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigJugador {
    pub(crate) vida: i32,
    pub(crate) velocidad: f32,
    pub(crate) radio: f32,
    pub(crate) intervalo_disparo: f32,
    pub(crate) velocidad_proyectil: f32,
    pub(crate) distancia_boca: f32,
    pub(crate) enfriamiento_golpe: f32,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigProyectil {
    pub(crate) radio: f32,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigEnemigos {
    pub(crate) radio: f32,
    pub(crate) dano: i32,
    pub(crate) puntos_por_baja: u64,
    pub(crate) bonus_por_oleada: u64,
    pub(crate) max_activos: u32,
    pub(crate) intervalo_aparicion: f32,
    pub(crate) pausa_entre_oleadas: f32,
    pub(crate) variacion_velocidad: f32,
    pub(crate) particulas_por_baja: u32,
    pub(crate) duracion_particula: f32,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigOleadas {
    pub(crate) enemigos: Vec<u32>,
    pub(crate) velocidad: Vec<f32>,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSprites {
    pub(crate) jugador: String,
    pub(crate) enemigo: String,
    pub(crate) proyectil: String,
    pub(crate) particula: String,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigPlataformas {
    pub(crate) gravedad: f32,
    pub(crate) velocidad: f32,
    pub(crate) velocidad_salto: f32,
    pub(crate) ancho_jugador: f32,
    pub(crate) alto_jugador: f32,
    pub(crate) ancho_nivel: f32,
    pub(crate) alto_nivel: f32,
    pub(crate) suelo: ConfigRect,
    pub(crate) bloques: Vec<ConfigRect>,
    pub(crate) monedas: Vec<ConfigPunto>,
    pub(crate) meta: ConfigRect,
    pub(crate) inicio: ConfigPunto,
}
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigRect {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) ancho: f32,
    pub(crate) alto: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigPunto {
    pub(crate) x: f32,
    pub(crate) y: f32,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigPlataformas3d {
    #[serde(default = "por_defecto_usar_modelo_gltf")]
    pub(crate) usar_modelo_gltf: bool,
    pub(crate) gravedad: f32,
    pub(crate) velocidad: f32,
    pub(crate) velocidad_salto: f32,
    pub(crate) ancho_jugador: f32,
    pub(crate) alto_jugador: f32,
    pub(crate) fondo_jugador: f32,
    pub(crate) ancho_nivel: f32,
    pub(crate) fondo_nivel: f32,
    pub(crate) alto_nivel: f32,
    pub(crate) suelo: ConfigCaja3d,
    pub(crate) bloques: Vec<ConfigCaja3d>,
    pub(crate) monedas: Vec<ConfigPunto3d>,
    pub(crate) meta: ConfigCaja3d,
    pub(crate) inicio: ConfigPunto3d,
}
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigCaja3d {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
    pub(crate) ancho: f32,
    pub(crate) alto: f32,
    pub(crate) fondo: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigPunto3d {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
}
fn por_defecto_usar_modelo_gltf() -> bool {
    true
}
impl Default for ConfigPlataformas {
    fn default() -> Self {
        Self {
            gravedad: 1800.0,
            velocidad: 320.0,
            velocidad_salto: 620.0,
            ancho_jugador: 34.0,
            alto_jugador: 44.0,
            ancho_nivel: 1280.0,
            alto_nivel: 720.0,
            // El suelo empieza en x=-500: a su izquierda hay un foso para poder
            // caer fuera del nivel y reaparecer en el inicio.
            suelo: ConfigRect {
                x: 70.0,
                y: -340.0,
                ancho: 1140.0,
                alto: 40.0,
            },
            // Seis bloques: la plataforma de meta (derecha) y cinco islas para
            // las monedas. Todos los saltos son alcanzables con la gravedad y
            // el salto por defecto.
            bloques: vec![
                ConfigRect {
                    x: 545.0,
                    y: -260.0,
                    ancho: 170.0,
                    alto: 24.0,
                },
                ConfigRect {
                    x: -360.0,
                    y: -245.0,
                    ancho: 150.0,
                    alto: 22.0,
                },
                ConfigRect {
                    x: -150.0,
                    y: -170.0,
                    ancho: 150.0,
                    alto: 22.0,
                },
                ConfigRect {
                    x: 60.0,
                    y: -105.0,
                    ancho: 150.0,
                    alto: 22.0,
                },
                ConfigRect {
                    x: 250.0,
                    y: -170.0,
                    ancho: 150.0,
                    alto: 22.0,
                },
                ConfigRect {
                    x: 330.0,
                    y: -100.0,
                    ancho: 130.0,
                    alto: 22.0,
                },
            ],
            monedas: vec![
                ConfigPunto {
                    x: -430.0,
                    y: -262.0,
                },
                ConfigPunto {
                    x: -360.0,
                    y: -205.0,
                },
                ConfigPunto {
                    x: -150.0,
                    y: -130.0,
                },
                ConfigPunto { x: 60.0, y: -65.0 },
                ConfigPunto { x: 330.0, y: -55.0 },
            ],
            meta: ConfigRect {
                x: 590.0,
                y: -208.0,
                ancho: 40.0,
                alto: 80.0,
            },
            inicio: ConfigPunto {
                x: -430.0,
                y: -297.0,
            },
        }
    }
}
impl Default for ConfigPlataformas3d {
    fn default() -> Self {
        Self {
            usar_modelo_gltf: true,
            gravedad: 1800.0,
            velocidad: 320.0,
            velocidad_salto: 620.0,
            ancho_jugador: 34.0,
            alto_jugador: 44.0,
            fondo_jugador: 60.0,
            ancho_nivel: 1280.0,
            fondo_nivel: 720.0,
            alto_nivel: 720.0,
            // El foso queda a la izquierda, igual que en el nivel 2D.
            suelo: ConfigCaja3d {
                x: 70.0,
                y: -340.0,
                z: 0.0,
                ancho: 1140.0,
                alto: 40.0,
                fondo: 720.0,
            },
            // Seis cajas a distintas alturas y profundidades. La ruta principal
            // pasa por z=0 y todas las cajas son lo bastante anchas en Z para
            // que esa ruta siga siendo válida.
            bloques: vec![
                ConfigCaja3d {
                    x: 545.0,
                    y: -260.0,
                    z: -20.0,
                    ancho: 170.0,
                    alto: 24.0,
                    fondo: 240.0,
                },
                ConfigCaja3d {
                    x: -360.0,
                    y: -245.0,
                    z: -100.0,
                    ancho: 150.0,
                    alto: 22.0,
                    fondo: 240.0,
                },
                ConfigCaja3d {
                    x: -150.0,
                    y: -170.0,
                    z: -40.0,
                    ancho: 150.0,
                    alto: 22.0,
                    fondo: 240.0,
                },
                ConfigCaja3d {
                    x: 60.0,
                    y: -105.0,
                    z: 25.0,
                    ancho: 150.0,
                    alto: 22.0,
                    fondo: 240.0,
                },
                ConfigCaja3d {
                    x: 250.0,
                    y: -170.0,
                    z: -35.0,
                    ancho: 150.0,
                    alto: 22.0,
                    fondo: 240.0,
                },
                ConfigCaja3d {
                    x: 330.0,
                    y: -100.0,
                    z: 45.0,
                    ancho: 130.0,
                    alto: 22.0,
                    fondo: 240.0,
                },
            ],
            monedas: vec![
                ConfigPunto3d {
                    x: -430.0,
                    y: -262.0,
                    z: 0.0,
                },
                ConfigPunto3d {
                    x: -360.0,
                    y: -205.0,
                    z: 20.0,
                },
                ConfigPunto3d {
                    x: -150.0,
                    y: -130.0,
                    z: -20.0,
                },
                ConfigPunto3d {
                    x: 60.0,
                    y: -65.0,
                    z: 15.0,
                },
                ConfigPunto3d {
                    x: 330.0,
                    y: -55.0,
                    z: -15.0,
                },
            ],
            meta: ConfigCaja3d {
                x: 590.0,
                y: -208.0,
                z: -20.0,
                ancho: 40.0,
                alto: 80.0,
                fondo: 120.0,
            },
            inicio: ConfigPunto3d {
                // Fuera de la silueta del primer bloque: el jugador se ve al entrar.
                x: -475.0,
                y: -297.0,
                z: 0.0,
            },
        }
    }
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
            plataformas: ConfigPlataformas::default(),
            plataformas_3d: ConfigPlataformas3d::default(),
        }
    }
}
pub(crate) fn directorio_assets() -> Option<PathBuf> {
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
pub(crate) fn ruta_configuracion() -> PathBuf {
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
    pub(crate) fn indice_oleada(numero: u32) -> usize {
        numero.saturating_sub(1) as usize
    }

    /// Cantidad total de enemigos de una oleada (1-based). Más allá de la lista
    /// configurada se extrapola con la diferencia entre las dos últimas entradas.
    pub(crate) fn total_enemigos_oleada(&self, numero: u32) -> u32 {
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

    pub(crate) fn velocidad_base_oleada(&self, numero: u32) -> f32 {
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

    pub(crate) fn velocidad_enemigo(&self, oleada: u32, azar: &mut Azar) -> f32 {
        let base = self.velocidad_base_oleada(oleada);
        let variacion = self.enemigos.variacion_velocidad;
        base * (1.0 + azar.rango(-variacion, variacion))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn validar(&self, raiz_assets: Option<&Path>) -> Vec<String> {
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
        let p = &self.plataformas;
        if !(100.0..=20_000.0).contains(&p.gravedad) {
            errores.push("plataformas.gravedad debe estar entre 100 y 20000".into());
        }
        if !(10.0..=5000.0).contains(&p.velocidad) {
            errores.push("plataformas.velocidad debe estar entre 10 y 5000".into());
        }
        if !(10.0..=5000.0).contains(&p.velocidad_salto) {
            errores.push("plataformas.velocidad_salto debe estar entre 10 y 5000".into());
        }
        if !(1.0..=500.0).contains(&p.ancho_jugador) {
            errores.push("plataformas.ancho_jugador debe estar entre 1 y 500".into());
        }
        if !(1.0..=500.0).contains(&p.alto_jugador) {
            errores.push("plataformas.alto_jugador debe estar entre 1 y 500".into());
        }
        if !(320.0..=10_000.0).contains(&p.ancho_nivel) {
            errores.push("plataformas.ancho_nivel debe estar entre 320 y 10000".into());
        }
        if !(240.0..=10_000.0).contains(&p.alto_nivel) {
            errores.push("plataformas.alto_nivel debe estar entre 240 y 10000".into());
        }
        let rect_valido = |r: &ConfigRect| {
            r.x.is_finite()
                && r.y.is_finite()
                && r.ancho.is_finite()
                && r.alto.is_finite()
                && r.ancho > 0.0
                && r.alto > 0.0
        };
        if !rect_valido(&p.suelo) {
            errores.push("plataformas.suelo debe tener posicion finita y tamano positivo".into());
        }
        if !rect_valido(&p.meta) {
            errores.push("plataformas.meta debe tener posicion finita y tamano positivo".into());
        }
        if p.bloques.len() > 64 {
            errores.push("plataformas.bloques no puede tener mas de 64 entradas".into());
        }
        if p.bloques.iter().any(|r| !rect_valido(r)) {
            errores.push(
                "cada bloque de plataformas debe tener posicion finita y tamano positivo".into(),
            );
        }
        if p.monedas.len() > 64 {
            errores.push("plataformas.monedas no puede tener mas de 64 entradas".into());
        }
        if p.monedas
            .iter()
            .any(|m| !m.x.is_finite() || !m.y.is_finite())
        {
            errores.push("cada moneda de plataformas debe tener una posicion finita".into());
        }
        if !p.inicio.x.is_finite() || !p.inicio.y.is_finite() {
            errores.push("plataformas.inicio debe tener una posicion finita".into());
        }
        let p3 = &self.plataformas_3d;
        if !(100.0..=20_000.0).contains(&p3.gravedad) {
            errores.push("plataformas_3d.gravedad debe estar entre 100 y 20000".into());
        }
        if !(10.0..=5000.0).contains(&p3.velocidad) {
            errores.push("plataformas_3d.velocidad debe estar entre 10 y 5000".into());
        }
        if !(10.0..=5000.0).contains(&p3.velocidad_salto) {
            errores.push("plataformas_3d.velocidad_salto debe estar entre 10 y 5000".into());
        }
        if !(1.0..=500.0).contains(&p3.ancho_jugador) {
            errores.push("plataformas_3d.ancho_jugador debe estar entre 1 y 500".into());
        }
        if !(1.0..=500.0).contains(&p3.alto_jugador) {
            errores.push("plataformas_3d.alto_jugador debe estar entre 1 y 500".into());
        }
        if !(1.0..=500.0).contains(&p3.fondo_jugador) {
            errores.push("plataformas_3d.fondo_jugador debe estar entre 1 y 500".into());
        }
        if !(320.0..=10_000.0).contains(&p3.ancho_nivel) {
            errores.push("plataformas_3d.ancho_nivel debe estar entre 320 y 10000".into());
        }
        if !(320.0..=10_000.0).contains(&p3.fondo_nivel) {
            errores.push("plataformas_3d.fondo_nivel debe estar entre 320 y 10000".into());
        }
        if !(240.0..=10_000.0).contains(&p3.alto_nivel) {
            errores.push("plataformas_3d.alto_nivel debe estar entre 240 y 10000".into());
        }
        let caja_valida = |c: &ConfigCaja3d| {
            c.x.is_finite()
                && c.y.is_finite()
                && c.z.is_finite()
                && c.ancho.is_finite()
                && c.alto.is_finite()
                && c.fondo.is_finite()
                && c.ancho > 0.0
                && c.alto > 0.0
                && c.fondo > 0.0
        };
        if !caja_valida(&p3.suelo) {
            errores
                .push("plataformas_3d.suelo debe tener posicion finita y tamano positivo".into());
        }
        if !caja_valida(&p3.meta) {
            errores.push("plataformas_3d.meta debe tener posicion finita y tamano positivo".into());
        }
        if p3.bloques.len() > 64 {
            errores.push("plataformas_3d.bloques no puede tener mas de 64 entradas".into());
        }
        if p3.bloques.iter().any(|c| !caja_valida(c)) {
            errores.push(
                "cada bloque de plataformas_3d debe tener posicion finita y tamano positivo".into(),
            );
        }
        if p3.monedas.len() > 64 {
            errores.push("plataformas_3d.monedas no puede tener mas de 64 entradas".into());
        }
        if p3
            .monedas
            .iter()
            .any(|m| !m.x.is_finite() || !m.y.is_finite() || !m.z.is_finite())
        {
            errores.push("cada moneda de plataformas_3d debe tener una posicion finita".into());
        }
        if !p3.inicio.x.is_finite() || !p3.inicio.y.is_finite() || !p3.inicio.z.is_finite() {
            errores.push("plataformas_3d.inicio debe tener una posicion finita".into());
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
pub(crate) struct ConfigJuego {
    pub(crate) datos: ConfigPartida,
    pub(crate) ruta: PathBuf,
    pub(crate) aviso: Option<String>,
}
impl Default for ConfigJuego {
    fn default() -> Self {
        Self::cargar(ruta_configuracion())
    }
}
impl ConfigJuego {
    pub(crate) fn cargar(ruta: PathBuf) -> Self {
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn oleada_7_tiene_al_menos_100_enemigos() {
        let config = ConfigPartida::default();
        assert_eq!(config.total_enemigos_oleada(1), 20);
        assert_eq!(config.total_enemigos_oleada(7), 110);
        assert_eq!(config.total_enemigos_oleada(8), 125);
        assert!(config.total_enemigos_oleada(7) >= 100);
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
}
