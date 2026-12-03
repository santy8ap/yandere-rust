//! Startup and text reveal for the welcome scene.

mod animation;

pub use animation::WelcomeAnimation;

use std::{fs, io, path::Path};

use crate::{application_globals, names::scene_names, streaming_text};

#[derive(Debug, Clone, Copy)]
pub struct WelcomeConfig<'a> {
    pub version_number: f32,
    pub april_fools: bool,
    /// Scene text used when Fun.txt is absent.
    pub text: &'a str,
}

impl Default for WelcomeConfig<'_> {
    fn default() -> Self {
        Self {
            version_number: 0.573,
            april_fools: false,
            text: "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WelcomeAction {
    /// Use the corresponding joke text for label slots 1 through 7.
    UseJokeLabels,
    SetTimeScale(f32),
    LockAndHideCursor,
    Quit,
    LoadScene(&'static str),
}

impl WelcomeConfig<'_> {
    /// Run on the active profile's thread. The callback receives engine requests
    /// in order, including any quit request preceding a file read failure.
    pub fn start(
        &self,
        streaming_assets: &Path,
        fun_scene_available: bool,
        mut emit: impl FnMut(WelcomeAction),
    ) -> io::Result<WelcomeAnimation> {
        if self.april_fools {
            emit(WelcomeAction::UseJokeLabels);
        }
        emit(WelcomeAction::SetTimeScale(1.0));
        emit(WelcomeAction::LockAndHideCursor);
        if application_globals::version_number() != self.version_number {
            application_globals::set_version_number(self.version_number);
        }
        if !fun_scene_available {
            emit(WelcomeAction::Quit);
        }
        let path = streaming_assets.join("Fun.txt");
        let contents;
        let text = if path.is_file() {
            contents = fs::read(path)?;
            streaming_text::decode(&contents)
        } else {
            self.text.into()
        };
        let redirect = match text.as_ref() {
            "" => None,
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "10" | "69" | "666" => {
                Some(scene_names::VERY_FUN_SCENE)
            }
            _ => Some(scene_names::FUN_SCENE),
        };
        if let Some(scene) = redirect {
            emit(WelcomeAction::LoadScene(scene));
        }
        Ok(WelcomeAnimation::default())
    }
}
