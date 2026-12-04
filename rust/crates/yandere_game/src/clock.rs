//! Engine side of `ClockScript`: drives [`SchoolClock`], applies the day's
//! lighting and handles the time skip.

use bevy::prelude::*;

use yandere_core::date_and_time::DayOfWeek;
use yandere_core::school_clock::{
    self, ClockTick, DEFAULT_START_HOUR, DEFAULT_TIME_SPEED, SchoolClock,
};

use crate::dialogue::{DialogueSet, DialogueUi};
use crate::game_state::{GameSet, YandereGameState};

/// `Time.timeScale` target while time skipping.
const TIME_SKIP_SCALE: f32 = 10.0;

#[derive(Resource)]
pub struct GameClock {
    pub clock: SchoolClock,
    pub weekday: DayOfWeek,
    /// Result of the latest tick, for systems that react to period changes.
    pub last_tick: ClockTick,
    pub day_over: bool,
}

impl Default for GameClock {
    fn default() -> Self {
        let weekday = DayOfWeek::Monday;
        Self {
            clock: SchoolClock::new(DEFAULT_START_HOUR, DEFAULT_TIME_SPEED, 1, weekday),
            weekday,
            last_tick: ClockTick::default(),
            day_over: false,
        }
    }
}

impl GameClock {
    pub fn day_label(&self) -> String {
        school_clock::day_label(self.weekday, self.clock.week(), false)
    }
}

#[derive(Component)]
pub struct Sun;

pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameClock>()
            .add_systems(
                Update,
                time_skip.after(DialogueSet::Input).before(GameSet::World),
            )
            .add_systems(
                Update,
                (tick_clock, apply_lighting).chain().in_set(GameSet::World),
            );
    }
}

/// Hold `T` to skip time (`ClockScript.TimeSkip` raises `Time.timeScale`
/// to 10, which speeds up students too).
fn time_skip(
    keys: Res<ButtonInput<KeyCode>>,
    clock: Res<GameClock>,
    mut game: ResMut<YandereGameState>,
    dialogue: Res<DialogueUi>,
    about: Res<crate::about::AboutUi>,
    credits: Res<crate::credits::CreditsUi>,
    mut time: ResMut<Time<Virtual>>,
) {
    let skipping = keys.pressed(KeyCode::KeyT)
        && !clock.day_over
        && game.is_playing()
        && !dialogue.is_open()
        && !about.visible
        && !credits.visible;
    game.0.time_skipping = skipping;
    let target = if skipping { TIME_SKIP_SCALE } else { 1.0 };
    if time.relative_speed() != target {
        time.set_relative_speed(target);
    }
}

fn tick_clock(time: Res<Time>, mut game: ResMut<GameClock>) {
    let tick = game.clock.tick(time.delta_secs());
    for period in &tick.entered_periods {
        info!("{} ({})", period.label(), game.clock.time_text());
    }
    // The original also waits until the player is not attacking, being
    // noticed, talking, ... and lets a pending confession run first.  None
    // of those systems exist yet, so the day ends right away.
    if game.clock.is_end_of_day() && !game.day_over {
        game.clock.end_day();
        game.day_over = true;
        info!("Ending the day because it's 6:00 PM.");
    }
    game.last_tick = tick;
}

fn apply_lighting(
    game: Res<GameClock>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    if !game.last_tick.minute_changed {
        return;
    }
    let lighting = game.clock.lighting();
    let to_bevy = |c: yandere_core::math::Color| Color::srgb(c.r, c.g, c.b);
    if let Ok((mut light, mut transform)) = sun.single_mut() {
        if let Some(color) = lighting.main_light {
            light.color = to_bevy(color);
        }
        // Unity rotates the sun around Z from -45° (7:00) to 45° (18:00).
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            -0.5,
            -std::f32::consts::FRAC_PI_2 + lighting.sun_angle_z.to_radians(),
            0.0,
        );
    }
    ambient.color = to_bevy(lighting.ambient);
}
