use crate::combat::{ATTACK_RANGE, AttackTimer, Damage, Health};
use crate::game_state::AppState;
use crate::movement::{MoveTarget, Speed};
use crate::player::Player;
use bevy::prelude::*;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), enemy_spawn)
            .add_systems(
                Update,
                (enemy_chase, enemy_separation).run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Enemy;

const SEPARATION_STRENGTH: f32 = 1.2;
const SEPARATION_RADIUS: f32 = 4.0;

const ENEMY_SPAWNS: [Vec3; 5] = [
    Vec3::new(8.0, 0.5, -6.0),
    Vec3::new(-7.0, 0.5, -9.0),
    Vec3::new(12.0, 0.5, 3.0),
    Vec3::new(-10.0, 0.5, 5.0),
    Vec3::new(2.0, 0.5, -14.0),
];

fn enemy_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(Color::srgb_u8(220, 80, 80));

    for position in ENEMY_SPAWNS {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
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
