use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::choreo_main::Report;
use choreo_components::choreo_main::ChoreoMainActionHandlers;
use choreo_components::choreo_main::ChoreoMainRuntime;
use choreo_components::choreo_main::ChoreoMainRuntimeDependencies;
use choreo_components::choreo_main::OpenAudioRequested;
use choreo_components::choreo_main::actions::OpenChoreoRequested;
use choreo_components::observability::TraceContext;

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
fn external_file_routing_spec() {
    let suite = rspec::describe("external file routing", (), |spec| {
        spec.it(
            "routes choreo files to typed open-choreo handler with file metadata",
            |_| {
                let routed_choreo: Rc<RefCell<Vec<OpenChoreoRequested>>> =
                    Rc::new(RefCell::new(Vec::new()));
                let routed_choreo_for_handler = Rc::clone(&routed_choreo);

                let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                    action_handlers: ChoreoMainActionHandlers {
                        request_open_choreo: Some(Rc::new(move |request| {
                            routed_choreo_for_handler.borrow_mut().push(request);
                        })),
                        ..ChoreoMainActionHandlers::default()
                    },
                    ..ChoreoMainRuntimeDependencies::default()
                });

                let choreo_file = unique_temp_file("choreo");
                let contents = "demo choreography";
                fs::write(&choreo_file, contents).expect("test should write .choreo file");

                binding.route_external_file_path(&choreo_file.to_string_lossy());

                let routed = routed_choreo.borrow();
                let mut errors = Vec::new();

                check_eq!(errors, routed.len(), 1);
                check_eq!(
                    errors,
                    routed[0].file_path.as_deref(),
                    Some(choreo_file.to_string_lossy().as_ref())
                );
                check_eq!(
                    errors,
                    routed[0].file_name.as_deref(),
                    choreo_file.file_name().and_then(|value| value.to_str())
                );
                check_eq!(errors, routed[0].contents, contents);

                assert_no_errors(errors);

                let _ = fs::remove_file(choreo_file);
            },
        );

        spec.it("routes svg and mp3 files to image/audio handlers", |_| {
            let routed_images: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
            let routed_audio: Rc<RefCell<Vec<OpenAudioRequested>>> =
                Rc::new(RefCell::new(Vec::new()));
            let routed_images_for_handler = Rc::clone(&routed_images);
            let routed_audio_for_handler = Rc::clone(&routed_audio);

            let binding = ChoreoMainRuntime::new(ChoreoMainRuntimeDependencies {
                action_handlers: ChoreoMainActionHandlers {
                    request_open_image: Some(Rc::new(move |path| {
                        routed_images_for_handler.borrow_mut().push(path);
                    })),
                    request_open_audio: Some(Rc::new(move |request| {
                        routed_audio_for_handler.borrow_mut().push(request);
                    })),
                    ..ChoreoMainActionHandlers::default()
                },
                ..ChoreoMainRuntimeDependencies::default()
            });

            binding.route_external_file_path("C:/floor.svg");
            binding.route_external_file_path("C:/track.mp3");
            binding.route_external_file_path("C:/ignored.txt");

            let routed_images = routed_images.borrow();
            let routed_audio = routed_audio.borrow();
            let mut errors = Vec::new();

            check_eq!(errors, routed_images.as_slice(), ["C:/floor.svg"]);
            check_eq!(errors, routed_audio.len(), 1);
            check_eq!(errors, routed_audio[0].file_path, "C:/track.mp3");
            check_eq!(errors, routed_audio[0].trace_context, None::<TraceContext>);

            assert_no_errors(errors);
        });
    });

    let report = crate::choreo_main::run_suite(&suite);
    assert!(report.is_success());
}

fn unique_temp_file(extension: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let mut path = std::env::temp_dir();
    path.push(format!("rchoreo_{nanos}.{extension}"));
    path
}
