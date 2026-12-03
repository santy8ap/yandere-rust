use super::ResolutionAction::{self, LoadScene, SetResolution};
use crate::{names::scene_names, prefs};

/// K, R and T report key-down events. Controller buttons report held state.
#[derive(Debug, Copy, Clone, Default)]
pub struct ShortcutInput {
    pub k: bool,
    pub r: bool,
    pub t: bool,
    pub lb: bool,
    pub rb: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub start: bool,
    pub back: bool,
}

#[derive(Debug, Default)]
pub(super) struct Shortcuts {
    k_presses: i32,
    r_presses: i32,
    t_presses: i32,
}

fn tenth_press(pressed: bool, counter: &mut i32) -> bool {
    if pressed {
        *counter = counter.wrapping_add(1);
    }
    pressed && *counter == 10
}

impl Shortcuts {
    pub(super) fn update(
        &mut self,
        input: ShortcutInput,
        actions: &mut Vec<ResolutionAction>,
    ) -> bool {
        if tenth_press(input.k, &mut self.k_presses) {
            actions.push(LoadScene(scene_names::KOKONA_TUTORIAL_SCENE));
        }
        if tenth_press(input.r, &mut self.r_presses) {
            prefs::delete_all();
            actions.push(SetResolution {
                width: 1280,
                height: 720,
                fullscreen: false,
            });
            actions.push(LoadScene(scene_names::RESOLUTION_SCENE));
        }
        if tenth_press(input.t, &mut self.t_presses) {
            actions.push(LoadScene(scene_names::NEW_TITLE_SCENE));
        }

        if !(input.lb && input.rb) {
            return false;
        }
        let buttons = [
            (input.a, scene_names::NEW_TITLE_SCENE),
            (input.b, scene_names::STREET_SCENE),
            (input.x, scene_names::POST_AMAI_SCENE),
            (input.y, "controllerTest"),
            (input.start, scene_names::LOADING_SCENE),
            (input.back, scene_names::GENOCIDE_SCENE),
        ];
        if let Some((_, scene)) = buttons.into_iter().find(|(held, _)| *held) {
            actions.push(LoadScene(scene));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tenth_presses_append_all_actions_in_order_and_reset_prefs_once() {
        prefs::reset();
        prefs::set_int("Profile", 2);
        let mut shortcuts = Shortcuts::default();
        let mut actions = Vec::new();
        let keys = ShortcutInput {
            k: true,
            r: true,
            t: true,
            ..Default::default()
        };
        for _ in 0..9 {
            shortcuts.update(keys, &mut actions);
        }
        assert!(actions.is_empty());
        assert_eq!(prefs::get_int("Profile"), 2);

        shortcuts.update(
            ShortcutInput {
                lb: true,
                rb: true,
                a: true,
                ..keys
            },
            &mut actions,
        );
        assert_eq!(
            actions,
            [
                LoadScene("KokonaTutorialScene"),
                SetResolution {
                    width: 1280,
                    height: 720,
                    fullscreen: false
                },
                LoadScene("ResolutionScene"),
                LoadScene("NewTitleScene"),
                LoadScene("NewTitleScene"),
            ]
        );
        assert!(prefs::snapshot().is_empty());
        prefs::set_int("Profile", 3);
        actions.clear();
        shortcuts.update(ShortcutInput::default(), &mut actions);
        shortcuts.update(keys, &mut actions);
        assert!(actions.is_empty());
        assert_eq!(prefs::get_int("Profile"), 3);
    }

    #[test]
    fn debug_menu_repeats_the_highest_priority_held_button() {
        let mut shortcuts = Shortcuts::default();
        let mut actions = Vec::new();
        let shoulders = ShortcutInput {
            lb: true,
            rb: true,
            ..Default::default()
        };
        for (index, scene) in [
            "NewTitleScene",
            "StreetScene",
            "PostAmaiScene",
            "controllerTest",
            "LoadingScene",
            "GenocideScene",
        ]
        .into_iter()
        .enumerate()
        {
            let input = ShortcutInput {
                a: index == 0,
                b: index <= 1,
                x: index <= 2,
                y: index <= 3,
                start: index <= 4,
                back: true,
                ..shoulders
            };
            for _ in 0..2 {
                assert!(shortcuts.update(input, &mut actions));
                assert_eq!(actions, [LoadScene(scene)]);
                actions.clear();
            }
        }
        assert!(shortcuts.update(shoulders, &mut actions));
        for (lb, rb) in [(false, true), (true, false), (false, false)] {
            assert!(!shortcuts.update(
                ShortcutInput {
                    lb,
                    rb,
                    b: true,
                    ..shoulders
                },
                &mut actions
            ));
        }
        assert!(actions.is_empty());
    }

    #[test]
    fn counters_wrap_and_advance_independently() {
        let mut shortcuts = Shortcuts {
            k_presses: i32::MAX,
            r_presses: 9,
            t_presses: 9,
        };
        let mut actions = Vec::new();
        shortcuts.update(
            ShortcutInput {
                k: true,
                t: true,
                ..Default::default()
            },
            &mut actions,
        );
        assert_eq!(shortcuts.k_presses, i32::MIN);
        assert_eq!(shortcuts.r_presses, 9);
        assert_eq!(actions, [LoadScene("NewTitleScene")]);
    }
}
