//! A simple 3D scene to demonstrate mesh picking.
//!
//! [`bevy::picking::backend`] provides an API for adding picking hit tests to any entity. To get
//! started with picking 3d meshes, the [`MeshPickingPlugin`] is provided as a simple starting
//! point, especially useful for debugging. For your game, you may want to use a 3d picking backend
//! provided by your physics engine, or a picking shader, depending on your specific use case.
//!
//! [`bevy::picking`] allows you to compose backends together to make any entity on screen pickable
//! with pointers, regardless of how that entity is rendered. For example, `bevy_ui` and
//! `bevy_sprite` provide their own picking backends that can be enabled at the same time as this
//! mesh picking backend. This makes it painless to deal with cases like the UI or sprites blocking
//! meshes underneath them, or vice versa.
//!
//! If you want to build more complex interactions than afforded by the provided pointer events, you
//! may want to use [`MeshRayCast`] or a full physics engine with raycasting capabilities.
//!
//! By default, the mesh picking plugin will raycast against all entities, which is especially
//! useful for debugging. If you want mesh picking to be opt-in, you can set
//! [`MeshPickingSettings::require_markers`] to `true` and add a [`Pickable`] component to the
//! desired camera and target entities.

use std::{
    f32::consts::PI,
    sync::{Arc, RwLock},
};

use bevy::{color::palettes::tailwind::*, picking::pointer::PointerInteraction, prelude::*};
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin};

use crate::{
    bevy_machine::{BevyPnpCamera, BevyPnpHead, BevyPnpNozzle, IKAlignTo, PickObject},
    traits::{AnchoredPosition, Camera, GlobalAnchor, Head, Intrinsics, Locatable, Nozzle},
};

mod bevy_machine;
// pub mod math;
pub mod traits;

fn main() {
    App::new()
        // MeshPickingPlugin is not a default plugin
        .add_plugins((DefaultPlugins, MeshPickingPlugin, PanOrbitCameraPlugin))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (
                draw_mesh_intersections,
                toggle_camera_controls_system,
                rotate,
                update_head.after(rotate),
                align_ik.after(rotate),
                update_camera.after(update_head),
                update_nozzle.after(update_head),
                update_pickobject.after(update_nozzle),
            ),
        )
        .run();
}

/// A marker component for our shapes so we can query them separately from the ground plane.
#[derive(Component)]
struct Shape;

