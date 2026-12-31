use fapper::{Button::*, Counter, Frame};
#[cfg(not(feature = "navigation"))]
use std::{fs, process::Command};

#[test]
fn restart_and_replay() {
    for _ in 0..1000 {
        let mut app = Counter::default();
        for button in [Up, Down, Left, Right] {
            app.press(button);
        }
        assert_eq!(app.count(), 0);
        for n in 1..=3 {
            app.press(Ok);
            assert_eq!(app.count(), n);
            assert!(!app.exited());
        }
        app.press(Back);
        app.press(Ok);
        assert!(app.exited());
        assert_eq!(app.count(), 3);
    }
}

#[test]
fn packed_pixels() {
    let mut frame = Frame::default();
    assert_eq!(size_of::<Frame>(), 1024);
    let mut app = Counter::default();
    for (n, golden) in [
        (0, include_bytes!("zero.pbm")),
        (3, include_bytes!("three.pbm")),
    ] {
        while app.count() < n {
            app.press(Ok);
        }
        frame.0.fill(255);
        app.render(&mut frame);
        assert_eq!(frame.0.map(u8::reverse_bits), golden[10..]);
    }
}

#[cfg(not(feature = "navigation"))]
#[test]
fn cli_replay() {
    let file = std::env::temp_dir().join(format!("counter-{}.pbm", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_sim"))
        .arg("--headless")
        .arg(&file)
        .args(["OK", "OK", "OK", "BACK"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"count=3 exited=true\n");
    assert_eq!(fs::read(&file).unwrap(), include_bytes!("three.pbm"));
    fs::remove_file(file).unwrap();
}

#[cfg(not(feature = "navigation"))]
#[path = "../src/bin/shared/replay.rs"]
mod replay;
#[cfg(not(feature = "navigation"))]
#[test]
fn fixture_state_and_headless() {
    use replay::Step;
    let mut app = Counter::default();
    let mut keys = vec![];
    let file = std::env::temp_dir().join(format!("replay-{}.pbm", std::process::id()));
    for step in replay::steps() {
        match step {
            Step::Launch => app = Counter::default(),
            Step::Press(key) => {
                app.press(key);
                keys.push(if key == Ok { "OK" } else { "BACK" });
            }
            Step::Screen(n) => {
                assert_eq!(app.count(), n);
                assert!(!app.exited());
                let mut frame = Frame::default();
                app.render(&mut frame);
                let out = Command::new(env!("CARGO_BIN_EXE_sim"))
                    .arg("--headless")
                    .arg(&file)
                    .args(&keys)
                    .output()
                    .unwrap();
                assert!(out.status.success());
                assert_eq!(
                    fs::read(&file).unwrap()[10..],
                    frame.0.map(u8::reverse_bits)
                );
            }
            Step::Exited => assert!(app.exited()),
        }
    }
    fs::remove_file(file).unwrap();
}
