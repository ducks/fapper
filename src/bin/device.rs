#![no_std]
#![no_main]

use core::ffi::{CStr, c_void};
use fapper::Button;
#[cfg(not(feature = "native-probe"))]
use fapper::{Frame, HEIGHT, WIDTH};
use flipperzero_rt::{entry, manifest};
use flipperzero_sys::{self as sys, furi::UnsafeRecord};

manifest!(name = "Fapper", stack_size = 4096);
entry!(run);

const REDRAW: u32 = 1;
const EXIT: u32 = 2;

#[cfg(feature = "metrics")]
#[derive(Default)]
struct Samples {
    draw: [u32; 16],
    input: [u32; 16],
    draws: usize,
    presses: usize,
    gui_stack: u32,
}

struct Context {
    #[cfg(feature = "metrics")]
    samples: Samples,
    owner: sys::FuriThreadId,
    state: Counter,
    #[cfg(not(feature = "native-probe"))]
    frame: Frame,
}

// Both callbacks run under the GUI and viewport locks. Only callbacks
// access Context between add and remove. Never wait on the app here.
#[cfg(not(feature = "native-probe"))]
unsafe extern "C" fn draw(canvas: *mut sys::Canvas, data: *mut c_void) {
    unsafe {
        let ctx = &mut *data.cast::<Context>();
        #[cfg(feature = "metrics")]
        let start = sys::furi_get_tick();
        ctx.state.render(&mut ctx.frame);
        sys::canvas_set_bitmap_mode(canvas, false);
        sys::canvas_draw_xbm(canvas, 0, 0, WIDTH, HEIGHT, ctx.frame.0.as_ptr());
        #[cfg(feature = "metrics")]
        {
            let s = &mut ctx.samples;
            if s.draws < s.draw.len() {
                s.draw[s.draws] = sys::furi_get_tick().wrapping_sub(start);
                s.draws += 1;
            }
            s.gui_stack = sys::furi_thread_get_stack_space(sys::furi_thread_get_current_id());
        }
    }
}

// Size comparison only. Same lifecycle, firmware font and formatting.
#[cfg(feature = "native-probe")]
unsafe extern "C" fn draw(canvas: *mut sys::Canvas, data: *mut c_void) {
    unsafe {
        let ctx = &mut *data.cast::<Context>();
        let mut line = [0u8; 18];
        sys::__wrap_snprintf(
            line.as_mut_ptr().cast(),
            line.len(),
            c"COUNT: %u".as_ptr(),
            ctx.state.count(),
        );
        sys::canvas_set_font(canvas, sys::FontSecondary);
        sys::canvas_draw_str(canvas, 3, 10, c"FAPPER".as_ptr());
        sys::canvas_draw_line(canvas, 3, 12, 124, 12);
        sys::canvas_draw_str(canvas, 3, 25, c"HELLO, WORLD.".as_ptr());
        sys::canvas_draw_str(canvas, 3, 41, line.as_ptr().cast());
        sys::canvas_draw_str(canvas, 3, 61, c"[OK] INCREMENT".as_ptr());
    }
}

unsafe extern "C" fn input(event: *mut sys::InputEvent, data: *mut c_void) {
    unsafe {
        if (*event).type_ != sys::InputTypePress {
            return;
        }
        let button = match (*event).key {
            sys::InputKeyOk => Button::Ok,
            sys::InputKeyBack => Button::Back,
            sys::InputKeyUp => Button::Up,
            sys::InputKeyDown => Button::Down,
            sys::InputKeyLeft => Button::Left,
            sys::InputKeyRight => Button::Right,
            _ => return,
        };
        let ctx = &mut *data.cast::<Context>();
        #[cfg(feature = "metrics")]
        let start = sys::furi_get_tick();
        ctx.state.press(button);
        #[cfg(feature = "negative")]
        if ctx.state.suppress(button) {
            return;
        }
        #[cfg(feature = "metrics")]
        {
            let s = &mut ctx.samples;
            if s.presses < s.input.len() {
                s.input[s.presses] = sys::furi_get_tick().wrapping_sub(start);
                s.presses += 1;
            }
        }
        sys::furi_thread_flags_set(ctx.owner, if ctx.state.exited() { EXIT } else { REDRAW });
    }
}

