//! Interfaz y presentación: menú, HUD, pausa, derrota, controles, botones y FPS.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button as BotonWidget};

use crate::comun::{EstadoJuego, Oleada, Particula, Pausa, Puntaje, SaludJugador};
use crate::config::ConfigJuego;
use crate::record::Record;

pub(crate) const INTERVALO_FPS: f32 = 1.0;
#[derive(Component, Clone, Copy)]
pub(crate) enum Pantalla {
    Hud,
    Pista,
    Menu,
    Pausa,
    Derrota,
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
pub(crate) fn actualizar_textos(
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
