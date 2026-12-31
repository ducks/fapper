use fapper::{Button, Frame, HEIGHT, WIDTH};
use sdl2::{event::Event, keyboard::Keycode, pixels::Color};
use std::{env, fs};

fn save(frame: &Frame, path: &str) -> Result<(), String> {
    let mut bytes = format!("P4\n{WIDTH} {HEIGHT}\n").into_bytes();
    bytes.extend(frame.0.iter().map(|b| b.reverse_bits()));
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let mut state = Counter::default();
    let mut args = env::args().skip(1).peekable();
    #[cfg(feature = "duck")]
    if args.peek().is_some_and(|s| s == "--duck") {
        args.next();
        let mut duck = fapper::duck::Duck::default();
        duck.message(b"1I"); // Simulate an attached host, as in the reference.
        return simulate(
            args,
            |event, frame| {
                if let Some(key) = event {
                    duck.press(key);
                }
                duck.render(frame);
                duck.exited()
            },
            (Color::RGB(239, 164, 61), Color::RGB(73, 49, 28)),
        );
    }
    let headless = args.peek().is_some_and(|s| s == "--headless");
    simulate(
        args,
        |event, frame| {
            if let Some(key) = event {
                state.press(key);
            }
            state.render(frame);
            state.exited()
        },
        (Color::RGB(255, 161, 43), Color::RGB(35, 22, 12)),
    )?;
    if headless {
        println!("count={} exited={}", state.count(), state.exited());
    }
    Ok(())
}

fn simulate(
    mut args: impl Iterator<Item = String>,
    mut update: impl FnMut(Option<Button>, &mut Frame) -> bool,
    (paper, ink): (Color, Color),
) -> Result<(), String> {
    let mut frame = Frame::default();
    let mut exited = update(None, &mut frame);
    if let Some(flag) = args.next() {
        let usage = "usage: sim --headless FILE.pbm [UP|DOWN|LEFT|RIGHT|OK|BACK ...]";
        if flag != "--headless" {
            return Err(usage.into());
        }
        let path = args.next().ok_or(usage)?;
        for key in args {
            let key = match key.as_str() {
                "UP" => Button::Up,
                "DOWN" => Button::Down,
                "LEFT" => Button::Left,
                "RIGHT" => Button::Right,
                "OK" => Button::Ok,
                "BACK" => Button::Back,
                _ => return Err(usage.into()),
            };
            if !exited {
                exited = update(Some(key), &mut frame);
            }
        }
        return save(&frame, &path);
    }

    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let window = video
        .window(
            "Fapper   |   Enter: OK    Esc: Back    S: snapshot",
            WIDTH as u32 * 6,
            HEIGHT as u32 * 6,
        )
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window
        .into_canvas()
        .software()
        .build()
        .map_err(|e| e.to_string())?;
    canvas.set_scale(6., 6.)?;
    let mut events = sdl.event_pump()?;
    while !exited {
        canvas.set_draw_color(paper);
        canvas.clear();
        canvas.set_draw_color(ink);
        for (i, b) in frame.0.iter().enumerate() {
            for bit in 0..8 {
                if b & (1 << bit) != 0 {
                    let n = i * 8 + bit;
                    canvas.fill_rect(sdl2::rect::Rect::new(
                        (n % WIDTH) as _,
                        (n / WIDTH) as _,
                        1,
                        1,
                    ))?;
                }
            }
        }
        canvas.present();
        match events.wait_event() {
            Event::Quit { .. } => break,
            Event::KeyDown {
                keycode: Some(key),
                repeat: false,
                ..
            } => {
                exited = update(
                    Some(match key {
                        Keycode::Return | Keycode::Space => Button::Ok,
                        Keycode::Escape | Keycode::Backspace => Button::Back,
                        Keycode::Up => Button::Up,
                        Keycode::Down => Button::Down,
                        Keycode::Left => Button::Left,
                        Keycode::Right => Button::Right,
                        Keycode::S => {
                            save(&frame, "snapshot.pbm")?;
                            continue;
                        }
                        _ => continue,
                    }),
                    &mut frame,
                )
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "shared/replay.rs"]
mod replay;
#[test]
fn window_replay() {
    use sdl2::keyboard::Mod;
    sdl2::hint::set("SDL_VIDEODRIVER", "dummy");
    let sdl = sdl2::init().unwrap();
    let events = sdl.event().unwrap();
    let mut keys = vec![];
    for step in replay::steps() {
        if let replay::Step::Press(button) = step {
            let key = if button == Button::Ok {
                Keycode::Return
            } else {
                Keycode::Escape
            };
            keys.extend([(key, false), (key, true)]);
        }
    }
    #[cfg(feature = "navigation")]
    {
        keys.insert(0, (Keycode::Return, false));
        keys.push((Keycode::Escape, false));
    }
    for (key, repeat) in keys {
        events
            .push_event(Event::KeyDown {
                timestamp: 0,
                window_id: 0,
                keycode: Some(key),
                scancode: None,
                keymod: Mod::NOMOD,
                repeat,
            })
            .unwrap();
    }
    events.push_event(Event::Quit { timestamp: 0 }).unwrap();
    let mut state = Counter::default();
    simulate(
        std::iter::empty(),
        |event, frame| {
            if let Some(key) = event {
                state.press(key);
            }
            state.render(frame);
            state.exited()
        },
        (Color::WHITE, Color::BLACK),
    )
    .unwrap();
    assert!(state.exited());
    assert_eq!(state.count(), 3);
}

#[cfg(not(feature = "navigation"))]
use fapper::Counter;
#[cfg(feature = "navigation")]
use fapper::navigation::Navigation as Counter;
