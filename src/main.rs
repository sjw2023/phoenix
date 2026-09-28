use bevy::prelude::*;

fn main() {
    App::new()
        .add_systems(Startup, setup)
        .add_plugins(DefaultPlugins)
        .add_systems(Update, (move_player, click_to_point, camera_follow))
        .run();
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct MoveTarget(Vec3);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
    ));
    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 16.0, 8.0),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 7.0, 14.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Player,
    ));
}

const SPEED: f32 = 5.0;

fn move_player(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &MoveTarget)>,
    time: Res<Time>,
) {
    for (entity, mut transform, target) in &mut query {
        let mut to_target = target.0 - transform.translation;
        to_target.y = 0.0;

        let distance = to_target.length();
        let step = SPEED * time.delta_secs();

        if distance <= step {
            transform.translation.x = target.0.x;
            transform.translation.z = target.0.z;
            commands.entity(entity).remove::<MoveTarget>();
            continue;
        }

        transform.translation += to_target / distance * step;
    }
}

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 12.0, 12.0);

fn camera_follow(
    player: Single<&Transform, With<Player>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    camera.translation = player.translation + CAMERA_OFFSET;
    camera.look_at(player.translation, Vec3::Y);
}
fn click_to_point(
    mouse: Res<ButtonInput<MouseButton>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    window: Single<&Window>,
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let (camera, camera_transform) = *camera;

    let Some(cursor) = window.cursor_position() else {
        return; // Pointer is outside the window
    };

    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return; // camera coudn't build a ray
    };

    let Some(point) = ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
    else {
        return; // ray never meets the ground
    };

    commands.entity(*player).insert(MoveTarget(point));
    info!("Clicked at {point:?}");
}
