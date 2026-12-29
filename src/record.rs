//! Récord máximo: lectura/escritura atómica, respaldo, versión y guardado diferido.

use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::io;
use std::io::Write;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use crate::comun::{EstadoJuego, Pausa};
use bevy::prelude::*;

pub(crate) const VERSION_GUARDADO: u32 = 1;
pub(crate) const GUARDADO_ESPERA: f32 = 0.3; // segundos de debounce antes de escribir el récord
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ErrorGuardado {
    NoExiste,
    Corrupto(String),
    VersionNueva(u32),
    Io(String),
}
#[derive(Resource)]
pub(crate) struct Record {
    pub(crate) maximo: u64,
    pub(crate) ruta: PathBuf,
    pub(crate) aviso: Option<String>,
    pub(crate) permite_guardar: bool,
    pub(crate) pendiente: bool,
    pub(crate) espera: f32,
    pub(crate) nuevo_en_partida: bool,
}
impl Default for Record {
    fn default() -> Self {
        Self::cargar(ruta_record())
    }
}
pub(crate) fn ruta_record() -> PathBuf {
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
pub(crate) fn ruta_con_sufijo(ruta: &Path, sufijo: &str) -> PathBuf {
    let mut nombre = ruta.as_os_str().to_os_string();
    nombre.push(sufijo);
    PathBuf::from(nombre)
}
/// Extrae un entero de un objeto JSON plano con claves `"version"` y `"record"`.
/// No es un parser JSON general: el formato es nuestro y solo contiene dos enteros.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn extraer_entero_json(texto: &str, clave: &str) -> Option<i64> {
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
pub(crate) fn leer_guardado(ruta: &Path) -> Result<u64, ErrorGuardado> {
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
pub(crate) fn escribir_guardado(ruta: &Path, record: u64) -> Result<(), String> {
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
    pub(crate) fn cargar(ruta: PathBuf) -> Self {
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

    pub(crate) fn anotar(&mut self, puntos: u64) {
        if self.permite_guardar && puntos > self.maximo {
            self.maximo = puntos;
            self.nuevo_en_partida = true;
            self.pendiente = true;
            self.espera = GUARDADO_ESPERA;
        }
    }

    pub(crate) fn escribir_pendiente(&mut self) {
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
pub(crate) fn guardar_record_si_toca(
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

/// Récord de mejor tiempo compartido por las plataformas 2D y 3D. Cada modo
/// tiene su propio recurso y archivo para no pisarse entre sí ni a la arena.
pub(crate) struct MejorTiempo {
    base: Record,
    pub(crate) nuevo_en_partida: bool,
    nombre: &'static str,
}
impl MejorTiempo {
    fn cargar(ruta: PathBuf, nombre: &'static str) -> Self {
        Self {
            base: Record::cargar(ruta),
            nuevo_en_partida: false,
            nombre,
        }
    }
    pub(crate) fn mejor_tiempo_ms(&self) -> u64 {
        self.base.maximo
    }
    pub(crate) fn aviso(&self) -> Option<&str> {
        self.base.aviso.as_deref()
    }
    /// Devuelve `true` si el tiempo es un nuevo mejor tiempo. Un tiempo 0 en
    /// disco significa "sin récord"; el menor tiempo gana.
    pub(crate) fn registrar_tiempo(&mut self, tiempo_ms: u64) -> bool {
        if !self.base.permite_guardar || (self.base.maximo != 0 && tiempo_ms >= self.base.maximo) {
            return false;
        }
        self.base.maximo = tiempo_ms;
        self.nuevo_en_partida = true;
        match escribir_guardado(&self.base.ruta, tiempo_ms) {
            Ok(()) => {
                self.base.aviso = None;
                info!(
                    "Record de {} guardado: {} ms en {}",
                    self.nombre,
                    tiempo_ms,
                    self.base.ruta.display()
                );
            }
            Err(e) => {
                self.base.aviso = Some(format!("No se pudo guardar el record de {}.", self.nombre));
                error!("No se pudo guardar el record de {}: {e}", self.nombre);
            }
        }
        true
    }
}
#[derive(Resource)]
pub(crate) struct RecordPlataformas {
    base: MejorTiempo,
}
impl Default for RecordPlataformas {
    fn default() -> Self {
        Self::cargar(ruta_record_plataformas())
    }
}
impl Deref for RecordPlataformas {
    type Target = MejorTiempo;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}
impl DerefMut for RecordPlataformas {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}
pub(crate) fn ruta_record_plataformas() -> PathBuf {
    if let Some(ruta) = std::env::var_os("ARENA_BEVY_RECORD_PLATAFORMAS_FILE")
        && !ruta.is_empty()
    {
        return PathBuf::from(ruta);
    }
    if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA"))
        && !base.is_empty()
    {
        return PathBuf::from(base)
            .join("ArenaBevy")
            .join("record_plataformas.json");
    }
    PathBuf::from("arena_bevy_record_plataformas.json")
}
impl RecordPlataformas {
    pub(crate) fn cargar(ruta: PathBuf) -> Self {
        Self {
            base: MejorTiempo::cargar(ruta, "plataformas"),
        }
    }
}
#[derive(Resource)]
pub(crate) struct RecordPlataformas3d {
    base: MejorTiempo,
}
impl Default for RecordPlataformas3d {
    fn default() -> Self {
        Self::cargar(ruta_record_plataformas_3d())
    }
}
impl Deref for RecordPlataformas3d {
    type Target = MejorTiempo;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}
impl DerefMut for RecordPlataformas3d {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}
pub(crate) fn ruta_record_plataformas_3d() -> PathBuf {
    if let Some(ruta) = std::env::var_os("ARENA_BEVY_RECORD_PLATAFORMAS_3D_FILE")
        && !ruta.is_empty()
    {
        return PathBuf::from(ruta);
    }
    if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA"))
        && !base.is_empty()
    {
        return PathBuf::from(base)
            .join("ArenaBevy")
            .join("record_plataformas_3d.json");
    }
    PathBuf::from("arena_bevy_record_plataformas_3d.json")
}
impl RecordPlataformas3d {
    pub(crate) fn cargar(ruta: PathBuf) -> Self {
        Self {
            base: MejorTiempo::cargar(ruta, "plataformas 3D"),
        }
    }
}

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

    #[test]
    fn record_plataformas_guarda_el_menor_tiempo() {
        let ruta = ruta_prueba("plataformas");
        limpiar_guardado(&ruta);
        let mut record = RecordPlataformas::cargar(ruta.clone());
        assert_eq!(record.mejor_tiempo_ms(), 0);
        assert!(record.registrar_tiempo(2500));
        assert_eq!(record.mejor_tiempo_ms(), 2500);
        assert!(record.nuevo_en_partida);
        record.nuevo_en_partida = false;
        assert!(!record.registrar_tiempo(3000));
        assert_eq!(record.mejor_tiempo_ms(), 2500);
        assert!(!record.nuevo_en_partida);
        assert!(record.registrar_tiempo(2000));
        assert_eq!(record.mejor_tiempo_ms(), 2000);
        assert!(record.nuevo_en_partida);
        let recargado = RecordPlataformas::cargar(ruta.clone());
        assert_eq!(recargado.mejor_tiempo_ms(), 2000);
        assert!(!recargado.nuevo_en_partida);
        limpiar_guardado(&ruta);
    }

    #[test]
    fn record_plataformas_3d_guarda_el_menor_tiempo() {
        let ruta = ruta_prueba("plataformas_3d");
        limpiar_guardado(&ruta);
        let mut record = RecordPlataformas3d::cargar(ruta.clone());
        assert_eq!(record.mejor_tiempo_ms(), 0);
        assert!(record.registrar_tiempo(4000));
        assert_eq!(record.mejor_tiempo_ms(), 4000);
        assert!(record.nuevo_en_partida);
        record.nuevo_en_partida = false;
        assert!(!record.registrar_tiempo(4500));
        assert!(!record.nuevo_en_partida);
        assert!(record.registrar_tiempo(3500));
        assert_eq!(record.mejor_tiempo_ms(), 3500);
        let recargado = RecordPlataformas3d::cargar(ruta.clone());
        assert_eq!(recargado.mejor_tiempo_ms(), 3500);
        limpiar_guardado(&ruta);
    }
}
