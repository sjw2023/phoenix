use bevy::prelude::*;

use crate::enemy::Enemy;
use crate::game_state::AppState;
use crate::player::Player;

const HITSTOP_SECONDS: f32 = 0.06;
const HITSTOP_SPEED: f32 = 0.05;
pub const ATTACK_RANGE: f32 = 1.5;
pub struct CombatPlugin;

#[derive(Resource, Default)]
struct HitStop(Option<Timer>);

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

#[derive(Message)]
pub struct Hit {
    pub target: Entity,
    pub direction: Dir3,
    pub amount: f32,
}

#[derive(Message)]
pub struct EnemyDied {
    pub position: Vec3,
}

#[derive(Component)]
pub struct Damage(pub f32);

#[derive(Component)]
pub struct AttackTimer(pub Timer);

#[derive(Message)]
pub struct PlayerDied;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HitStop>()
            .add_systems(
                Update,
                (player_attack, enemy_attack, death, hitstop_start)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(Update, hitstop_end)
            .add_systems(OnExit(AppState::Playing), despawn_actors);
    }
}

fn death(
    mut commands: Commands,
    mut died: MessageWriter<PlayerDied>,
    mut enemy_died: MessageWriter<EnemyDied>,
    query: Query<(Entity, &Health, &Transform, Option<&Player>)>,
) {
    for (entity, health, transform, player) in &query {
        if health.current > 0.0 {
            continue;
        }
        if player.is_some() {
            died.write(PlayerDied);
            continue;
        }
        enemy_died.write(EnemyDied {
            position: transform.translation,
        });
        commands.entity(entity).despawn();
    }
}

fn despawn_actors(mut commands: Commands, actors: Query<Entity, Or<(With<Player>, With<Enemy>)>>) {
    for entity in actors {
        commands.entity(entity).despawn();
    }
}

fn hitstop_start(
    mut hits: MessageReader<Hit>,
    mut stop: ResMut<HitStop>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    if hits.is_empty() {
        return;
    }
    hits.clear();

    stop.0 = Some(Timer::from_seconds(HITSTOP_SECONDS, TimerMode::Once));
    virtual_time.set_relative_speed(HITSTOP_SPEED);
}

fn hitstop_end(
    real_time: Res<Time<Real>>,
    mut stop: ResMut<HitStop>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    let Some(timer) = &mut stop.0 else {
        return;
    };

    if timer.tick(real_time.delta()).just_finished() {
        virtual_time.set_relative_speed(1.0);
        stop.0 = None;
    }
}
fn player_attack(
    time: Res<Time>,
    player: Single<(&Transform, &Damage, &mut AttackTimer), With<Player>>,
    mut enemies: Query<(Entity, &Transform, &mut Health), With<Enemy>>,
    mut hits: MessageWriter<Hit>,
) {
    let (player_transform, damage, mut timer) = player.into_inner();
    timer.0.tick(time.delta());

    if !timer.0.just_finished() {
        return;
    }

    let mut nearest: Option<(f32, Entity)> = None;

    for (entity, enemy_transform, _) in &mut enemies {
        let mut away = enemy_transform.translation - player_transform.translation;
        away.y = 0.0;

        let distance = away.length();

        if away.length() > ATTACK_RANGE {
            continue;
        }

        let closer = match nearest {
            Some((best, _)) => distance < best,
            None => true,
        };

        if closer {
            nearest = Some((distance, entity));
        }
    }
    let Some((_, target)) = nearest else {
        return;
    };

    let Ok((_, enemy_transform, mut health)) = enemies.get_mut(target) else {
        return;
    };

    let mut away = enemy_transform.translation - player_transform.translation;
    away.y = 0.0;
    health.current -= damage.0;
    hits.write(Hit {
        target,
        direction: Dir3::new(away).unwrap_or(Dir3::NEG_Z),
        amount: damage.0,
    });
    info!("hit enemy -> {} HP", health.current);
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

        health.current -= damage.0;
        info!("enemy hits you -> {} HP", health.current);
    }
}
