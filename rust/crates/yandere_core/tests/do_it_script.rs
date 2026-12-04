use yandere_core::do_it_script::{DoItCommand, DoItScript};
use yandere_core::math::Vector3;

#[test]
fn constructor_preserves_label_handle_and_fade_defaults() {
    let script = DoItScript::new();
    let json = serde_json::to_value(script).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 2);
    assert!(json["MyLabel"].is_null());
    assert_eq!(json["Fade"], false);
}

#[test]
fn start_uses_unity_random_range_for_the_label_font_size() {
    let commands = DoItScript::new().start(|min, max| {
        assert_eq!((min, max), (50, 100));
        75
    });
    assert_eq!(commands, vec![DoItCommand::SetFontSize(75)]);
}

#[test]
fn update_grows_scale_and_fades_in_before_reaching_full_alpha() {
    let mut script = DoItScript::new();
    let commands = script.update(Vector3::new(1.0, 2.0, 3.0), 0.25, 0.5);
    assert_eq!(
        commands,
        vec![
            DoItCommand::SetLocalScale(Vector3::new(1.5, 2.5, 3.5)),
            DoItCommand::SetAlpha(0.75),
        ]
    );
    assert!(!script.Fade);
}

#[test]
fn update_switches_to_fade_out_after_crossing_full_alpha_without_clamping() {
    let mut script = DoItScript::new();
    let commands = script.update(Vector3::ZERO, 0.75, 0.5);
    assert_eq!(
        commands,
        vec![
            DoItCommand::SetLocalScale(Vector3::new(0.5, 0.5, 0.5)),
            DoItCommand::SetAlpha(1.25),
        ]
    );
    assert!(script.Fade);
}

#[test]
fn update_fades_out_and_destroys_after_crossing_zero_alpha() {
    let mut script = DoItScript::new();
    script.Fade = true;
    let commands = script.update(Vector3::new(1.0, 1.0, 1.0), 0.25, 0.5);
    assert_eq!(
        commands,
        vec![
            DoItCommand::SetLocalScale(Vector3::new(1.5, 1.5, 1.5)),
            DoItCommand::SetAlpha(-0.25),
            DoItCommand::Destroy,
        ]
    );
    assert!(script.Fade);
}
