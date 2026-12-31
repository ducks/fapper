//! GPD-01. A single screen with a bounded, local mock companion protocol.
use crate::{Button, Frame};
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_4X6},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    #[default]
    Idle,
    Listening,
    Thinking,
    Responding,
}

#[derive(Default)]
pub struct Duck {
    mode: Mode,
    online: bool,
    exited: bool,
    text: [u8; 12],
    len: usize,
    previous: bool,
}
impl Duck {
    pub fn exited(&self) -> bool {
        self.exited
    }
    pub fn message(&mut self, msg: &[u8]) -> bool {
        let mode = match msg {
            b"1D" => {
                *self = Self::default();
                return true;
            }
            b"1I" => Mode::Idle,
            b"1L" => Mode::Listening,
            b"1T" => Mode::Thinking,
            [b'1', b'R', b':', s @ ..]
                if (1..=12).contains(&s.len()) && s.iter().all(|b| (32..=126).contains(b)) =>
            {
                self.text[..s.len()].copy_from_slice(s);
                self.len = s.len();
                Mode::Responding
            }
            _ => return false,
        };
        self.mode = mode;
        self.online = true;
        self.previous = false;
        true
    }
    pub fn press(&mut self, key: Button) {
        use Mode::*;
        match key {
            Button::Ok => {
                self.mode = match self.mode {
                    Idle => Listening,
                    Listening => Thinking,
                    Thinking => Responding,
                    Responding => Idle,
                }
            }
            Button::Back if self.mode == Idle => self.exited = true,
            Button::Back => self.mode = Idle,
            Button::Left | Button::Up => self.previous = true,
            Button::Right | Button::Down => self.previous = false,
        }
    }
    pub fn render(&self, frame: &mut Frame) {
        use Mode::*;
        frame.0.fill(0);
        // Native pixel spans sampled at cell centers in the four 362 × 181 panels.
        // Coordinates are half-open. All four bills share the same centerline.
        let mut bar = |x: usize, y: usize, width: usize, height: usize, ink: bool| {
            for row in y..y + height {
                for col in x..x + width {
                    let byte = &mut frame.0[row * 16 + col / 8];
                    let mask = 1 << (col % 8);
                    if ink {
                        *byte |= mask;
                    } else {
                        *byte &= !mask;
                    }
                }
            }
        };
        bar(4, 11, 120, 1, true);
        for center in [52, 76] {
            if self.mode == Idle {
                bar(center - 3, 22, 6, 2, true);
            } else {
                for (dy, r) in [1, 2, 3, 3, 3, 3, 2, 1].into_iter().enumerate() {
                    bar(center - r, 18 + dy, 2 * r, 1, true);
                }
            }
        }
        for (dy, left) in [53, 48, 44, 42, 40, 41, 41, 42, 43, 43, 43, 45, 49, 54]
            .into_iter()
            .enumerate()
        {
            bar(left, 29 + dy, 128 - 2 * left, 1, true);
        }
        match self.mode {
            Idle => (),
            Listening => {
                for x in [25, 101] {
                    bar(x, 26, 2, 6, true);
                }
                for x in [30, 96] {
                    bar(x, 23, 2, 12, true);
                }
            }
            Thinking => {
                for x in [93, 99, 105] {
                    bar(x, 17, 2, 2, true);
                }
            }
            Responding => {
                for (y, left, width) in [(34, 47, 3), (35, 47, 9), (36, 50, 14), (37, 58, 6)] {
                    bar(left, y, width, 1, false);
                    bar(128 - left - width, y, width, 1, false);
                }
            }
        }

        let (state, action) = match self.mode {
            Idle => ("IDLE", "OK: ASK THE DUCK"),
            Listening => ("LISTENING", "BACK: CANCEL"),
            Thinking => ("THINKING", "PROCESSING..."),
            Responding => ("RESPONDING", "OK: CONTINUE"),
        };
        let mut text = |s: &str, x, y| {
            Text::with_baseline(
                s,
                Point::new(x, y),
                MonoTextStyle::new(&FONT_4X6, BinaryColor::On),
                Baseline::Top,
            )
            .draw(frame)
            .unwrap();
        };
        text("GPD-01", 5, 4);
        if self.online {
            text("USB", 112, 4);
        } else {
            text("LOCAL", 104, 4);
        }
        // Keep received text available on the history view, off the expression itself.
        let (label, prompt) = if self.previous {
            let line = if self.len == 0 {
                "NO REPLY"
            } else {
                core::str::from_utf8(&self.text[..self.len]).unwrap()
            };
            ("LAST REPLY", line)
        } else {
            (state, action)
        };
        text(label, 64 - 2 * label.len() as i32, 48);
        text(prompt, 64 - 2 * prompt.len() as i32, 57);
    }
}

#[test]
fn bounded() {
    let mut d = Duck::default();
    for bad in [
        b"1R:".as_slice(),
        b"1R:0123456789012",
        b"1R:\n",
        b"2I",
        b"1",
    ] {
        assert!(!d.message(bad));
    }
    assert!(d.message(b"1R:012345678901"));
    assert!(d.online);
    assert!(d.message(b"1D"));
    assert!(!d.online);
    assert!(d.message(b"1I"));
    assert!(d.online);
}

#[test]
fn usb_expressions_match_reference_snapshots() {
    let mut duck = Duck::default();
    assert!(duck.message(b"1I"));
    let mut frame = Frame::default();
    for (mode, golden) in [
        (Mode::Idle, include_bytes!("online.pbm")),
        (Mode::Listening, include_bytes!("ask.pbm")),
        (Mode::Thinking, include_bytes!("wait.pbm")),
        (Mode::Responding, include_bytes!("reply.pbm")),
        (Mode::Idle, include_bytes!("online.pbm")),
    ] {
        assert_eq!(duck.mode, mode);
        duck.render(&mut frame);
        assert_eq!(&golden[..10], b"P4\n128 64\n");
        for (y, (row, expected)) in frame
            .0
            .chunks_exact(16)
            .zip(golden[10..].chunks_exact(16))
            .enumerate()
        {
            assert!(
                row.iter()
                    .zip(expected)
                    .all(|(a, b)| a.reverse_bits() == *b),
                "{mode:?} differs on row {y}"
            );
        }
        duck.press(Button::Ok);
    }
}
