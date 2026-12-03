//! Runs every student of the real `Students.json` through a whole school
//! day with the ported clock and routine, assuming students reach each
//! destination instantly.  Catches panics, stuck phases and schedule data
//! the routine cannot handle.

use std::path::PathBuf;

use yandere_core::date_and_time::DayOfWeek;
use yandere_core::school_clock::{SchoolClock, SchoolPeriod};
use yandere_core::student_json::StudentJson;
use yandere_core::student_routine::{ActionContext, RoutineEvent, StudentRoutine};

fn students() -> Vec<StudentJson> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/JSON/Students.json");
    StudentJson::load_from_json(path).expect("Students.json")
}

#[test]
fn whole_day_runs_for_every_student() {
    let data = students();
    let mut routines: Vec<(usize, StudentRoutine)> = data
        .iter()
        .enumerate()
        .filter(|(id, json)| *id > 0 && json.success() && !json.schedule_blocks().is_empty())
        .map(|(id, json)| {
            let ctx = ActionContext::new(json.persona(), json.club());
            (id, StudentRoutine::new(json.schedule_blocks().to_vec(), &ctx, id >= 90))
        })
        .collect();
    assert!(routines.len() > 80);

    let mut clock = SchoolClock::new(7.0, 60.0, 1, DayOfWeek::Monday);
    let mut periods = Vec::new();
    // 1/30 s frames until 6 PM.
    while !clock.is_end_of_day() {
        periods.extend(clock.tick(1.0 / 30.0).entered_periods);
        for (_, routine) in &mut routines {
            if routine.update(clock.hour_time(), 0.0, false) == RoutineEvent::StartChangingShoes {
                routine.finish_changing_shoes();
            }
        }
    }
    assert_eq!(periods, SchoolPeriod::ALL.to_vec());

    for (id, routine) in &routines {
        let blocks = routine.blocks();
        // Every block whose end time has passed must have been left.
        let expected_min = blocks
            .iter()
            .take(blocks.len() - 1)
            .take_while(|block| block.time <= 18.0)
            .count();
        assert!(
            routine.phase() >= expected_min.min(blocks.len() - 1),
            "student {id} stuck in phase {} of {}",
            routine.phase(),
            blocks.len()
        );
        assert!(routine.indoors(), "student {id} never entered the school");
    }

    // Taro (1) ends the day leaving through the exit.
    let taro = &routines.iter().find(|(id, _)| *id == 1).unwrap().1;
    assert!(taro.leaving());
}
