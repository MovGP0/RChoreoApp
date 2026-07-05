#![allow(unreachable_pub)]

use std::collections::HashSet;

use choreo_models::Colors;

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

fn assert_no_errors(errors: Vec<String>) {
    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn named_web_color_count_matches_reference() {
    assert_eq!(149, Colors::named_web_color_count());
}

#[test]
fn named_web_color_names_are_unique() {
    let names: Vec<&str> = Colors::named_web_color_names().collect();
    let unique_names: HashSet<&str> = names.iter().copied().collect();

    assert_eq!(names.len(), unique_names.len());
}

#[test]
fn known_aliases_and_css4_color_are_present() {
    let aqua = Colors::named_web_color("aqua").expect("aqua must exist");
    let cyan = Colors::named_web_color("cyan").expect("cyan must exist");

    let gray = Colors::named_web_color("gray").expect("gray must exist");
    let grey = Colors::named_web_color("grey").expect("grey must exist");

    let rebecca_purple =
        Colors::named_web_color("rebeccapurple").expect("rebeccapurple must exist");

    let mut errors = Vec::new();

    check_eq!(errors, aqua, cyan);
    check_eq!(errors, gray, grey);
    check_eq!(errors, rebecca_purple.r, 102);
    check_eq!(errors, rebecca_purple.g, 51);
    check_eq!(errors, rebecca_purple.b, 153);
    check_eq!(errors, rebecca_purple.a, 255);

    assert_no_errors(errors);
}

#[test]
fn named_web_color_lookup_is_case_insensitive_and_includes_transparent() {
    let tomato = Colors::named_web_color("ToMaTo").expect("tomato must exist");
    let transparent = Colors::named_web_color("transparent").expect("transparent must exist");

    let mut errors = Vec::new();

    check_eq!(errors, tomato.r, 255);
    check_eq!(errors, tomato.g, 99);
    check_eq!(errors, tomato.b, 71);
    check_eq!(errors, tomato.a, 255);
    check_eq!(errors, transparent.r, 0);
    check_eq!(errors, transparent.g, 0);
    check_eq!(errors, transparent.b, 0);
    check_eq!(errors, transparent.a, 0);

    assert_no_errors(errors);
}
