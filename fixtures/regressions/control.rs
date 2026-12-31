// Dedicated physical negative controls. No storage, global configuration or unsafe calls.
use fapper::{Button, Counter, Frame, navigation::Navigation};
#[derive(Default)]
pub struct Control {
    fault: u8,
    counter: Counter,
    nav: Navigation,
}
impl Control {
    pub fn new(name: &[u8]) -> Self {
        let mut s = Self::default();
        s.fault = match name {
            b"double" => 1,
            b"stuck" => 2,
            b"shift" => 3,
            b"glyph" => 4,
            b"selection" => {
                s.nav.press(Button::Down);
                5
            }
            b"back" => 6,
            b"early" => 7,
            b"initial" => {
                s.counter.press(Button::Ok);
                8
            }
            b"missing" => 9,
            _ => 0,
        };
        s
    }
    pub fn exited(&self) -> bool {
        self.counter.exited() || self.nav.exited()
    }
    pub fn press(&mut self, key: Button) {
        match (self.fault, key) {
            (1, Button::Ok) => {
                self.counter.press(key);
                self.counter.press(key)
            }
            (2 | 9, Button::Ok) | (6, Button::Back) => (),
            (5, _) => self.nav.press(key),
            (7, Button::Ok) => self.counter.press(Button::Back),
            _ => self.counter.press(key),
        }
    }
    pub fn suppress(&self, key: Button) -> bool {
        self.fault == 9 && key == Button::Ok
    }
    pub fn render(&self, frame: &mut Frame) {
        if self.fault == 5 {
            self.nav.render(frame);
            return;
        }
        self.counter.render(frame);
        if self.fault == 3 || self.fault == 4 {
            for row in frame.0[16..176].chunks_exact_mut(16) {
                let bits = u128::from_le_bytes(row.try_into().unwrap());
                let line = if self.fault == 3 {
                    bits << 1
                } else {
                    (bits & !(63 << 3)) | ((bits >> 6) & (63 << 3))
                };
                row.copy_from_slice(&line.to_le_bytes());
            }
        }
    }
}
