//! Engine-independent port of `PhotographyClubScript` (0x02000444).
//!
//! Evidence: `decompiled/rea/photography_club_script/`; the original only has
//! these five object slots plus `Start` and the MonoBehaviour constructor.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhotographyClubObject {
    CrimeScene,
    InvestigationPhotos,
    ArtsyPhotos,
    StraightTables,
    CrookedTables,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotographyClubCommand {
    SetActive {
        object: PhotographyClubObject,
        enabled: bool,
    },
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PhotographyClubScript {
    pub CrimeScene: Option<usize>,
    pub InvestigationPhotos: Option<usize>,
    pub ArtsyPhotos: Option<usize>,
    pub StraightTables: Option<usize>,
    pub CrookedTables: Option<usize>,
}

impl PhotographyClubScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `Start` (0x06001f0b). `school_atmosphere` and `eighties` are the
    /// two globals read by the original; object activation is emitted in order.
    pub fn start(&self, school_atmosphere: f32, eighties: bool) -> Vec<PhotographyClubCommand> {
        use PhotographyClubObject::{
            ArtsyPhotos, CrimeScene, CrookedTables, InvestigationPhotos, StraightTables,
        };
        let mut commands = vec![
            PhotographyClubCommand::SetActive {
                object: InvestigationPhotos,
                enabled: false,
            },
            PhotographyClubCommand::SetActive {
                object: ArtsyPhotos,
                enabled: true,
            },
        ];

        // CIL uses bgt.un: NaN follows the same high/unordered branch.
        if school_atmosphere > 0.800000011920929 || school_atmosphere.is_nan() {
            commands.push(PhotographyClubCommand::SetActive {
                object: CrimeScene,
                enabled: false,
            });
            commands.push(PhotographyClubCommand::SetActive {
                object: StraightTables,
                enabled: false,
            });
            commands.push(PhotographyClubCommand::SetActive {
                object: CrookedTables,
                enabled: true,
            });
            return commands;
        }

        if !eighties {
            commands.extend([
                PhotographyClubCommand::SetActive {
                    object: InvestigationPhotos,
                    enabled: true,
                },
                PhotographyClubCommand::SetActive {
                    object: ArtsyPhotos,
                    enabled: false,
                },
                PhotographyClubCommand::SetActive {
                    object: CrimeScene,
                    enabled: true,
                },
            ]);
        }
        commands.push(PhotographyClubCommand::SetActive {
            object: StraightTables,
            enabled: true,
        });
        commands.push(PhotographyClubCommand::SetActive {
            object: CrookedTables,
            enabled: false,
        });
        commands
    }
}
