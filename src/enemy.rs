use crate::combat::{ATTACK_RANGE, AttackTimer, Damage, EnemyDied, Health, Hit};
use crate::game_state::AppState;
use crate::movement::{MoveTarget, Speed};
use crate::player::Player;
use bevy::prelude::*;

const BURST_COUNT: usize = 12;
const BURST_SPEED: f32 = 6.0;
const BURST_SECONDS: f32 = 0.5;
const BURST_GRAVITY: f32 = 14.0;
const BURST_SHRINK: f32 = 2.0;
const SEPARATION_STRENGTH: f32 = 4.0;
const SEPARATION_RADIUS: f32 = 1.2;
const FLASH_SECONDS: f32 = 0.12;
const KNOCKBACK_SECONDS: f32 = 0.10;
const KNOCKBACK_SPEED: f32 = 12.0;
const ENEMY_SPAWNS: [Vec3; 5] = [
    Vec3::new(8.0, 0.5, -6.0),
    Vec3::new(-7.0, 0.5, -9.0),
    Vec3::new(12.0, 0.5, 3.0),
    Vec3::new(-10.0, 0.5, 5.0),
    Vec3::new(2.0, 0.5, -14.0),
];
#[derive(Component)]
pub struct Enemy;
#[derive(Component)]
struct HitFlash(Timer);
#[derive(Component)]
struct Knockback {
    direction: Dir3,
    timer: Timer,
}
#[derive(Resource)]
struct BurstAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for BurstAssets {
    fn from_world(world: &mut World) -> Self {
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::new(0.18, 0.18, 0.18));
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(Color::srgb(0.9, 0.25, 0.25));
        Self { mesh, material }
    }
}
#[derive(Component)]
struct BurstPiece {
    velocity: Vec3,
    timer: Timer,
}

fn spawn_death_burst(
    mut commands: Commands,
    mut deaths: MessageReader<EnemyDied>,
    assets: Res<BurstAssets>,
) {
    for death in deaths.read() {
        for i in 0..BURST_COUNT {
            let angle = i as f32 / BURST_COUNT as f32 * std::f32::consts::TAU;
            let lift = 0.6 + 0.5 * ((i % 3) as f32);

            let velocity = Vec3::new(angle.cos(), lift, angle.sin()).normalize() * BURST_SPEED;

            commands.spawn((
                Mesh3d(assets.mesh.clone()),
                MeshMaterial3d(assets.material.clone()),
                Transform::from_translation(death.position),
                BurstPiece {
                    velocity,
                    timer: Timer::from_seconds(BURST_SECONDS, TimerMode::Once),
                },
            ));
        }
    }
}

fn update_death_burst(
    mut commands: Commands,
    time: Res<Time>,
    mut pieces: Query<(Entity, &mut Transform, &mut BurstPiece)>,
) {
    for (entity, mut transform, mut piece) in &mut pieces {
        if piece.timer.tick(time.delta()).just_finished() {
            commands.entity(entity).despawn();
        }

        piece.velocity.y -= BURST_GRAVITY * time.delta_secs();
        transform.translation += piece.velocity * time.delta_secs();
        transform.scale *= 1.0 - BURST_SHRINK * time.delta_secs();
    }
}

#[derive(Resource)]
struct EnemyMaterials {
    normal: Handle<StandardMaterial>,
    hit: Handle<StandardMaterial>,
}

impl FromWorld for EnemyMaterials {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        Self {
            normal: materials.add(Color::srgb_u8(220, 80, 80)),
            hit: materials.add(Color::WHITE),
        }
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemyMaterials>()
            .init_resource::<BurstAssets>()
            .add_systems(OnEnter(AppState::Playing), enemy_spawn)
            .add_systems(
                Update,
                (
                    enemy_chase,
                    enemy_separation,
                    flash_on_hit,
                    end_hit_flash,
                    apply_knockback,
                    knockback_on_hit,
                    spawn_death_burst,
                    update_death_burst,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn knockback_on_hit(
    mut commands: Commands,
    enemies: Query<(), With<Enemy>>,
    mut hits: MessageReader<Hit>,
) {
    for hit in hits.read() {
        if enemies.get(hit.target).is_err() {
            continue;
        }
        commands.entity(hit.target).try_insert(Knockback {
            direction: hit.direction,
            timer: Timer::from_seconds(KNOCKBACK_SECONDS, TimerMode::Once),
        });
    }
}

fn apply_knockback(
    mut commands: Commands,
    time: Res<Time>,
    mut knocked: Query<(Entity, &mut Transform, &mut Knockback)>,
) {
    for (entity, mut transform, mut knockback) in &mut knocked {
        if knockback.timer.tick(time.delta()).just_finished() {
            commands.entity(entity).remove::<Knockback>();
            continue;
        }
        transform.translation += knockback.direction * KNOCKBACK_SPEED * time.delta_secs();
    }
}

fn flash_on_hit(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    materials: Res<EnemyMaterials>,
    mut enemies: Query<&mut MeshMaterial3d<StandardMaterial>, With<Enemy>>,
) {
    for hit in hits.read() {
        let Ok(mut material) = enemies.get_mut(hit.target) else {
            continue;
        };
        material.0 = materials.hit.clone();
        commands
            .entity(hit.target)
            .try_insert(HitFlash(Timer::from_seconds(
                FLASH_SECONDS,
                TimerMode::Once,
            )));
    }
}

fn end_hit_flash(
    mut commands: Commands,
    time: Res<Time>,
    materials: Res<EnemyMaterials>,
    mut flashing: Query<(Entity, &mut HitFlash, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (entity, mut flash, mut material) in &mut flashing {
        if flash.0.tick(time.delta()).just_finished() {
            material.0 = materials.normal.clone();
            commands.entity(entity).remove::<HitFlash>();
        }
    }
}

fn enemy_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<EnemyMaterials>,
) {
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    for position in ENEMY_SPAWNS {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.normal.clone()),
            Transform::from_translation(position),
            Enemy,
            Speed(3.0),
            Health {
                current: 60.0,
                max: 60.0,
            },
            Damage(8.0),
            AttackTimer(Timer::from_seconds(1.2, TimerMode::Repeating)),
        ));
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

fn enemy_separation(mut enemies: Query<(Entity, &mut Transform), With<Enemy>>, time: Res<Time>) {
    let positions: Vec<(Entity, Vec3)> = enemies
        .iter()
        .map(|(entity, transform)| (entity, transform.translation))
        .collect();

    for (entity, mut transform) in &mut enemies {
        let mut push = Vec3::ZERO;
        for (other_entity, other_position) in &positions {
            if *other_entity == entity {
                continue;
            }
            let mut away = transform.translation - other_position;
            away.y = 0.0;
            let distance = away.length();

            if distance >= SEPARATION_RADIUS || distance == 0.0 {
                continue;
            }

            push += away / distance * (SEPARATION_RADIUS - distance);
        }

        transform.translation += push * SEPARATION_STRENGTH * time.delta_secs();
    }
}
