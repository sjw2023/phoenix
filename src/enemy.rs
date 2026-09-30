use crate::combat::{ATTACK_RANGE, AttackTimer, Damage, Health, Hit};
use crate::game_state::AppState;
use crate::movement::{MoveTarget, Speed};
use crate::player::Player;
use bevy::prelude::*;

pub struct EnemyPlugin;

impl FromWorld for EnemyMaterials {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();

        Self {
            normal: materials.add(Color::srgb_u8(220, 80, 80)),
            hit: materials.add(Color::WHITE),
        }
    }
}

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), enemy_spawn)
            .init_resource::<EnemyMaterials>()
            .add_systems(
                Update,
                (
                    enemy_chase,
                    enemy_separation,
                    flash_on_hit,
                    end_hit_flash,
                    apply_knockback,
                    knockback_on_hit,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Enemy;
#[derive(Resource)]
struct EnemyMaterials {
    normal: Handle<StandardMaterial>,
    hit: Handle<StandardMaterial>,
}
#[derive(Component)]
struct HitFlash(Timer);
#[derive(Component)]
struct Knockback {
    direction: Dir3,
    timer: Timer,
}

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

fn knockback_on_hit(mut commands: Commands, mut hits: MessageReader<Hit>) {
    for hit in hits.read() {
        commands.entity(hit.target).insert(Knockback {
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
            .insert(HitFlash(Timer::from_seconds(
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
