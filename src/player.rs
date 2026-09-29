use crate::combat::{AttackTimer, Damage, Health, PlayerDied};
use crate::game_state::{AppState, DeathMode};
use crate::movement::{MoveTarget, Speed};
use bevy::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), player_spawn)
            .add_systems(
                Update,
                (click_to_point, keyboard_move, handle_player_death)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

pub const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0.5, 0.0);
#[derive(Component)]
pub struct Player;

fn handle_player_death(
    mut commands: Commands,
    mut died: MessageReader<PlayerDied>,
    mode: Res<DeathMode>,
    mut next_state: ResMut<NextState<AppState>>,
    player: Single<(Entity, &mut Health, &mut Transform), With<Player>>,
) {
    if died.is_empty() {
        return;
    }
    died.clear();

    let (entity, mut health, mut transform) = player.into_inner();

    match *mode {
        DeathMode::Softcore => {
            health.current = health.max;
            *transform = Transform::from_translation(PLAYER_SPAWN);
            commands.entity(entity).remove::<MoveTarget>();
            info!("Respawned");
        }
        DeathMode::Hardcore | DeathMode::Retry => {
            next_state.set(AppState::GameOver);
            info!("You Died")
        }
    }
}

fn player_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Player,
        children![(
            Mesh3d(meshes.add(Cuboid::new(0.3, 0.3, 0.6))),
            MeshMaterial3d(materials.add(Color::srgb_u8(255, 200, 80))),
            Transform::from_xyz(0.0, 0.0, -0.7),
        )],
        Speed(5.0),
        Health {
            current: 100.0,
            max: 100.0,
        },
        Damage(25.0),
        AttackTimer(Timer::from_seconds(0.8, TimerMode::Repeating)),
    ));
}

fn keyboard_move(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut commands: Commands,
    player: Single<(Entity, &mut Transform, &Speed), With<Player>>,
) {
    let (entity, mut transform, speed) = player.into_inner();

    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction.z += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }

    let Ok(direction) = Dir3::new(direction) else {
        return;
    };

    commands.entity(entity).remove::<MoveTarget>();
    transform.look_to(direction, Vec3::Y);
    transform.translation += direction * speed.0 * time.delta_secs();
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
