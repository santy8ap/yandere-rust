//! Bevy side of `yandere_core::sim::reputation`: turns witness reactions
//! into reputation changes and shows the current value.

use bevy::prelude::*;

use yandere_core::sim::reputation::{Reputation, reputation_delta};

use crate::npc_ai::{AwarenessChanged, NpcAiSet, PlayerConduct};

#[derive(Resource, Debug, Default)]
pub struct PlayerReputation(pub Reputation);

#[derive(Component)]
struct ReputationText;

pub struct ReputationPlugin;

impl Plugin for ReputationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerReputation>()
            .add_systems(Startup, spawn_reputation_text)
            .add_systems(
                Update,
                (apply_witness_reactions, update_reputation_text)
                    .chain()
                    .after(NpcAiSet::Perception),
            );
    }
}

fn apply_witness_reactions(
    mut changes: MessageReader<AwarenessChanged>,
    names: Query<&Name>,
    mut reputation: ResMut<PlayerReputation>,
) {
    for AwarenessChanged { npc, change } in changes.read() {
        let name = names.get(*npc).map_or("?", |name| name.as_str());
        info!("{name}: {:?} → {:?} ({:?})", change.from, change.to, change.cause);
        let delta = reputation_delta(change);
        if delta != 0.0 {
            let now = reputation.0.apply(delta);
            info!("Reputation {delta:+} → {now:.0} ({:?})", reputation.0.standing());
        }
    }
}

fn spawn_reputation_text(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            ..default()
        },
        ReputationText,
    ));
}

fn update_reputation_text(
    reputation: Res<PlayerReputation>,
    conduct: Res<PlayerConduct>,
    mut text: Query<&mut Text, With<ReputationText>>,
) {
    if !reputation.is_changed() && !conduct.is_changed() {
        return;
    }
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    let flag = |on: bool| if on { "sí" } else { "no" };
    text.0 = format!(
        "Reputación: {:.0} ({:?})\n1: objeto [{}]  2: arma [{}]  corriendo [{}]",
        reputation.0.value(),
        reputation.0.standing(),
        flag(conduct.0.carrying_item),
        flag(conduct.0.armed),
        flag(conduct.0.running),
    );
}
