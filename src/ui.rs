use bevy::prelude::*;

use crate::combat::Health;
use crate::player::Player;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_health_bar)
            .add_systems(Update, update_health_bar);
    }
}

#[derive(Component)]
struct HealthBarFill;

fn spawn_health_bar(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            left: px(24),
            width: px(320),
            height: px(28),
            ..default()
        },
        BackgroundColor(Color::srgb(0.12, 0.12, 0.12)),
        children![(
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
            HealthBarFill,
        )],
    ));
}

fn update_health_bar(
    health: Single<&Health, With<Player>>,
    mut fill: Single<&mut Node, With<HealthBarFill>>,
) {
    let fraction = (health.current / health.max).clamp(0.0, 1.0);
    fill.width = percent(fraction * 100.0);
}
