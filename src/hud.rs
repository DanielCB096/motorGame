//! Interfaz y presentación: menú, HUD, pausa, derrota, controles, botones y FPS.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button as BotonWidget};

use crate::comun::{EstadoJuego, Oleada, Particula, Pausa, Puntaje, SaludJugador};
use crate::config::ConfigJuego;
use crate::plataformas_comun::{ProgresoPlataformas, formatear_tiempo, formatear_tiempo_ms};
use crate::record::{Record, RecordPlataformas, RecordPlataformas3d};

pub(crate) const INTERVALO_FPS: f32 = 1.0;
const PISTA_ARENA: &str =
    "WASD/flechas: mover  |  raton: apuntar  |  clic o Espacio: disparar  |  Esc/P: pausa";
const PISTA_PLATAFORMAS: &str =
    "A/D o flechas: mover  |  Espacio/W/arriba: saltar  |  Esc/P: pausa";
const PISTA_PLATAFORMAS_3D: &str =
    "WASD/flechas: mover en el plano  |  Espacio: saltar  |  Esc/P: pausa";
#[derive(Component, Clone, Copy)]
pub(crate) enum Pantalla {
    Hud,
    Pista,
    Menu,
    Pausa,
    Derrota,
    FinPlataformas,
}
#[derive(Component, Clone, Copy)]
pub(crate) enum CampoTexto {
    Vida,
    Oleada,
    Puntos,
    RecordMenu,
    AvisoMenu,
    Derrota,
    NuevoRecord,
    Pausa,
    Pista,
    FinPlataformas,
    NuevoRecordPlataformas,
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccionBoton {
    Jugar,
    Escena3d,
    Reanudar,
    VolverAlMenu,
    Reintentar,
}
impl AccionBoton {
    pub(crate) fn es_primaria(self) -> bool {
        matches!(
            self,
            AccionBoton::Jugar | AccionBoton::Reanudar | AccionBoton::Reintentar
        )
    }
}
#[derive(Resource, Default)]
pub(crate) struct ContadorFps {
    pub(crate) tiempo: f32,
    pub(crate) fotogramas: u32,
    pub(crate) ultimo: f32,
}
#[derive(Resource, Default)]
pub(crate) struct UltimoTitulo(String);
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
pub(crate) fn crear_interfaz(commands: &mut Commands) {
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
                Text::new(PISTA_ARENA),
                TextFont::from_font_size(17.0),
                TextColor(Color::srgb(0.64, 0.71, 0.83)),
                sombra,
                CampoTexto::Pista,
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
                Text::new("Tranche 10 - Arena 2D + arena 3D + plataformas 2D/3D"),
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
                Text::new("WASD/flechas: mover  |  raton: apuntar  |  clic izq. o Espacio: disparar\nJUGAR (2D), ARENA 3D (oleadas) o P: plataformas (salta y junta monedas)\nEsc/P: pausa  |  Mando: stick izquierdo/derecho, Sur o Start"),
                TextFont::from_font_size(19.0),
                TextColor(Color::srgb(0.72, 0.79, 0.90)),
                sombra,
            ));
            menu.spawn((
                Text::new("Enter / Espacio: jugar 2D  |  3: arena 3D  |  P: plataformas 2D  |  4: plataformas 3D"),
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

    // --- Fin del nivel de plataformas ---
    commands
        .spawn((
            Pantalla::FinPlataformas,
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
            BackgroundColor(Color::srgba(0.012, 0.040, 0.028, 0.88)),
        ))
        .with_children(|fin| {
            fin.spawn((
                Text::new("NIVEL COMPLETADO"),
                TextFont::from_font_size(64.0),
                TextColor(Color::srgb(0.45, 0.95, 0.55)),
                sombra,
            ));
            fin.spawn((
                Text::new("Tiempo 00:00.0 | Monedas 0/5 | Mejor --"),
                TextFont::from_font_size(28.0),
                TextColor(Color::srgb(0.93, 0.95, 1.0)),
                sombra,
                CampoTexto::FinPlataformas,
            ));
            fin.spawn((
                Text::new(""),
                TextFont::from_font_size(32.0),
                TextColor(Color::srgb(1.0, 0.82, 0.42)),
                sombra,
                CampoTexto::NuevoRecordPlataformas,
            ));
            boton_ui!(fin, "REINTENTAR", AccionBoton::Reintentar);
            boton_ui!(fin, "VOLVER AL MENU", AccionBoton::VolverAlMenu);
            fin.spawn((
                Text::new("R / Enter: reintentar"),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.72, 0.79, 0.90)),
                sombra,
            ));
        });
}
pub(crate) fn controlar_entrada(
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
            if teclas.just_pressed(KeyCode::KeyP) {
                siguiente.set(EstadoJuego::Plataformas);
            } else if teclas.just_pressed(KeyCode::Digit4) || teclas.just_pressed(KeyCode::Numpad4)
            {
                siguiente.set(EstadoJuego::Plataformas3d);
            } else if teclas.just_pressed(KeyCode::Digit3) || teclas.just_pressed(KeyCode::Numpad3)
            {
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
        EstadoJuego::Plataformas | EstadoJuego::Plataformas3d => {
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
        EstadoJuego::FinPlataformas => {
            if teclas.just_pressed(KeyCode::KeyR)
                || teclas.just_pressed(KeyCode::Enter)
                || teclas.just_pressed(KeyCode::NumpadEnter)
                || mando_confirmar
            {
                siguiente.set(EstadoJuego::Plataformas);
            }
        }
        EstadoJuego::FinPlataformas3d => {
            if teclas.just_pressed(KeyCode::KeyR)
                || teclas.just_pressed(KeyCode::Enter)
                || teclas.just_pressed(KeyCode::NumpadEnter)
                || mando_confirmar
            {
                siguiente.set(EstadoJuego::Plataformas3d);
            }
        }
    }
}
/// Observador de los botones UI (widget `bevy::ui_widgets::Button`).
pub(crate) fn al_activar_boton(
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
        (EstadoJuego::Plataformas, AccionBoton::Reanudar) if pausa.activa => {
            pausa.activa = false;
        }
        (EstadoJuego::Plataformas3d, AccionBoton::Reanudar) if pausa.activa => {
            pausa.activa = false;
        }
        (EstadoJuego::Plataformas, AccionBoton::VolverAlMenu) if pausa.activa => {
            siguiente.set(EstadoJuego::Menu);
        }
        (EstadoJuego::Plataformas3d, AccionBoton::VolverAlMenu) if pausa.activa => {
            siguiente.set(EstadoJuego::Menu);
        }
        (EstadoJuego::FinPlataformas, AccionBoton::Reintentar) => {
            siguiente.set(EstadoJuego::Plataformas);
        }
        (EstadoJuego::FinPlataformas, AccionBoton::VolverAlMenu) => {
            siguiente.set(EstadoJuego::Menu);
        }
        (EstadoJuego::FinPlataformas3d, AccionBoton::Reintentar) => {
            siguiente.set(EstadoJuego::Plataformas3d);
        }
        (EstadoJuego::FinPlataformas3d, AccionBoton::VolverAlMenu) => {
            siguiente.set(EstadoJuego::Menu);
        }
        _ => {}
    }
}
pub(crate) fn actualizar_pantallas(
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
                    | EstadoJuego::Plataformas
                    | EstadoJuego::FinPlataformas
                    | EstadoJuego::Plataformas3d
                    | EstadoJuego::FinPlataformas3d
            ),
            Pantalla::Pista => matches!(
                estado.get(),
                EstadoJuego::Jugando
                    | EstadoJuego::Escena3d
                    | EstadoJuego::Derrota
                    | EstadoJuego::Derrota3d
                    | EstadoJuego::Plataformas
                    | EstadoJuego::Plataformas3d
            ),
            Pantalla::Menu => *estado.get() == EstadoJuego::Menu,
            Pantalla::Pausa => {
                matches!(
                    estado.get(),
                    EstadoJuego::Jugando
                        | EstadoJuego::Escena3d
                        | EstadoJuego::Plataformas
                        | EstadoJuego::Plataformas3d
                ) && pausa.activa
            }
            Pantalla::Derrota => {
                matches!(estado.get(), EstadoJuego::Derrota | EstadoJuego::Derrota3d)
            }
            Pantalla::FinPlataformas => matches!(
                estado.get(),
                EstadoJuego::FinPlataformas | EstadoJuego::FinPlataformas3d
            ),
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
#[allow(clippy::too_many_arguments)]
pub(crate) fn actualizar_textos(
    estado: Res<State<EstadoJuego>>,
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    config: Res<ConfigJuego>,
    record: Res<Record>,
    progreso: Res<ProgresoPlataformas>,
    record_plataformas: Res<RecordPlataformas>,
    record_plataformas_3d: Res<RecordPlataformas3d>,
    mut textos: Query<(&mut Text, &CampoTexto)>,
) {
    let es_plataformas = matches!(
        estado.get(),
        EstadoJuego::Plataformas
            | EstadoJuego::FinPlataformas
            | EstadoJuego::Plataformas3d
            | EstadoJuego::FinPlataformas3d
    );
    let es_plataformas_3d = matches!(
        estado.get(),
        EstadoJuego::Plataformas3d | EstadoJuego::FinPlataformas3d
    );
    let es_fin_plataformas = matches!(
        estado.get(),
        EstadoJuego::FinPlataformas | EstadoJuego::FinPlataformas3d
    );
    let record_mejor = if es_plataformas_3d {
        record_plataformas_3d.mejor_tiempo_ms()
    } else {
        record_plataformas.mejor_tiempo_ms()
    };
    let mejor = if record_mejor == 0 {
        "--".to_string()
    } else {
        formatear_tiempo_ms(record_mejor)
    };
    for (mut texto, campo) in &mut textos {
        let nuevo = match campo {
            CampoTexto::Vida if es_plataformas => {
                format!("TIEMPO {}", formatear_tiempo(progreso.tiempo))
            }
            CampoTexto::Vida => format!("VIDA {:03}/{:03}", salud.actual, salud.maxima),
            CampoTexto::Oleada if es_plataformas => {
                format!("MONEDAS {}/{}", progreso.monedas, progreso.total_monedas)
            }
            CampoTexto::Oleada => format!(
                "OLEADA {} | ENEMIGOS {}",
                oleada.numero,
                oleada.vivos + oleada.por_generar
            ),
            CampoTexto::Puntos if es_plataformas => format!("MEJOR {mejor}"),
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
                if let Some(aviso) = record_plataformas.aviso() {
                    avisos.push(aviso.to_string());
                }
                if let Some(aviso) = record_plataformas_3d.aviso() {
                    avisos.push(aviso.to_string());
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
            CampoTexto::Pausa if es_plataformas => format!(
                "Tiempo {} | Monedas {}/{} | Mejor {}",
                formatear_tiempo(progreso.tiempo),
                progreso.monedas,
                progreso.total_monedas,
                mejor
            ),
            CampoTexto::Pausa => format!(
                "Oleada {} | Puntos {} | Record {}",
                oleada.numero, puntaje.0, record.maximo
            ),
            CampoTexto::Pista => {
                if es_plataformas_3d {
                    PISTA_PLATAFORMAS_3D.into()
                } else if es_plataformas {
                    PISTA_PLATAFORMAS.into()
                } else {
                    PISTA_ARENA.into()
                }
            }
            CampoTexto::FinPlataformas => format!(
                "Tiempo {} | Monedas {}/{} | Mejor {}",
                formatear_tiempo(progreso.tiempo),
                progreso.monedas,
                progreso.total_monedas,
                mejor
            ),
            CampoTexto::NuevoRecordPlataformas => {
                let nuevo = if es_plataformas_3d {
                    record_plataformas_3d.nuevo_en_partida
                } else {
                    record_plataformas.nuevo_en_partida
                };
                if nuevo && es_fin_plataformas {
                    "NUEVO RECORD".into()
                } else {
                    String::new()
                }
            }
        };
        if texto.0 != nuevo {
            texto.0 = nuevo;
        }
    }
}
pub(crate) fn actualizar_botones(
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
pub(crate) fn mostrar_fps(
    tiempo: Res<Time>,
    mut contador: ResMut<ContadorFps>,
    estado: Res<State<EstadoJuego>>,
    pausa: Res<Pausa>,
    salud: Res<SaludJugador>,
    oleada: Res<Oleada>,
    puntaje: Res<Puntaje>,
    record: Res<Record>,
    progreso: Res<ProgresoPlataformas>,
    record_plataformas: Res<RecordPlataformas>,
    record_plataformas_3d: Res<RecordPlataformas3d>,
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
            (EstadoJuego::Plataformas, true) => "pausa_plataformas",
            (EstadoJuego::Plataformas, false) => "plataformas",
            (EstadoJuego::FinPlataformas, _) => "fin_plataformas",
            (EstadoJuego::Plataformas3d, true) => "pausa_plataformas3d",
            (EstadoJuego::Plataformas3d, false) => "plataformas3d",
            (EstadoJuego::FinPlataformas3d, _) => "fin_plataformas3d",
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
            "Arena Bevy · Tranche 10 · MENU · RECORD {} · {:.0} FPS",
            record.maximo, contador.ultimo
        ),
        (EstadoJuego::Jugando, true) => format!(
            "Arena Bevy · Tranche 10 · PAUSA · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Jugando, false) => format!(
            "Arena Bevy · Tranche 10 · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Escena3d, true) => format!(
            "Arena Bevy · Tranche 10 · PAUSA 3D · O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Escena3d, false) => format!(
            "Arena Bevy · Tranche 10 · 3D O{} E{} · {:.0} FPS",
            oleada.numero, oleada.vivos, contador.ultimo
        ),
        (EstadoJuego::Derrota, _) => format!(
            "Arena Bevy · Tranche 10 · DERROTA · {} pts · RECORD {}{}",
            puntaje.0,
            record.maximo,
            if record.nuevo_en_partida {
                " · NUEVO RECORD"
            } else {
                ""
            }
        ),
        (EstadoJuego::Derrota3d, _) => format!(
            "Arena Bevy · Tranche 10 · DERROTA 3D · {} pts · RECORD {}{}",
            puntaje.0,
            record.maximo,
            if record.nuevo_en_partida {
                " · NUEVO RECORD"
            } else {
                ""
            }
        ),
        (EstadoJuego::Plataformas, true) => format!(
            "Arena Bevy · Tranche 10 · PAUSA PLATAFORMAS · {:.0} FPS",
            contador.ultimo
        ),
        (EstadoJuego::Plataformas, false) => format!(
            "Arena Bevy · Tranche 10 · PLATAFORMAS · {:.0} FPS",
            contador.ultimo
        ),
        (EstadoJuego::FinPlataformas, _) => format!(
            "Arena Bevy · Tranche 10 · NIVEL COMPLETADO · {} · {}/{} monedas · MEJOR {}",
            formatear_tiempo(progreso.tiempo),
            progreso.monedas,
            progreso.total_monedas,
            formatear_tiempo_ms(record_plataformas.mejor_tiempo_ms())
        ),
        (EstadoJuego::Plataformas3d, true) => format!(
            "Arena Bevy · Tranche 10 · PAUSA PLATAFORMAS 3D · {:.0} FPS",
            contador.ultimo
        ),
        (EstadoJuego::Plataformas3d, false) => format!(
            "Arena Bevy · Tranche 10 · PLATAFORMAS 3D · {:.0} FPS",
            contador.ultimo
        ),
        (EstadoJuego::FinPlataformas3d, _) => format!(
            "Arena Bevy · Tranche 10 · NIVEL 3D COMPLETADO · {} · {}/{} monedas · MEJOR {}",
            formatear_tiempo(progreso.tiempo),
            progreso.monedas,
            progreso.total_monedas,
            formatear_tiempo_ms(record_plataformas_3d.mejor_tiempo_ms())
        ),
    };
    if titulo_anterior.0 != titulo {
        titulo_anterior.0 = titulo.clone();
        ventana.title = titulo;
    }
}
