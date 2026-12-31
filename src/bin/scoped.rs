//! Compile-only comparison. flipper-platform 0.3 binds API 87.1.
#![no_std]
#![no_main]
use core::ffi::CStr;
use fapper::{Button, Frame, navigation::Navigation};
use flipper_platform::{
    input::{InputEvent, Key, Press},
    view_port::ViewPort,
};
use flipperzero_rt::{entry, manifest};
use flipperzero_sys as sys;
use spin::Mutex;

manifest!(name = "Fapper", stack_size = 4096);
entry!(run);
fn run(_: Option<&CStr>) -> i32 {
    let owner = unsafe { sys::furi_thread_get_current_id() } as usize;
    let model = Mutex::new((Navigation::default(), Frame::default()));
    let mut status = 0;
    ViewPort::scoped(
        &|canvas| {
            let mut guard = model.try_lock().expect("serialized GUI");
            let (app, frame) = &mut *guard;
            app.render(frame);
            canvas.draw_xbm(0, 0, 128, 64, &frame.0);
        },
        &|InputEvent { key, press }| {
            if press != Press::Pressed {
                return;
            }
            let key = match key {
                Key::Ok => Button::Ok,
                Key::Back => Button::Back,
                Key::Up => Button::Up,
                Key::Down => Button::Down,
                Key::Left => Button::Left,
                Key::Right => Button::Right,
            };
            let mut guard = model.try_lock().expect("serialized GUI");
            guard.0.press(key);
            unsafe {
                sys::furi_thread_flags_set(owner as _, if guard.0.exited() { 2 } else { 1 });
            }
        },
        |port| loop {
            let flags = unsafe {
                sys::furi_thread_flags_wait(3, sys::FuriFlagWaitAny.0, sys::FuriWaitForever.0)
            };
            if flags & 0x80000000 != 0 {
                status = 1;
                break;
            }
            if flags & 2 != 0 {
                break;
            }
            port.request_redraw();
        },
    );
    status
}
