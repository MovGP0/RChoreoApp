#![allow(unreachable_pub)]

use choreo_master_mobile_json::{Dancer, Position, export, import};

macro_rules! check {
    ($errors:expr, $condition:expr, $message:expr) => {
        if !$condition {
            $errors.push($message.to_string());
        }
    };
}

macro_rules! check_eq {
    ($errors:expr, $left:expr, $right:expr) => {
        if $left != $right {
            $errors.push(format!(
                "{} != {} (left = {:?}, right = {:?})",
                stringify!($left),
                stringify!($right),
                $left,
                $right
            ));
        }
    };
}

#[test]
fn import_sample_choreo() {
    let json = include_str!("data/Test.choreo");
    let choreography = import(json).expect("import should succeed");
    let mut errors = Vec::new();

    check_eq!(errors, choreography.name, "ChoreoName");
    check!(errors, !choreography.roles.is_empty(), "roles should exist");
    check!(
        errors,
        !choreography.dancers.is_empty(),
        "dancers should exist"
    );
    check!(
        errors,
        !choreography.scenes.is_empty(),
        "scenes should exist"
    );

    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn export_round_trip() {
    let json = include_str!("data/Test.choreo");
    let choreography = import(json).expect("import should succeed");

    let exported = export(&choreography).expect("export should succeed");
    let round_trip = import(&exported).expect("re-import should succeed");
    let mut errors = Vec::new();

    check_eq!(errors, round_trip.name, choreography.name);
    check_eq!(errors, round_trip.roles.len(), choreography.roles.len());
    check_eq!(errors, round_trip.dancers.len(), choreography.dancers.len());
    check_eq!(errors, round_trip.scenes.len(), choreography.scenes.len());

    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn import_minimal_choreo_defaults_missing_dto_fields() {
    let json = r#"{
        "Settings": {},
        "Floor": {},
        "Roles": [{}],
        "Dancers": [],
        "Scenes": [{}]
    }"#;

    let result = import(json);

    assert!(result.is_ok());
}

#[test]
fn dancer_deserialization_defaults_missing_fields() {
    let result: Dancer = serde_json::from_str("{}").expect("dancer should deserialize");

    assert_eq!(result, Dancer::default());
}

#[test]
fn position_deserialization_defaults_missing_coordinates() {
    let result: Position = serde_json::from_str("{}").expect("position should deserialize");

    assert_eq!(result, Position::default());
}
