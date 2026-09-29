use bevy::prelude::*;

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<DeathMode>()
            .add_systems(Update, select_death_mode)
            .add_systems(Update, restart.run_if(in_state(AppState::GameOver)));
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DeathMode {
    Softcore,
    #[default]
    Retry,
    Hardcore,
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum AppState {
    #[default]
    Playing,
    GameOver,
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<DeathMode>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if *mode == DeathMode::Hardcore {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        next_state.set(AppState::Playing);
    }
}

fn select_death_mode(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<DeathMode>) {
    if keys.just_pressed(KeyCode::Digit1) {
        *mode = DeathMode::Softcore;
    } else if keys.just_pressed(KeyCode::Digit2) {
        *mode = DeathMode::Retry;
    } else if keys.just_pressed(KeyCode::Digit3) {
        *mode = DeathMode::Hardcore;
    } else {
        return;
    }
    info!("Death mode: {:?}", *mode);
}
