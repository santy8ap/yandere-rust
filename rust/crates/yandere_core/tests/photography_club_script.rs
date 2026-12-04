use yandere_core::photography_club_script::{
    PhotographyClubCommand, PhotographyClubObject, PhotographyClubScript,
};

fn active(object: PhotographyClubObject, enabled: bool) -> PhotographyClubCommand {
    PhotographyClubCommand::SetActive { object, enabled }
}

#[test]
fn constructor_preserves_the_five_unity_object_slots() {
    let club = PhotographyClubScript::new();
    let json = serde_json::to_value(club).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 5);
    for field in [
        "CrimeScene",
        "InvestigationPhotos",
        "ArtsyPhotos",
        "StraightTables",
        "CrookedTables",
    ] {
        assert!(json[field].is_null());
    }
}

#[test]
fn start_low_atmosphere_modern_enables_investigation_and_straight_tables() {
    let commands = PhotographyClubScript::new().start(0.5, false);
    assert_eq!(
        commands,
        vec![
            active(PhotographyClubObject::InvestigationPhotos, false),
            active(PhotographyClubObject::ArtsyPhotos, true),
            active(PhotographyClubObject::InvestigationPhotos, true),
            active(PhotographyClubObject::ArtsyPhotos, false),
            active(PhotographyClubObject::CrimeScene, true),
            active(PhotographyClubObject::StraightTables, true),
            active(PhotographyClubObject::CrookedTables, false),
        ]
    );
}

#[test]
fn start_high_atmosphere_enables_crooked_tables_and_disables_crime_scene() {
    let commands = PhotographyClubScript::new().start(0.9, true);
    assert_eq!(
        commands,
        vec![
            active(PhotographyClubObject::InvestigationPhotos, false),
            active(PhotographyClubObject::ArtsyPhotos, true),
            active(PhotographyClubObject::CrimeScene, false),
            active(PhotographyClubObject::StraightTables, false),
            active(PhotographyClubObject::CrookedTables, true),
        ]
    );
}

#[test]
fn start_low_atmosphere_eighties_does_not_touch_crime_scene() {
    let commands = PhotographyClubScript::new().start(0.5, true);
    assert!(!commands.iter().any(|command| matches!(
        command,
        PhotographyClubCommand::SetActive {
            object: PhotographyClubObject::CrimeScene,
            ..
        }
    )));
    assert!(commands.contains(&active(PhotographyClubObject::StraightTables, true)));
}

#[test]
fn start_nan_atmosphere_follows_unity_unordered_high_branch() {
    let commands = PhotographyClubScript::new().start(f32::NAN, false);
    assert!(commands.contains(&active(PhotographyClubObject::CrookedTables, true)));
    assert!(commands.contains(&active(PhotographyClubObject::CrimeScene, false)));
}
