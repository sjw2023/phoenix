use crate::combat::{ATTACK_RANGE, AttackTimer, Damage, Health};
use crate::movement::{MoveTarget, Speed};
use crate::player::Player;
use bevy::prelude::*;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, enemy_spawn)
            .add_systems(Update, enemy_chase);
    }
}

#[derive(Component)]
pub struct Enemy;

fn enemy_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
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
