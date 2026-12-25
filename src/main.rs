use bevy::prelude::*;
mod camera;
mod combat;
mod enemy;
mod game_state;
mod movement;
mod player;
mod ui;
mod world;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_message::<combat::PlayerDied>()
        .add_message::<combat::Hit>()
        .add_message::<combat::EnemyDied>()
        .add_plugins((
            camera::CameraPlugin,
            movement::MovementPlugin,
            player::PlayerPlugin,
            world::WorldPlugin,
            combat::CombatPlugin,
            enemy::EnemyPlugin,
            game_state::GameStatePlugin,
            ui::UIPlugin,
        ))
        .run();
}
