//! What NPCs see of the player, and how it changes their awareness.

use bevy::prelude::*;

use yandere_core::sim::awareness::{
    Awareness, AwarenessChange, AwarenessState, AwarenessTuning, Conduct, Sighting,
};

use super::routine::Npc;
use crate::player::Player;

/// Faster than this (m/s, real time) counts as running.  Between the
/// player's walk (4.0) and sprint (7.2) speeds.
const RUN_SPEED_THRESHOLD: f32 = 5.5;

pub(super) const CALM_COLOR: Color = Color::srgb(0.85, 0.85, 0.90);
const SUSPICIOUS_COLOR: Color = Color::srgb(0.95, 0.80, 0.20);
const SCARED_COLOR: Color = Color::srgb(0.75, 0.30, 0.95);

/// What the player is doing, as NPCs can see it.
#[derive(Resource, Debug, Default)]
pub struct PlayerConduct(pub Conduct);

#[derive(Resource, Debug, Default)]
pub struct AwarenessSettings(pub AwarenessTuning);

#[derive(Component, Debug, Default)]
pub struct NpcAwareness(pub Awareness);

/// A view cone.  No occlusion yet: walls don't block sight.
#[derive(Component, Debug, Clone, Copy)]
pub struct Vision {
    pub range: f32,
    /// Cosine of half the field of view.
    pub half_fov_cos: f32,
}

impl Default for Vision {
    fn default() -> Self {
        Self::new(10.0, 120.0)
    }
}

impl Vision {
    pub fn new(range: f32, fov_degrees: f32) -> Self {
        Self {
            range,
            half_fov_cos: (fov_degrees.to_radians() / 2.0).cos(),
        }
    }

    /// How clearly an eye at `eye` looking along `forward` sees `target`:
    /// 1 when touching, falling to 0 at `range`.  `None` when out of view.
    pub fn intensity(&self, eye: Vec3, forward: Vec3, target: Vec3) -> Option<f32> {
        let to_target = target - eye;
        let distance = to_target.length();
        if distance > self.range {
            return None;
        }
        if distance > f32::EPSILON && forward.dot(to_target / distance) < self.half_fov_cos {
            return None;
        }
        Some(1.0 - distance / self.range)
    }
}

/// One NPC's awareness state changed.
#[derive(Message, Debug, Clone, Copy)]
pub struct AwarenessChanged {
    pub npc: Entity,
    pub change: AwarenessChange,
}

/// Derives the player's visible conduct.  Running comes from measured speed
/// so this doesn't duplicate the movement input handling.
pub(super) fn track_player_conduct(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    mut conduct: ResMut<PlayerConduct>,
    mut last_position: Local<Option<Vec3>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    if let Some(previous) = *last_position
        && dt > 0.0
    {
        let speed = (player.translation - previous).length() / dt;
        conduct.0.running = speed > RUN_SPEED_THRESHOLD;
    }
    *last_position = Some(player.translation);

    // No inventory yet: debug toggles stand in for picking things up.
    if keys.just_pressed(KeyCode::Digit1) {
        conduct.0.carrying_item = !conduct.0.carrying_item;
        info!("Debug: carrying item = {}", conduct.0.carrying_item);
    }
    if keys.just_pressed(KeyCode::Digit2) {
        conduct.0.armed = !conduct.0.armed;
        info!("Debug: armed = {}", conduct.0.armed);
    }
}

pub(super) fn update_awareness(
    time: Res<Time>,
    settings: Res<AwarenessSettings>,
    conduct: Res<PlayerConduct>,
    player: Query<&Transform, (With<Player>, Without<Npc>)>,
    mut npcs: Query<(Entity, &Transform, &Vision, &mut NpcAwareness), With<Npc>>,
    mut changes: MessageWriter<AwarenessChanged>,
) {
    let dt = time.delta_secs();
    let stimulus = conduct.0.most_alarming();
    let player = player.single().ok().map(|transform| transform.translation);

    for (npc, transform, vision, mut awareness) in &mut npcs {
        let sighting = stimulus.zip(player).and_then(|(stimulus, target)| {
            vision
                .intensity(transform.translation, *transform.forward(), target)
                .map(|intensity| Sighting {
                    stimulus,
                    intensity,
                })
        });
        if let Some(change) = awareness.0.update(sighting, dt, &settings.0) {
            changes.write(AwarenessChanged { npc, change });
        }
    }
}

/// Debug feedback until there are animations: tint NPCs by state.
pub(super) fn tint_by_awareness(
    mut changes: MessageReader<AwarenessChanged>,
    npcs: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for AwarenessChanged { npc, change } in changes.read() {
        let Ok(material) = npcs.get(*npc) else {
            continue;
        };
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = match change.to {
                AwarenessState::Calm => CALM_COLOR,
                AwarenessState::Suspicious => SUSPICIOUS_COLOR,
                AwarenessState::Scared => SCARED_COLOR,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vision_cone() {
        let eye = Vec3::ZERO;
        let forward = Vec3::NEG_Z;
        let vision = Vision::new(10.0, 90.0);

        let ahead = vision.intensity(eye, forward, Vec3::new(0.0, 0.0, -5.0));
        assert!((ahead.unwrap() - 0.5).abs() < 1e-6);
        assert_eq!(vision.intensity(eye, forward, Vec3::new(0.0, 0.0, 5.0)), None);
        assert_eq!(vision.intensity(eye, forward, Vec3::new(0.0, 0.0, -11.0)), None);
        // 30° off-axis is inside a 90° cone, 60° is not.
        let thirty = Vec3::new(30f32.to_radians().sin(), 0.0, -30f32.to_radians().cos()) * 2.0;
        let sixty = Vec3::new(60f32.to_radians().sin(), 0.0, -60f32.to_radians().cos()) * 2.0;
        assert!(vision.intensity(eye, forward, thirty).is_some());
        assert_eq!(vision.intensity(eye, forward, sixty), None);
    }
}
