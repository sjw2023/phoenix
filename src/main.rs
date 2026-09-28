use bevy::prelude::*;

fn main() {
    App::new()
        .add_systems(Startup, setup)
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            (
                move_to_target,
                click_to_point,
                camera_follow,
                enemy_chase,
                player_attack,
                enemy_attack,
                death,
            ),
        )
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
        children![(
            Mesh3d(meshes.add(Cuboid::new(0.3, 0.3, 0.6))),
            MeshMaterial3d(materials.add(Color::srgb_u8(255, 200, 80))),
            Transform::from_xyz(0.0, 0.0, -0.7),
        )],
        Speed(5.0),
        Health(100.0),
        Damage(25.0),
        AttackTimer(Timer::from_seconds(0.8, TimerMode::Repeating)),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(220, 80, 80))),
        Transform::from_xyz(8.0, 0.5, -6.0),
        Enemy,
        Speed(3.0),
        Health(60.0),
        Damage(8.0),
        AttackTimer(Timer::from_seconds(1.2, TimerMode::Repeating)),
    ));
}

const SPEED: f32 = 5.0;

fn player_attack(
    time: Res<Time>,
    player: Single<(&Transform, &Damage, &mut AttackTimer), With<Player>>,
    mut enemies: Query<(&Transform, &mut Health), With<Enemy>>,
) {
    let (player_transform, damage, mut timer) = player.into_inner();
    timer.0.tick(time.delta());

    if !timer.0.just_finished() {
        return;
    }

    for (enemy_transform, mut health) in &mut enemies {
        let mut to_enemy = enemy_transform.translation - player_transform.translation;
        to_enemy.y = 0.0;

        if to_enemy.length() > ATTACK_RANGE {
            continue;
        }

        health.0 -= damage.0;
        info!("hit enemy -> {} HP", health.0);
    }
}

fn enemy_attack(
    time: Res<Time>,
    player: Single<(&Transform, &mut Health), With<Player>>,
    mut enemies: Query<(&Transform, &Damage, &mut AttackTimer), With<Enemy>>,
) {
    let (player_transform, mut health) = player.into_inner();

    for (enemy_transform, damage, mut timer) in &mut enemies {
        timer.0.tick(time.delta());

        let mut to_player = player_transform.translation - enemy_transform.translation;
        to_player.y = 0.0;

        if to_player.length() > ATTACK_RANGE || !timer.0.just_finished() {
            continue;
        }

        health.0 -= damage.0;
        info!("enemy hits you -> {} HP", health.0);
    }
}

fn death(mut commands: Commands, query: Query<(Entity, &Health, Option<&Player>)>) {
    for (entity, health, player) in query {
        if health.0 > 0.0 {
            continue;
        }
        if player.is_some() {
            info!("You Died");
            continue;
        }

        commands.entity(entity).despawn();
    }
}

fn move_to_target(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &MoveTarget, &Speed)>,
    time: Res<Time>,
) {
    for (entity, mut transform, target, speed) in &mut query {
        let mut to_target = target.0 - transform.translation;
        to_target.y = 0.0;

        let distance = to_target.length();
        let step = speed.0 * time.delta_secs();

        if distance <= step {
            transform.translation.x = target.0.x;
            transform.translation.z = target.0.z;
            commands.entity(entity).remove::<MoveTarget>();
            continue;
        }

        transform.look_to(to_target, Vec3::Y);
        transform.translation += to_target / distance * step;
    }
}

fn enemy_chase(
    mut commands: Commands,
    player: Single<&Transform, With<Player>>,
    enemies: Query<(Entity, &Transform), With<Enemy>>,
) {
    for (entity, transform) in &enemies {
        let mut to_player = player.translation - transform.translation;
        to_player.y = 0.0;

        if to_player.length() <= ATTACK_RANGE {
            commands.entity(entity).remove::<MoveTarget>();
            continue;
        }
        commands
            .entity(entity)
            .insert(MoveTarget(player.translation));
    }
}

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 12.0, 12.0);

fn camera_follow(
    player: Single<&Transform, With<Player>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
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

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Speed(f32);

const ATTACK_RANGE: f32 = 1.5;

#[derive(Component)]
struct Health(f32);
#[derive(Component)]
struct Damage(f32);
#[derive(Component)]
struct AttackTimer(Timer);
