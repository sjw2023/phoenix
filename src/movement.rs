use crate::game_state::AppState;
use bevy::prelude::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_to_target.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
pub struct MoveTarget(pub Vec3);

#[derive(Component)]
pub struct Speed(pub f32);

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
