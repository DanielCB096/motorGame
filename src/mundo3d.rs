//! Esquema visual 3D compartido por la arena 3D y las plataformas 3D:
//! cámara fija inclinada, luces/sombras, cubo primitivo y escala lógica.

use bevy::prelude::*;

use crate::comun::{MITAD_ALTO_ARENA, MITAD_ANCHO_ARENA};

pub(crate) const ESCALA_3D: f32 = 1.0 / 30.0;
pub(crate) const MITAD_ANCHO_3D: f32 = MITAD_ANCHO_ARENA * ESCALA_3D;
pub(crate) const MITAD_ALTO_3D: f32 = MITAD_ALTO_ARENA * ESCALA_3D;
pub(crate) const CAMARA_3D_POSICION: Vec3 = Vec3::new(0.0, 30.0, 28.0);
pub(crate) const CAMARA_3D_OBJETIVO: Vec3 = Vec3::new(0.0, 0.0, -0.4);

pub(crate) fn transform_camara_3d() -> Transform {
    Transform::from_translation(CAMARA_3D_POSICION).looking_at(CAMARA_3D_OBJETIVO, Vec3::Y)
}

pub(crate) fn crear_cubo(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    meshes.add(Cuboid::new(1.0, 1.0, 1.0))
}

/// Añade el mismo rig de luces que usa la arena 3D, marcando las entidades con
/// el componente del modo que las llama para que la limpieza las retire.
pub(crate) fn agregar_iluminacion<M: Component + Copy>(commands: &mut Commands, marcador: M) {
    commands.spawn((
        marcador,
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(6.0, 18.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        marcador,
        PointLight {
            color: Color::srgb(0.35, 0.72, 1.0),
            intensity: 1_800_000.0,
            range: 40.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-8.0, 7.0, -8.0),
    ));
}
