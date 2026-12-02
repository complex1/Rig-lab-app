//! Per-window tablet input. Ordinary mouse/trackpad pressure is never labeled pen pressure.
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
#[derive(Default)]
struct PressureState {
    sample: Option<(f64, Instant)>,
}
impl PressureState {
    fn observe(&mut self, pressure: f64, at: Instant) {
        if pressure.is_finite() {
            self.sample = Some((pressure.clamp(0., 1.), at));
        }
    }
    fn read(&self, at: Instant) -> Option<f64> {
        self.sample
            .filter(|(_, t)| at.saturating_duration_since(*t) <= Duration::from_millis(250))
            .map(|(v, _)| v)
    }
}
pub struct TabletInput {
    state: Arc<Mutex<PressureState>>,
    pub error: Option<String>,
    #[cfg(target_os = "macos")]
    _monitor: Option<mac::Monitor>,
}
impl TabletInput {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let state = Arc::new(Mutex::new(PressureState::default()));
        #[cfg(target_os = "macos")]
        {
            match mac::Monitor::new(cc, state.clone()) {
                Ok(m) => Self {
                    state,
                    error: None,
                    _monitor: Some(m),
                },
                Err(e) => Self {
                    state,
                    error: Some(format!("Tablet input unavailable: {e:#}")),
                    _monitor: None,
                },
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = cc;
            Self {
                state,
                error: Some("Native tablet adapter is currently macOS-only".into()),
            }
        }
    }
    pub fn sample(&self) -> Option<f64> {
        self.state.lock().ok().and_then(|s| s.read(Instant::now()))
    }
    pub fn installed(&self) -> bool {
        self.error.is_none()
    }
}
#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use anyhow::{Context, Result};
    use block2::RcBlock;
    use objc2::{MainThreadMarker, rc::Retained, runtime::AnyObject};
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventSubtype, NSEventType, NSView};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    pub(super) struct Monitor {
        token: Retained<AnyObject>,
        _main: MainThreadMarker,
    }
    impl Monitor {
        pub fn new(
            cc: &eframe::CreationContext<'_>,
            state: Arc<Mutex<PressureState>>,
        ) -> Result<Self> {
            let main = MainThreadMarker::new().context("Tablet adapter needs the main thread")?;
            let RawWindowHandle::AppKit(handle) = cc.window_handle()?.as_raw() else {
                anyhow::bail!("Expected an AppKit window");
            };
            // The CreationContext owns this live NSView; the borrow is used only to obtain its window number.
            let view = unsafe { &*handle.ns_view.as_ptr().cast::<NSView>() };
            let number = view
                .window()
                .context("Editor view has no native window")?
                .windowNumber();
            let ctx = cc.egui_ctx.clone();
            let handler = RcBlock::new(move |event: std::ptr::NonNull<NSEvent>| {
                // AppKit lends the event for the callback. Returning the same pointer preserves dispatch.
                let e = unsafe { event.as_ref() };
                if e.windowNumber() == number {
                    let kind = e.r#type();
                    let subtype = e.subtype();
                    if kind == NSEventType::LeftMouseDown
                        && subtype != NSEventSubtype::TabletPoint
                        && let Ok(mut s) = state.lock()
                    {
                        s.sample = None;
                    }
                    // pressure() is valid only for tablet-point or mouse-down/up/drag events here.
                    if (kind == NSEventType::TabletPoint || subtype == NSEventSubtype::TabletPoint)
                        && let Ok(mut s) = state.lock()
                    {
                        s.observe(e.pressure() as f64, Instant::now());
                        ctx.request_repaint();
                    }
                }
                event.as_ptr()
            });
            let mask = NSEventMask::TabletPoint
                | NSEventMask::LeftMouseDown
                | NSEventMask::LeftMouseDragged
                | NSEventMask::LeftMouseUp;
            // This app-local monitor neither consumes nor modifies events. Its token is removed in Drop.
            let token =
                unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &handler) }
                    .context("AppKit did not install the tablet monitor")?;
            Ok(Self { token, _main: main })
        }
    }
    impl Drop for Monitor {
        fn drop(&mut self) {
            // token was returned by the matching AppKit monitor factory on this main thread.
            unsafe { NSEvent::removeMonitor(&self.token) };
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_samples_expire_and_invalid_values_do_not_poison_input() {
        let t = Instant::now();
        let mut s = PressureState::default();
        assert_eq!(s.read(t), None);
        s.observe(0.3, t);
        assert_eq!(s.read(t + Duration::from_millis(20)), Some(0.3));
        assert_eq!(s.read(t + Duration::from_secs(1)), None);
        s.observe(f64::NAN, t);
        assert_eq!(s.read(t), Some(0.3));
        s.observe(2., t);
        assert_eq!(s.read(t), Some(1.));
    }
}
