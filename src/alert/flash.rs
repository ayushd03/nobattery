use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::Arc;

use softbuffer::{Context, Surface};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;
use winit::window::{Window, WindowAttributes, WindowId, WindowLevel};

/// Soft grey fill. Window-level opacity makes this a translucent veil.
const FILL: u32 = 0x00C4C4C4;
const WINDOW_ALPHA: f64 = 0.42;

struct Overlay {
    surface: Surface<Arc<Window>, Arc<Window>>,
    _context: Context<Arc<Window>>,
    window: Arc<Window>,
}

pub struct Overlays {
    windows: HashMap<WindowId, Overlay>,
}

impl Overlays {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
        }
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.windows.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.windows.len()
    }

    pub fn create(&mut self, event_loop: &ActiveEventLoop) {
        self.destroy();
        let mut monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        if monitors.is_empty() {
            if let Some(primary) = event_loop.primary_monitor() {
                monitors.push(primary);
            }
        }
        if monitors.is_empty() {
            if let Some(overlay) = create_overlay(
                event_loop,
                PhysicalPosition::new(0, 0),
                PhysicalSize::new(800, 600),
            ) {
                self.windows.insert(overlay.window.id(), overlay);
            }
            return;
        }
        for monitor in monitors {
            if let Some(overlay) = create_overlay(event_loop, monitor.position(), monitor.size()) {
                self.windows.insert(overlay.window.id(), overlay);
            }
        }
    }

    pub fn destroy(&mut self) {
        self.windows.clear();
    }

    pub fn set_visible(&self, visible: bool) {
        for overlay in self.windows.values() {
            overlay.window.set_visible(visible);
            if visible {
                overlay.window.request_redraw();
            }
        }
    }

    pub fn paint(&mut self, id: WindowId) {
        if let Some(overlay) = self.windows.get_mut(&id) {
            paint_fill(&overlay.window, &mut overlay.surface);
        }
    }
}

fn create_overlay(
    event_loop: &ActiveEventLoop,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> Option<Overlay> {
    let mut attrs = WindowAttributes::default()
        .with_title("NoBattery")
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_window_level(WindowLevel::AlwaysOnTop)
        .with_inner_size(size)
        .with_position(position)
        .with_visible(true)
        .with_active(false);

    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::WindowAttributesExtMacOS;
        attrs = attrs.with_has_shadow(false).with_accepts_first_mouse(true);
    }
    #[cfg(target_os = "windows")]
    {
        use winit::platform::windows::WindowAttributesExtWindows;
        attrs = attrs.with_skip_taskbar(true);
    }

    let window = Arc::new(event_loop.create_window(attrs).ok()?);
    apply_translucency(&window);
    let context = Context::new(Arc::clone(&window)).ok()?;
    let mut surface = Surface::new(&context, Arc::clone(&window)).ok()?;
    paint_fill(&window, &mut surface);
    window.request_redraw();
    Some(Overlay {
        surface,
        _context: context,
        window,
    })
}

fn paint_fill(window: &Window, surface: &mut Surface<Arc<Window>, Arc<Window>>) {
    let size = window.inner_size();
    let width = NonZeroU32::new(size.width.max(1)).unwrap();
    let height = NonZeroU32::new(size.height.max(1)).unwrap();
    if surface.resize(width, height).is_err() {
        return;
    }
    let Ok(mut buf) = surface.buffer_mut() else {
        return;
    };
    for pixel in buf.iter_mut() {
        *pixel = FILL;
    }
    let _ = buf.present();
}

fn apply_translucency(window: &Window) {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return;
        };
        let ns_view = appkit.ns_view.as_ptr() as *const AnyObject;
        unsafe {
            let ns_view = &*ns_view;
            let ns_window: *const AnyObject = objc2::msg_send![ns_view, window];
            if ns_window.is_null() {
                return;
            }
            let ns_window = &*ns_window;
            let _: () = objc2::msg_send![ns_window, setOpaque: false];
            let _: () = objc2::msg_send![ns_window, setAlphaValue: WINDOW_ALPHA];
        }
    }

    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::Foundation::{COLORREF, HWND};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetLayeredWindowAttributes, SetWindowLongW, GWL_EXSTYLE, LWA_ALPHA,
            WS_EX_LAYERED,
        };

        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return;
        };
        let hwnd = HWND(win.hwnd.get() as *mut std::ffi::c_void);
        let alpha = (WINDOW_ALPHA * 255.0).round().clamp(1.0, 255.0) as u8;
        unsafe {
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
            SetWindowLongW(hwnd, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as i32);
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
        }
    }

    let _ = window;
}
