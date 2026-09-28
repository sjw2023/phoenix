use bevy::prelude::*;

use crate::enemy::Enemy;
use crate::player::Player;

pub const ATTACK_RANGE: f32 = 1.5;
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (player_attack, enemy_attack, death));
    }
}

#[derive(Component)]
pub struct Health(pub f32);
#[derive(Component)]
pub struct Damage(pub f32);
#[derive(Component)]
pub struct AttackTimer(pub Timer);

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
