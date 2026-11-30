//! How long the user has gone without keyboard or mouse input, if the OS says.

#[cfg(windows)]
use windows_sys::Win32::System::SystemInformation::GetTickCount;
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetLastInputInfo;
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::LASTINPUTINFO;

#[cfg(windows)]
pub fn idle_ms() -> Option<u64> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };

    // SAFETY: `info` is a valid LASTINPUTINFO with `cbSize` set, as GetLastInputInfo requires;
    // GetTickCount has no preconditions.
    unsafe {
        if GetLastInputInfo(&mut info) == 0 {
            return None;
        }

        Some(u64::from(GetTickCount().wrapping_sub(info.dwTime)))
    }
}

#[cfg(target_os = "macos")]
pub fn idle_ms() -> Option<u64> {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(
            state: i32,
            event_type: u32,
        ) -> f64;
    }
    // kCGEventSourceStateCombinedSessionState and kCGAnyInputEventType (all bits set).
    const COMBINED_SESSION_STATE: i32 = 0;
    const ANY_INPUT_EVENT: u32 = u32::MAX;
    let seconds =
        // SAFETY: plain CoreGraphics query with no pointer arguments.
        unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT) };
    (seconds.is_finite() && seconds >= 0.0).then(|| (seconds * 1000.0) as u64)
}

#[cfg(all(unix, not(target_os = "macos")))]
#[must_use]
pub fn idle_ms() -> Option<u64> {
    let on_wayland =
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    if on_wayland {
        wayland::idle_ms()
    } else {
        x11::idle_ms()
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod x11 {
    use std::{
        cell::RefCell,
        ptr,
    };

    use x11_dl::{
        xlib::{
            Display,
            Xlib,
        },
        xss::Xss,
    };

    struct Connection {
        xlib: Xlib,
        xss: Xss,
        display: *mut Display,
    }

    impl Drop for Connection {
        fn drop(&mut self) {
            // SAFETY: `display` was returned non-null by XOpenDisplay, is owned by this struct, and
            // is closed exactly once here.
            unsafe { (self.xlib.XCloseDisplay)(self.display) };
        }
    }

    thread_local! {
        static CONNECTION: RefCell<Option<Option<Connection>>> = const { RefCell::new(None) };
    }

    /// The MIT-SCREEN-SAVER extension keeps the time since the last input.
    pub fn idle_ms() -> Option<u64> {
        CONNECTION.with(|slot| {
            let mut slot = slot.borrow_mut();
            let connection = slot.get_or_insert_with(|| {
                let xlib = Xlib::open().ok()?;
                let xss = Xss::open().ok()?;
                // SAFETY: a null name makes Xlib use $DISPLAY; the result is null-checked before it
                // is used.
                let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
                (!display.is_null()).then_some(Connection {
                    xlib,
                    xss,
                    display,
                })
            });
            let connection = connection.as_ref()?;
            // SAFETY: `connection.display` is the open connection owned by `Connection`. `info` is
            // checked for null, read while valid and freed once with XFree.
            unsafe {
                let info = (connection.xss.XScreenSaverAllocInfo)();
                if info.is_null() {
                    return None;
                }
                let root =
                    (connection.xlib.XDefaultRootWindow)(connection.display);
                let queried = (connection.xss.XScreenSaverQueryInfo)(
                    connection.display,
                    root,
                    info,
                );
                let idle = (queried != 0).then(|| (*info).idle as u64);
                (connection.xlib.XFree)(info.cast());
                idle
            }
        })
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod wayland {
    use std::{
        sync::{
            Arc,
            Mutex,
            OnceLock,
        },
        time::{
            Duration,
            Instant,
        },
    };

    use wayland_client::{
        Connection,
        Dispatch,
        QueueHandle,
        protocol::{
            wl_registry,
            wl_seat,
        },
    };
    use wayland_protocols::ext::idle_notify::v1::client::{
        ext_idle_notification_v1,
        ext_idle_notifier_v1,
    };

    const RECENT_INPUT_MS: u32 = 1500;

    type SharedIdleSince = Arc<Mutex<Option<Instant>>>;

    static WATCH: OnceLock<Option<SharedIdleSince>> = OnceLock::new();

    pub fn idle_ms() -> Option<u64> {
        let idle_since = WATCH
            .get_or_init(start)
            .as_ref()?
            .lock()
            .ok()?
            .as_ref()
            .copied()?;
        Some(idle_since.elapsed().as_millis() as u64)
    }

    fn start() -> Option<SharedIdleSince> {
        let conn = Connection::connect_to_env().ok()?;
        let (globals, mut queue) =
            wayland_client::globals::registry_queue_init::<State>(&conn)
                .ok()?;
        let handle = queue.handle();
        let seat: wl_seat::WlSeat = globals.bind(&handle, 1..=2, ()).ok()?;
        #[allow(clippy::unwrap_used)]
        let notifier: ext_idle_notifier_v1::ExtIdleNotifierV1 = globals
            .bind(&handle, 1..=2, ())
            // guhnome trolled
            .unwrap();
        let idle_since = Arc::new(Mutex::new(None));
        let mut dispatch = State {
            idle_since: idle_since.clone(),
        };
        notifier.get_input_idle_notification(
            RECENT_INPUT_MS,
            &seat,
            &handle,
            (),
        );
        queue.roundtrip(&mut dispatch).ok()?;
        std::thread::Builder::new()
            .name("requiem-idle-watch".into())
            .spawn(move || {
                let _keep = (seat, notifier);
                while queue
                    .blocking_dispatch(&mut dispatch)
                    .is_ok()
                {}
            })
            .ok()?;
        Some(idle_since)
    }

    struct State {
        idle_since: SharedIdleSince,
    }

    impl
        Dispatch<
            wl_registry::WlRegistry,
            wayland_client::globals::GlobalListContents,
        > for State
    {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &wayland_client::globals::GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_seat::WlSeat, ()> for State {
        fn event(
            _: &mut Self,
            _: &wl_seat::WlSeat,
            _: wl_seat::Event,
            (): &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<ext_idle_notifier_v1::ExtIdleNotifierV1, ()> for State {
        fn event(
            _: &mut Self,
            _: &ext_idle_notifier_v1::ExtIdleNotifierV1,
            _: ext_idle_notifier_v1::Event,
            (): &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<ext_idle_notification_v1::ExtIdleNotificationV1, ()> for State {
        fn event(
            state: &mut Self,
            _: &ext_idle_notification_v1::ExtIdleNotificationV1,
            event: ext_idle_notification_v1::Event,
            (): &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            let idle_since = match event {
                ext_idle_notification_v1::Event::Idled => Some(
                    Instant::now()
                        - Duration::from_millis(RECENT_INPUT_MS.into()),
                ),
                ext_idle_notification_v1::Event::Resumed => None,
                _ => return,
            };
            if let Ok(mut current) = state.idle_since.lock() {
                *current = idle_since;
            }
        }
    }
}