fn run(_args: Option<&CStr>) -> i32 {
    // Context stays in this stack frame until synchronous removal.
    unsafe {
        #[cfg(feature = "metrics")]
        let (start, early) = (sys::furi_get_tick(), sys::memmgr_get_free_heap());
        let gui = UnsafeRecord::open(c"gui");
        let port = sys::view_port_alloc();
        let mut context = Context {
            #[cfg(feature = "metrics")]
            samples: Samples::default(),
            owner: sys::furi_thread_get_current_id(),
            #[cfg(not(feature = "negative"))]
            state: Counter::default(),
            #[cfg(feature = "negative")]
            state: Counter::new(_args.map(CStr::to_bytes).unwrap_or_default()),
            #[cfg(not(feature = "native-probe"))]
            frame: Frame::default(),
        };
        let data = (&raw mut context).cast();
        sys::view_port_draw_callback_set(port, Some(draw), data);
        sys::view_port_input_callback_set(port, Some(input), data);
        sys::gui_add_view_port(gui.as_ptr(), port, sys::GuiLayerFullscreen);
        #[cfg(feature = "metrics")]
        let (init, ready) = (
            sys::furi_get_tick().wrapping_sub(start),
            sys::memmgr_get_free_heap(),
        );
        let status = loop {
            let flags = sys::furi_thread_flags_wait(
                REDRAW | EXIT,
                sys::FuriFlagWaitAny.0,
                #[cfg(not(feature = "negative"))]
                sys::FuriWaitForever.0,
                #[cfg(feature = "negative")]
                4000,
            );
            if flags & 0x80000000 != 0 {
                break 1;
            }
            if flags & EXIT != 0 {
                break 0;
            }
            sys::view_port_update(port);
        };
        #[cfg(feature = "metrics")]
        let end = sys::furi_get_tick();
        sys::view_port_enabled_set(port, false);
        sys::gui_remove_view_port(gui.as_ptr(), port);
        sys::view_port_free(port);
        #[cfg(feature = "metrics")]
        {
            drop(gui);
            let teardown = sys::furi_get_tick().wrapping_sub(end);
            // Allow the same CDC port to switch from CLI input to log capture.
            #[cfg(feature = "automatic-log")]
            sys::furi_delay_ms(1200);
            let s = &context.samples;
            sys::furi_log_print_format(sys::FuriLogLevelInfo,c"Fapper".as_ptr(),
                c"early=%u ready=%u removed=%u app_stack=%u gui_stack=%u init_ticks=%u teardown_ticks=%u".as_ptr(),
                early,ready,sys::memmgr_get_free_heap(),sys::furi_thread_get_stack_space(context.owner),s.gui_stack,init,teardown);
            for &ticks in &s.draw[..s.draws] {
                sys::furi_log_print_format(
                    sys::FuriLogLevelInfo,
                    c"Fapper".as_ptr(),
                    c"draw_ticks=%u".as_ptr(),
                    ticks,
                );
            }
            for &ticks in &s.input[..s.presses] {
                sys::furi_log_print_format(
                    sys::FuriLogLevelInfo,
                    c"Fapper".as_ptr(),
                    c"input_ticks=%u".as_ptr(),
                    ticks,
                );
            }
        }
        status
    }
}

#[cfg(not(feature = "navigation"))]
use fapper::Counter;
#[cfg(feature = "negative")]
#[path = "../../fixtures/regressions/control.rs"]
mod control;
#[cfg(feature = "negative")]
use control::Control as Counter;
#[cfg(all(feature = "navigation", not(feature = "negative")))]
use fapper::navigation::Navigation as Counter;