const SHAPES_X_EXTENT: f32 = 14.0;
const EXTRUSION_X_EXTENT: f32 = 16.0;
const Z_EXTENT: f32 = 5.0;

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Set up the materials.
    let white_matl = materials.add(Color::WHITE);
    let ground_matl = materials.add(Color::from(GRAY_300));
    let hover_matl = materials.add(Color::from(CYAN_300));
    let pressed_matl = materials.add(Color::from(YELLOW_300));

    let mut head = BevyPnpHead::new(-5.0..=600., -5.0..=650.);

    let camera = BevyPnpCamera {
        transform: GlobalAnchor::new(RwLock::new(
            AnchoredPosition::new((Vec3::new(0., 0., -5.), Quat::IDENTITY.into()))
                .with_parent(head.transform.clone()),
        )),
        intrinsics: Intrinsics::default(),
        last_capture: crate::traits::Image::empty(),
    };

    let cam_tf = camera.position().read().unwrap().global_transform();
    let camera_mesh = meshes.add(ConicalFrustum::default());
    let camera_id = commands
        .spawn((
            Mesh3d(camera_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::from(cam_tf),
            camera,
        ))
        .id();

    head.cameras.push(camera_id);

    let nozzle = BevyPnpNozzle {
        transform: GlobalAnchor::new(RwLock::new(
            AnchoredPosition::new((Vec3::new(10., 0., -5.), Quat::IDENTITY.into()))
                .with_parent(head.transform.clone()),
        )),
        z_range: -35.0..=0.0,
    };

    let nested_nozzle = BevyPnpNozzle {
        transform: GlobalAnchor::new(RwLock::new(
            AnchoredPosition::new((Vec3::new(10., 0., -5.), Quat::IDENTITY.into()))
                .with_parent(nozzle.transform.clone()),
        )),
        z_range: -35.0..=0.0,
    };

    let nozzle_tf = nozzle.position().read().unwrap().global_transform();
    let nozzle_mesh = meshes.add(Cuboid::default());
    let nozzle_id = commands
        .spawn((
            Mesh3d(nozzle_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::from(nozzle_tf),
            nozzle,
        ))
        .id();

    let nn_gtf = nested_nozzle.position().read().unwrap().global_transform();
    let nn_tf = nested_nozzle.transform.clone();
    let nested_nozzle_mesh = meshes.add(Cuboid::default());
    let nested_nozzle_id = commands
        .spawn((
            Mesh3d(nested_nozzle_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::from(nn_gtf),
            nested_nozzle,
        ))
        .id();

    head.nozzles.push(nested_nozzle_id);
    head.nozzles.push(nozzle_id);

    let head_tf = head.position().read().unwrap().global_transform();
    let head_mesh = meshes.add(Cuboid::default());
    let head_id = commands
        .spawn((
            Mesh3d(head_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::from(head_tf),
            head,
            Shape,
        ))
        .id();

    let target_position = Arc::new(RwLock::new(AnchoredPosition::new((
        Vec3::new(4., 8., 1.),
        Quat::from_euler(EulerRot::XYZ, 0., PI / 2., PI / 2.).into(),
    ))));

    let pick_object_mesh = meshes.add(Capsule3d::new(1., 2.));
    let pick_object_id = commands
        .spawn((
            Mesh3d(pick_object_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::IDENTITY,
            PickObject {
                transform: Arc::new(RwLock::new(
                    AnchoredPosition::new((
                        Vec3::new(1., 0.5, -2.),
                        Quat::from_rotation_z(PI / 2.).into(),
                    ))
                    .with_parent(nn_tf),
                )),
            },
            IKAlignTo {
                target: target_position.clone(),
                epoch: 0,
            },
        ))
        .id();

    let target_object_mesh = meshes.add(Capsule3d::new(1., 2.));
    let target_object_id = commands
        .spawn((
            Mesh3d(target_object_mesh),
            MeshMaterial3d(white_matl.clone()),
            Transform::IDENTITY,
            PickObject {
                transform: target_position,
            },
        ))
        .id();

    // Ground
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0).subdivisions(10))),
        MeshMaterial3d(ground_matl.clone()),
        Pickable::IGNORE, // Disable picking for the ground plane.
    ));

    // Light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            intensity: 10_000_000.,
            range: 100.0,
            shadow_depth_bias: 0.2,
            ..default()
        },
        Transform::from_xyz(8.0, 16.0, 8.0),
    ));

    // Camera
    // commands.spawn((
    //     Camera3d::default(),
    //     Transform::from_xyz(0.0, 7., 14.0).looking_at(Vec3::new(0., 1., 0.), Vec3::Y),
    // ));
    //
    commands.spawn((
        Transform::from_xyz(0.0, 7., 14.0).looking_at(Vec3::new(0., 1., 0.), Vec3::Y),
        PanOrbitCamera::default(),
    ));

    // Instructions
    // commands.spawn((
    //     Text::new("Hover over the shapes to pick them\nDrag to rotate"),
    //     Node {
    //         position_type: PositionType::Absolute,
    //         top: Val::Px(12.0),
    //         left: Val::Px(12.0),
    //         ..default()
    //     },
    // ));
}

/// Updates Pnp Camera positions based on internal state
fn update_camera(mut query: Query<(&BevyPnpCamera, &mut Transform)>, time: Res<Time>) {
    for (camera, mut transform) in query.iter_mut() {
        let new_transform = camera.transform.read().unwrap().global_transform();
        *transform = new_transform.into();
    }
}

fn update_pickobject(mut query: Query<(&PickObject, &mut Transform)>, time: Res<Time>) {
    for (camera, mut transform) in query.iter_mut() {
        let new_transform = camera.transform.read().unwrap().global_transform();
        *transform = new_transform.into();
    }
}

