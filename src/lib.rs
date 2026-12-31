#![no_std]

use core::convert::Infallible;
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle},
    text::{Baseline, Text},
};

pub const WIDTH: usize = 128;
pub const HEIGHT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
}

#[derive(Default)]
pub struct Counter {
    count: u32,
    exited: bool,
}

impl Counter {
    pub fn count(&self) -> u32 {
        self.count
    }
    pub fn exited(&self) -> bool {
        self.exited
    }

    pub fn press(&mut self, button: Button) {
        if self.exited {
            return;
        }
        match button {
            Button::Ok => self.count = self.count.saturating_add(1),
            Button::Back => self.exited = true,
            _ => {}
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        frame.0.fill(0);
        let ink = BinaryColor::On;
        let style = MonoTextStyle::new(&FONT_6X10, ink);
        let mut line = *b"COUNT: 0000000000";
        let mut value = self.count;
        let mut end = 7;
        loop {
            line[end] += (value % 10) as u8;
            end += 1;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        line[7..end].reverse();
        let count = core::str::from_utf8(&line[..end]).unwrap();
        for (s, y) in [
            ("FAPPER", 1),
            ("HELLO, WORLD.", 16),
            (count, 32),
            ("[OK] INCREMENT", 52),
        ] {
            Text::with_baseline(s, Point::new(3, y), style, Baseline::Top)
                .draw(frame)
                .unwrap();
        }
        Line::new(Point::new(3, 12), Point::new(124, 12))
            .into_styled(PrimitiveStyle::with_stroke(ink, 1))
            .draw(frame)
            .unwrap();
    }
}

/// Horizontal XBM rows, low bit first. No padding for this display.
pub struct Frame(pub [u8; WIDTH * HEIGHT / 8]);
impl Default for Frame {
    fn default() -> Self {
        Self([0; WIDTH * HEIGHT / 8])
    }
}
impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(WIDTH as _, HEIGHT as _)
    }
}
impl DrawTarget for Frame {
    type Color = BinaryColor;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<BinaryColor>>>(
        &mut self,
        pixels: I,
    ) -> Result<(), Infallible> {
        for Pixel(Point { x, y }, color) in pixels {
            let (x, y) = (x as usize, y as usize);
            if x < WIDTH && y < HEIGHT {
                let byte = &mut self.0[y * (WIDTH / 8) + x / 8];
                let mask = 1 << (x % 8);
                match color {
                    BinaryColor::On => *byte |= mask,
                    BinaryColor::Off => *byte &= !mask,
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturates_and_renders_ten_digits() {
        let mut app = Counter {
            count: u32::MAX,
            exited: false,
        };
        app.press(Button::Ok);
        assert_eq!(app.count(), u32::MAX);
        app.render(&mut Frame::default());
    }

    #[test]
    fn xbm_order_and_clipping() {
        let mut frame = Frame::default();
        let points = [(-1, 0), (128, 0), (0, 64), (0, 0), (7, 0), (127, 63)];
        frame
            .draw_iter(points.map(|(x, y)| Pixel(Point::new(x, y), BinaryColor::On)))
            .unwrap();
        assert_eq!(frame.0[0], 129);
        assert_eq!(frame.0[1023], 128);
        assert!(frame.0[1..1023].iter().all(|&b| b == 0));
    }
}

#[cfg(feature = "navigation")]
pub mod navigation;

#[cfg(feature = "duck")]
#[path = "../examples/gpd-01/duck.rs"]
pub mod duck;
