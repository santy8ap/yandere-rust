//! Playable demonstration of a pickup task, independent of original assets.
//! The board and lost object are authored for this campus prototype.
use bevy::prelude::*;
use yandere_core::menu::inventory::{InventoryMenuScript, InventorySlot};
use yandere_core::task_manager::{TaskManager, TaskPrompt, TaskWorld};
use yandere_core::task_pickup::TaskPickup;

use crate::game_state::GameSet;
use crate::player::Player;

const TASK: usize = 4;
const BOARD: Vec3 = Vec3::new(-4.0, 0.0, 24.0);
const ITEM: Vec3 = Vec3::new(-8.0, 0.4, 18.0);
const REACH: f32 = 2.5;

#[derive(Resource)]
pub struct CampusErrand {
    tasks: TaskManager,
    inventory: InventoryMenuScript,
    item_position: Vec3,
}

impl Default for CampusErrand {
    fn default() -> Self {
        Self {
            tasks: TaskManager::new(),
            inventory: InventoryMenuScript::new(),
            item_position: ITEM,
        }
    }
}

impl CampusErrand {
    fn status(&self) -> i32 {
        self.tasks.task_status[TASK]
    }
    fn has_item(&self) -> bool {
        !self.inventory.slots.is_empty()
    }

    fn collect(&mut self) {
        if self.status() != 1 || self.has_item() {
            return;
        }
        let tick = TaskPickup::new(TASK).update(0.0);
        if tick.check_task_pickups {
            let mut world = TaskWorld::default();
            world.prompts.insert(TASK, TaskPrompt::default());
            self.tasks.check_task_pickups(&world);
        }
        self.inventory.add_item(InventorySlot {
            item_name: "Objeto perdido".into(),
            item_type: "Items".into(),
            quantity: 1,
            icon: None,
            is_equipped: false,
            is_favorite: false,
            description: "Devuélvelo al tablón de encargos.".into(),
        });
    }

    fn drop_item(&mut self, position: Vec3) {
        if self.inventory.remove_item(0).is_some() {
            self.item_position = position.with_y(0.4);
            self.tasks.task_status[TASK] = 1;
        }
    }

    fn board_action(&mut self) {
        match self.status() {
            0 => self.tasks.task_status[TASK] = 1,
            2 if self.has_item() => {
                self.inventory.remove_item(0);
                self.tasks.task_status[TASK] = 3;
            }
            _ => {}
        }
    }
}

#[derive(Component)]
struct ErrandItem;
#[derive(Component)]
struct ErrandHud;

pub struct ErrandPlugin;
impl Plugin for ErrandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CampusErrand>()
            .add_systems(Startup, spawn_errand)
            .add_systems(Update, errand_input.in_set(GameSet::World))
            .add_systems(Update, update_errand.after(GameSet::World));
    }
}

fn spawn_errand(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.5, 1.8, 0.2))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.16, 0.09))),
        Transform::from_translation(BOARD + Vec3::Y),
        Name::new("Tablón de encargos"),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.35, 0.35, 0.35))),
        MeshMaterial3d(materials.add(Color::srgb(1.0, 0.75, 0.1))),
        Transform::from_translation(ITEM),
        Visibility::Hidden,
        ErrandItem,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(18.0),
            bottom: Val::Px(55.0),
            max_width: Val::Px(330.0),
            ..default()
        },
        ErrandHud,
    ));
}

fn near(a: Vec3, b: Vec3) -> bool {
    (a - b).with_y(0.0).length() <= REACH
}

fn errand_input(
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    mut errand: ResMut<CampusErrand>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyR) && near(player.translation, BOARD) {
        errand.board_action();
    } else if keys.just_pressed(KeyCode::KeyC) && near(player.translation, errand.item_position) {
        errand.collect();
    } else if keys.just_pressed(KeyCode::KeyG) {
        errand.drop_item(player.translation + Vec3::X);
    } else if keys.just_pressed(KeyCode::KeyV) {
        if let Some(item) = errand.inventory.slots.first_mut() {
            item.is_equipped = !item.is_equipped;
        }
    }
}

fn update_errand(
    errand: Res<CampusErrand>,
    player: Query<&Transform, (With<Player>, Without<ErrandItem>)>,
    mut item: Query<(&mut Transform, &mut Visibility), With<ErrandItem>>,
    mut hud: Query<&mut Text, With<ErrandHud>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let equipped = errand
        .inventory
        .slots
        .first()
        .is_some_and(|slot| slot.is_equipped);
    if let Ok((mut transform, mut visibility)) = item.single_mut() {
        *visibility = if errand.status() == 1 || equipped {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        transform.translation = if equipped {
            player.translation + player.right() * 0.55
        } else {
            errand.item_position
        };
    }
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let instruction = match errand.status() {
        0 => "Acércate al tablón marrón junto a la entrada.\nR · aceptar encargo",
        1 => "Busca el objeto dorado junto a la entrada.\nC · recoger al acercarte",
        2 => "Regresa al tablón.\nR · entregar al acercarte\nV · equipar / guardar  G · soltar",
        _ => "Objeto devuelto. Encargo completado.",
    };
    let inventory = if equipped {
        "Objeto perdido (equipado)"
    } else if errand.has_item() {
        "Objeto perdido"
    } else {
        "vacío"
    };
    text.0 = format!("Encargo de demostración\n{instruction}\nInventario · {inventory}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(app: &mut App, key: KeyCode, position: Vec3) {
        let world = app.world_mut();
        let mut players = world.query_filtered::<&mut Transform, With<Player>>();
        players.single_mut(world).unwrap().translation = position;
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    }

    #[test]
    fn campus_errand_can_be_completed_through_game_input() {
        let mut app = crate::headless_app();
        act(&mut app, KeyCode::KeyC, ITEM);
        assert!(!app.world().resource::<CampusErrand>().has_item());
        act(&mut app, KeyCode::KeyR, BOARD);
        act(&mut app, KeyCode::KeyC, ITEM);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 2);
        act(&mut app, KeyCode::KeyV, ITEM);
        assert!(app.world().resource::<CampusErrand>().inventory.slots[0].is_equipped);
        act(&mut app, KeyCode::KeyG, ITEM);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 1);
        act(&mut app, KeyCode::KeyC, ITEM + Vec3::X);
        act(&mut app, KeyCode::KeyR, BOARD);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 3);
        assert!(!app.world().resource::<CampusErrand>().has_item());
        act(&mut app, KeyCode::KeyC, ITEM);
        act(&mut app, KeyCode::KeyR, BOARD);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 3);
    }

    #[test]
    fn pause_blocks_pickup_and_resumes_without_losing_task() {
        let mut app = crate::headless_app();
        act(&mut app, KeyCode::KeyR, BOARD);
        act(&mut app, KeyCode::Escape, ITEM);
        let clock = app
            .world()
            .resource::<crate::clock::GameClock>()
            .clock
            .time_text();
        act(&mut app, KeyCode::KeyC, ITEM);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 1);
        assert_eq!(
            app.world()
                .resource::<crate::clock::GameClock>()
                .clock
                .time_text(),
            clock
        );
        act(&mut app, KeyCode::Escape, ITEM);
        act(&mut app, KeyCode::KeyC, ITEM);
        assert_eq!(app.world().resource::<CampusErrand>().status(), 2);
    }
}
