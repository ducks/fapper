#![no_std]
#![no_main]
use core::{
    ffi::{CStr, c_void},
    sync::atomic::{AtomicU8, Ordering},
};
use fapper::{Button, Frame, duck::Duck};
use flipperzero_rt::{entry, manifest};
use flipperzero_sys::{self as sys, furi::UnsafeRecord};
manifest!(name = "GPD-01", stack_size = 4096);
entry!(run);

const UPDATE: u32 = 1;
const EXIT: u32 = 2;
const CLOSED: u32 = 4;

// Shared only through firmware queue, thread flags and an atomic event latch.
struct Link {
    rpc: *mut sys::RpcAppSystem,
    inbox: *mut sys::FuriMessageQueue,
    owner: sys::FuriThreadId,
    key: AtomicU8,
}
struct Screen<'a> {
    link: &'a Link,
    duck: Duck,
    frame: Frame,
}
unsafe extern "C" fn receive(event: *const sys::RpcAppSystemEvent, ctx: *mut c_void) {
    unsafe {
        let link = &*ctx.cast::<Link>();
        let event = &*event;
        let mut accepted = false;
        match event.type_ {
            sys::RpcAppEventTypeSessionClose => {
                sys::furi_thread_flags_set(link.owner, CLOSED);
                return;
            }
            sys::RpcAppEventTypeAppExit => {
                sys::rpc_system_app_confirm(link.rpc, true);
                sys::furi_thread_flags_set(link.owner, EXIT);
                return;
            }
            sys::RpcAppEventTypeDataExchange
                if event.data.type_ == sys::RpcAppSystemEventDataTypeBytes =>
            {
                let bytes = event.data.__bindgen_anon_1.bytes;
                if !bytes.ptr.is_null() && (2..=15).contains(&bytes.size) {
                    let data = core::slice::from_raw_parts(bytes.ptr, bytes.size);
                    if data == b"1?" {
                        let key = link.key.swap(0, Ordering::Relaxed);
                        if key != 0 {
                            sys::rpc_system_app_exchange_data(link.rpc, &key, 1);
                        }
                        accepted = true;
                    } else if Duck::default().message(data) {
                        let mut packet = [0u8; 16];
                        packet[0] = data.len() as u8;
                        packet[1..=data.len()].copy_from_slice(data);
                        accepted =
                            sys::furi_message_queue_put(link.inbox, packet.as_ptr().cast(), 0)
                                == sys::FuriStatusOk;
                        if accepted {
                            sys::furi_thread_flags_set(link.owner, UPDATE);
                        }
                    }
                }
            }
            _ => {}
        }
        sys::rpc_system_app_confirm(link.rpc, accepted);
    }
}
// Only GUI callbacks mutate Screen. The application thread owns its lifetime.
unsafe extern "C" fn draw(canvas: *mut sys::Canvas, ctx: *mut c_void) {
    unsafe {
        let s = &mut *ctx.cast::<Screen>();
        let mut packet = [0u8; 16];
        if sys::furi_message_queue_get(s.link.inbox, packet.as_mut_ptr().cast(), 0)
            == sys::FuriStatusOk
        {
            s.duck.message(&packet[1..=packet[0] as usize]);
        }
        s.duck.render(&mut s.frame);
        sys::canvas_set_bitmap_mode(canvas, false);
        sys::canvas_draw_xbm(canvas, 0, 0, 128, 64, s.frame.0.as_ptr());
    }
}
unsafe extern "C" fn input(event: *mut sys::InputEvent, ctx: *mut c_void) {
    unsafe {
        if (*event).type_ != sys::InputTypePress {
            return;
        }
        let s = &mut *ctx.cast::<Screen>();
        let (key, code) = match (*event).key {
            sys::InputKeyOk => (Button::Ok, b'O'),
            sys::InputKeyBack => (Button::Back, b'B'),
            sys::InputKeyLeft => (Button::Left, b'L'),
            sys::InputKeyRight => (Button::Right, b'R'),
            sys::InputKeyUp => (Button::Up, b'U'),
            sys::InputKeyDown => (Button::Down, b'D'),
            _ => return,
        };
        s.link.key.store(code, Ordering::Relaxed);
        s.duck.press(key);
        sys::furi_thread_flags_set(s.link.owner, if s.duck.exited() { EXIT } else { UPDATE });
    }
}
fn run(args: Option<&CStr>) -> i32 {
    let rpc = args
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.strip_prefix("RPC "))
        .filter(|s| s.len() == 8)
        .and_then(|s| usize::from_str_radix(s, 16).ok())
        .unwrap_or(0) as *mut sys::RpcAppSystem;
    unsafe {
        let gui = UnsafeRecord::open(c"gui");
        let port = sys::view_port_alloc();
        let link = Link {
            rpc,
            inbox: sys::furi_message_queue_alloc(1, 16),
            key: AtomicU8::new(0),
            owner: sys::furi_thread_get_current_id(),
        };
        let mut screen = Screen {
            link: &link,
            duck: Duck::default(),
            frame: Frame::default(),
        };
        let ptr = (&raw mut screen).cast();
        sys::view_port_draw_callback_set(port, Some(draw), ptr);
        sys::view_port_input_callback_set(port, Some(input), ptr);
        if !rpc.is_null() {
            sys::rpc_system_app_set_callback(
                rpc,
                Some(receive),
                (&raw const link).cast_mut().cast(),
            );
        }
        sys::gui_add_view_port(gui.as_ptr(), port, sys::GuiLayerFullscreen);
        loop {
            let flags = sys::furi_thread_flags_wait(
                UPDATE | EXIT | CLOSED,
                sys::FuriFlagWaitAny.0,
                sys::FuriWaitForever.0,
            );
            if flags & (EXIT | CLOSED | 0x80000000) != 0 {
                break;
            }
            sys::view_port_update(port);
        }
        if !rpc.is_null() {
            sys::rpc_system_app_set_callback(rpc, None, core::ptr::null_mut());
        }
        sys::view_port_enabled_set(port, false);
        sys::gui_remove_view_port(gui.as_ptr(), port);
        sys::view_port_free(port);
        sys::furi_message_queue_free(link.inbox);
    }
    0
}
