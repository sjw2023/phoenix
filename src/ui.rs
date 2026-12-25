use bevy::prelude::*;

use crate::combat::{Health, Hit, PlayerDied};
use crate::game_state::AppState;
use crate::game_state::DeathMode;
use crate::player::Player;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_health_bar)
            .add_systems(
                Update,
                (
                    update_health_bar,
                    clear_health_bar,
                    spawn_damage_numbers,
                    update_damage_numbers,
                ),
            )
            .add_systems(OnEnter(AppState::GameOver), spawn_game_over)
            .add_systems(OnExit(AppState::GameOver), despawn_game_over);
    }
}

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct GameOverScreen;

const NUMBER_SECONDS: f32 = 0.8;
const NUMBER_RISE: f32 = 1.5;

#[derive(Component)]
struct DamageNumber {
    world_position: Vec3,
    timer: Timer,
}

fn spawn_damage_numbers(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    transforms: Query<&Transform>,
) {
    for hit in hits.read() {
        let Ok(transform) = transforms.get(hit.target) else {
            continue;
        };

        commands.spawn((
            Text::new(format!("{}", hit.amount as i32)),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..Default::default()
            },
            TextColor(Color::srgb(1.0, 0.9, 0.35)),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            DamageNumber {
                world_position: transform.translation + Vec3::Y * 1.2,
                timer: Timer::from_seconds(NUMBER_SECONDS, TimerMode::Once),
            },
        ));
    }
}

fn update_damage_numbers(
    mut commands: Commands,
    time: Res<Time>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut numbers: Query<(Entity, &mut Node, &mut DamageNumber)>,
) {
    let (camera, camera_transform) = *camera;
    for (entity, mut node, mut number) in &mut numbers {
        if number.timer.tick(time.delta()).just_finished() {
            commands.entity(entity).despawn();
            continue;
        }

        number.world_position.y += NUMBER_RISE * time.delta_secs();

        let Ok(screen) = camera.world_to_viewport(camera_transform, number.world_position) else {
            continue;
        };
        node.left = px(screen.x);
        node.top = px(screen.y);
    }
}

fn spawn_game_over(mut commands: Commands, mode: Res<DeathMode>) {
    let hint = match *mode {
        DeathMode::Hardcore => "This run is over",
        _ => "press R to try again",
    };

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        GameOverScreen,
        children![
            (
                Text::new("YOU DIED"),
                TextFont {
                    font_size: FontSize::Px(72.0),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.15, 0.15)),
            ),
            (
                Text::new(hint),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
            ),
        ],
    ));
}

fn despawn_game_over(mut commands: Commands, screen: Query<Entity, With<GameOverScreen>>) {
    for entity in &screen {
        commands.entity(entity).despawn();
    }
}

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

fn clear_health_bar(
    mut died: MessageReader<PlayerDied>,
    mut fill: Single<&mut Node, With<HealthBarFill>>,
) {
    if died.is_empty() {
        return;
    }
    died.clear();
    fill.width = percent(0.0);
}