fn align_ik(mut query: Query<(&mut PickObject, &mut IKAlignTo)>, time: Res<Time>) {
    if time.elapsed().as_secs() % 2 == 1 {
        for (pick_object, mut target) in query.iter_mut() {
            if (target.epoch as u64) < ((time.elapsed().as_secs() + 1) / 2) {
                let global_target = target.target.read().unwrap().global_transform();
                let new_parent_transform = pick_object
                    .transform
                    .read()
                    .unwrap()
                    .inverse_parent(global_target);

                pick_object
                    .transform
                    .read()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .write()
                    .unwrap()
                    .local_transform = new_parent_transform;

                let pick_global = pick_object.transform.read().unwrap().global_transform();
                let parent_global = pick_object
                    .transform
                    .read()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .read()
                    .unwrap()
                    .global_transform();

                println!(
                    "Parent transform {:?}\n actual parent {:?}\n actual {:?}\n target: {:?}",
                    new_parent_transform, parent_global, pick_global, global_target
                );

                // todo!("Change pick_object.transform.parent to correct position");
                target.epoch += 1;
            }
        }
    }
}

/// Updates Pnp nozzle positions based on internal state
fn update_nozzle(mut query: Query<(&BevyPnpNozzle, &mut Transform)>, time: Res<Time>) {
    for (nozzle, mut transform) in query.iter_mut() {
        {
            // Rotate
            let mut noz_tf = nozzle.transform.write().unwrap();
            noz_tf.local_transform.rotation = noz_tf
                .local_transform
                .rotation
                .mul_quat(Quat::from_rotation_y(PI / 64. * time.delta_secs()).into())
                .normalize();
        }

        {
            // Update bevy
            let new_transform = nozzle.transform.read().unwrap().global_transform();
            *transform = new_transform.into();
        }
    }
}

/// [test] Update head position (bevy -> internal)
fn update_head(mut query: Query<(&BevyPnpHead, &Transform)>, time: Res<Time>) {
    for (head, transform) in query.iter_mut() {
        let mut to_update = head.transform.write().unwrap();
        to_update.local_transform = (*transform).into();
    }
}

fn toggle_camera_controls_system(
    key_input: Res<ButtonInput<KeyCode>>,
    mut pan_orbit_query: Query<&mut PanOrbitCamera>,
) {
    if key_input.just_pressed(KeyCode::KeyT) {
        for mut pan_orbit in pan_orbit_query.iter_mut() {
            pan_orbit.enabled = !pan_orbit.enabled;
        }
    }
}

/// Returns an observer that updates the entity's material to the one specified.
fn update_material_on<E>(
    new_material: Handle<StandardMaterial>,
) -> impl Fn(Trigger<E>, Query<&mut MeshMaterial3d<StandardMaterial>>) {
    // An observer closure that captures `new_material`. We do this to avoid needing to write four
    // versions of this observer, each triggered by a different event and with a different hardcoded
    // material. Instead, the event type is a generic, and the material is passed in.
    move |trigger, mut query| {
        if let Ok(mut material) = query.get_mut(trigger.target()) {
            material.0 = new_material.clone();
        }
    }
}

/// A system that draws hit indicators for every pointer.
fn draw_mesh_intersections(pointers: Query<&PointerInteraction>, mut gizmos: Gizmos) {
    for (point, normal) in pointers
        .iter()
        .filter_map(|interaction| interaction.get_nearest_hit())
        .filter_map(|(_entity, hit)| hit.position.zip(hit.normal))
    {
        gizmos.sphere(point, 0.05, RED_500);
        gizmos.arrow(point, point + normal.normalize() * 0.5, PINK_100);
    }
}

/// A system that rotates all shapes.
fn rotate(mut query: Query<&mut Transform, With<Shape>>, time: Res<Time>) {
    for mut transform in &mut query {
        transform.rotate_y(time.delta_secs() / 32.);
    }
}

/// An observer to rotate an entity when it is dragged
fn rotate_on_drag(drag: Trigger<Pointer<Drag>>, mut transforms: Query<&mut Transform>) {
    let mut transform = transforms.get_mut(drag.target()).unwrap();
    transform.rotate_y(drag.delta.x * 0.02);
    transform.rotate_x(drag.delta.y * 0.02);
}
