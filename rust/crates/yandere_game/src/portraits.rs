//! Student portrait panel shown while inspecting a student.
//!
//! The image comes from the original installation's
//! `StreamingAssets/Portraits/Student_<id>.png`; when the game folder is not
//! available the panel simply stays hidden and the text HUD keeps working.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::player::SelectedStudent;
use crate::students::Student;

const PORTRAIT_SIZE: f32 = 180.0;
const PORTRAIT_TOP: f32 = 76.0;

#[derive(Component)]
struct PortraitPanel;

#[derive(Component)]
struct PortraitImage;

/// Shared cache of `Portraits/Student_<id>.png`, used by the inspection panel
/// and by the dialogue box.  Missing images are remembered so a student
/// without a portrait does not trigger a disk read every frame.
#[derive(Resource, Default)]
pub struct PortraitStore {
    shown: Option<usize>,
    textures: HashMap<usize, Handle<Image>>,
    missing: HashSet<usize>,
}

impl PortraitStore {
    pub fn handle(
        &mut self,
        assets: &GameAssets,
        images: &mut Assets<Image>,
        student_id: usize,
    ) -> Option<Handle<Image>> {
        if let Some(handle) = self.textures.get(&student_id) {
            return Some(handle.clone());
        }
        if self.missing.contains(&student_id) {
            return None;
        }

        let Some(path) = assets.portrait_path(student_id) else {
            self.missing.insert(student_id);
            return None;
        };
        match load_png(&path) {
            Ok(image) => {
                let handle = images.add(image);
                self.textures.insert(student_id, handle.clone());
                Some(handle)
            }
            Err(error) => {
                warn!("Could not load {}: {error}", path.display());
                self.missing.insert(student_id);
                None
            }
        }
    }
}

pub struct PortraitPlugin;

impl Plugin for PortraitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PortraitStore>()
            .add_systems(Startup, spawn_portrait_panel)
            .add_systems(Update, update_portrait);
    }
}

fn spawn_portrait_panel(mut commands: Commands) {
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(PORTRAIT_TOP),
                right: Val::Px(12.0),
                width: Val::Px(PORTRAIT_SIZE),
                height: Val::Px(PORTRAIT_SIZE),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.85)),
            ZIndex(40),
            PortraitPanel,
            Name::new("Student portrait"),
        ))
        .id();

    commands.entity(panel).with_children(|parent| {
        parent.spawn((
            ImageNode::default(),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            PortraitImage,
        ));
    });
}

fn update_portrait(
    selected: Res<SelectedStudent>,
    students: Query<&Student>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut store: ResMut<PortraitStore>,
    mut panel: Query<&mut Node, With<PortraitPanel>>,
    mut portrait: Query<&mut ImageNode, With<PortraitImage>>,
) {
    let selected_id = selected
        .0
        .and_then(|entity| students.get(entity).ok())
        .map(|student| student.id);
    if selected_id == store.shown {
        return;
    }
    store.shown = selected_id;

    let Ok(mut panel) = panel.single_mut() else {
        return;
    };
    let Some(id) = selected_id else {
        panel.display = Display::None;
        return;
    };

    let Some(handle) = store.handle(&assets, &mut images, id) else {
        panel.display = Display::None;
        return;
    };
    if let Ok(mut portrait) = portrait.single_mut() {
        portrait.image = handle;
    }
    panel.display = Display::Flex;
}

fn load_png(path: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .map_err(|error| error.to_string())
}
