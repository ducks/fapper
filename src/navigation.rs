//! Bounded two-screen experiment. Diagnostics is an inline status readout.
use super::*;
#[derive(Default, PartialEq, Debug, Clone, Copy)]
pub enum Screen {
    #[default]
    Menu,
    Counter,
}
#[derive(Default)]
pub struct Navigation {
    pub screen: Screen,
    pub diagnostics: bool,
    show_status: bool,
    counter: Counter,
}
impl Navigation {
    pub fn count(&self) -> u32 {
        self.counter.count()
    }
    pub fn exited(&self) -> bool {
        self.counter.exited()
    }
    pub fn press(&mut self, key: Button) {
        if self.exited() {
            return;
        }
        match (self.screen, key) {
            (Screen::Menu, Button::Up | Button::Down | Button::Right | Button::Left) => {
                self.diagnostics = !self.diagnostics;
                self.show_status = false;
            }
            (Screen::Menu, Button::Ok) if self.diagnostics => self.show_status = !self.show_status,
            (Screen::Menu, Button::Ok) => self.screen = Screen::Counter,
            (Screen::Counter, Button::Back) => self.screen = Screen::Menu,
            _ => self.counter.press(key),
        }
    }
    pub fn render(&self, frame: &mut Frame) {
        frame.0.fill(0);
        let ink = BinaryColor::On;
        let mut label = |s: &str, x, y| {
            Text::with_baseline(
                s,
                Point::new(x, y),
                MonoTextStyle::new(&FONT_6X10, ink),
                Baseline::Top,
            )
            .draw(frame)
            .unwrap();
        };
        match self.screen {
            Screen::Menu => {
                label("FAPPER", 3, 1);
                label(">", 3, if self.diagnostics { 30 } else { 17 });
                label("Counter", 13, 17);
                label("Diagnostics", 13, 30);
                label(
                    if self.show_status {
                        "128x64  1 BPP"
                    } else {
                        "[OK] SELECT"
                    },
                    3,
                    52,
                );
            }
            Screen::Counter => {
                label("COUNTER", 3, 1);
                let mut digits = [b'0'; 10];
                let mut n = self.count();
                let mut pos = 10;
                loop {
                    pos -= 1;
                    digits[pos] += (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                label("COUNT:", 3, 20);
                label(core::str::from_utf8(&digits[pos..]).unwrap(), 45, 20);
                label("[OK] INCREMENT", 3, 41);
                label("[BACK] RETURN", 3, 52);
            }
        }
        Line::new(Point::new(3, 12), Point::new(124, 12))
            .into_styled(PrimitiveStyle::with_stroke(ink, 1))
            .draw(frame)
            .unwrap();
    }
}
#[test]
fn traversal() {
    let mut app = Navigation::default();
    let mut a = Frame::default();
    let mut b = Frame::default();
    app.render(&mut a);
    app.press(Button::Down);
    app.render(&mut b);
    assert_ne!(a.0, b.0);
    assert!(app.diagnostics);
    app.press(Button::Ok);
    assert!(app.show_status);
    app.press(Button::Up);
    app.render(&mut b);
    assert_eq!(a.0, b.0);
    for k in [Button::Ok, Button::Ok, Button::Back] {
        app.press(k)
    }
    assert_eq!(app.screen, Screen::Menu);
    assert_eq!(app.count(), 1);
    assert!(!app.exited());
    app.press(Button::Back);
    assert!(app.exited());
}
