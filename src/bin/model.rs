//! Headless application models and isolated negative controls.
use fapper::{Button, Counter, Frame, duck::Duck, navigation::Navigation};
use std::io::BufRead;
fn main() {
    let app = std::env::args().nth(1).unwrap();
    let mutation = std::env::args().nth(2).unwrap();
    let mut counter = Counter::default();
    let mut nav = Navigation::default();
    let mut duck = Duck::default();
    let mut dirty = true;
    let mut bridge = false;
    if mutation == "initial" {
        counter.press(Button::Ok)
    }
    if mutation == "selection" {
        nav.press(Button::Down)
    }
    println!("READY");
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (op, arg) = line.split_once(' ').unwrap_or((&line, ""));
        let exited = counter.exited() || nav.exited() || duck.exited();
        match op {
            "launch" => bridge = arg == "bridge",
            "send" => {
                if !duck.message(if mutation == "truncated" {
                    b"1"
                } else {
                    arg.as_bytes()
                }) {
                    println!("invalid protocol");
                    return;
                }
                dirty = true;
            }
            "key" | "short" | "long" => {
                let key = match arg {
                    "ok" => Button::Ok,
                    "back" => Button::Back,
                    "left" => Button::Left,
                    "right" => Button::Right,
                    "up" => Button::Up,
                    "down" => Button::Down,
                    _ => panic!(),
                };
                dirty = true;
                match app.as_str() {
                    "navigation" => nav.press(key),
                    "duck" => {
                        duck.press(key);
                        if bridge {
                            println!("EVENT {:?}", [arg.as_bytes()[0].to_ascii_uppercase()]);
                        }
                    }
                    _ => match (mutation.as_str(), key) {
                        ("double", Button::Ok) => {
                            counter.press(key);
                            counter.press(key)
                        }
                        ("stuck", Button::Ok) | ("back", Button::Back) => (),
                        ("missing", Button::Ok) => dirty = false,
                        ("early", Button::Ok) => counter.press(Button::Back),
                        _ => counter.press(key),
                    },
                }
            }
            "status" => {
                if !exited {
                    println!("BUSY")
                }
            }
            "frame" if exited => {
                println!("unexpected exit");
                return;
            }
            "frame" if dirty => {
                let mut frame = Frame::default();
                match app.as_str() {
                    "navigation" => nav.render(&mut frame),
                    "duck" => duck.render(&mut frame),
                    _ => counter.render(&mut frame),
                }
                if mutation == "shift" {
                    for row in frame.0[..176].chunks_exact_mut(16) {
                        let bits = u128::from_le_bytes(row.try_into().unwrap());
                        row.copy_from_slice(&(bits << 1).to_le_bytes());
                    }
                }
                if mutation == "glyph" {
                    for y in 1..11 {
                        let row = &mut frame.0[y * 16..y * 16 + 16];
                        let mut line = u128::from_le_bytes(row.try_into().unwrap());
                        line = (line & !(63 << 3)) | ((line >> 6) & (63 << 3));
                        row.copy_from_slice(&line.to_le_bytes());
                    }
                }
                print!("FRAME ");
                for b in frame.0 {
                    print!("{b:02x}")
                }
                println!();
                dirty = false;
            }
            "frame" => (),
            "done" => return,
            _ => panic!(),
        }
        println!("OK");
    }
}
