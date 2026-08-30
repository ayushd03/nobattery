//! IOKit power-source notifications on the main CFRunLoop.

use std::ffi::c_void;

use core_foundation::array::CFArrayRef;
use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionaryRef;
use core_foundation::number::CFNumber;
use core_foundation::runloop::{kCFRunLoopDefaultMode, CFRunLoop, CFRunLoopSource};
use core_foundation::string::{CFString, CFStringRef};
use core_foundation_sys::array::{CFArrayGetCount, CFArrayGetValueAtIndex};
use core_foundation_sys::dictionary::CFDictionaryGetValue;
use core_foundation_sys::number::CFNumberRef;

use super::{BatterySnapshot, SnapshotFn, Subscription};

type IOPowerSourceCallback = extern "C" fn(*mut c_void);

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
    fn IOPSCopyPowerSourcesList(blob: CFTypeRef) -> CFArrayRef;
    fn IOPSGetPowerSourceDescription(blob: CFTypeRef, ps: CFTypeRef) -> CFDictionaryRef;
    fn IOPSGetProvidingPowerSourceType(blob: CFTypeRef) -> CFStringRef;
    fn IOPSNotificationCreateRunLoopSource(
        callback: IOPowerSourceCallback,
        context: *mut c_void,
    ) -> core_foundation::runloop::CFRunLoopSourceRef;
}

struct MacosWatch {
    source: CFRunLoopSource,
    context: *mut CallbackCtx,
}

/// The watch is moved onto the winit thread and stays alive for process lifetime.
/// The raw context pointer is only dereferenced from the IOKit run-loop callback
/// on the main thread, which is the same thread that creates and drops the watch.
unsafe impl Send for MacosWatch {}

impl Drop for MacosWatch {
    fn drop(&mut self) {
        unsafe {
            CFRunLoop::get_main().remove_source(&self.source, kCFRunLoopDefaultMode);
        }
        if !self.context.is_null() {
            unsafe {
                drop(Box::from_raw(self.context));
            }
            self.context = std::ptr::null_mut();
        }
    }
}

struct CallbackCtx {
    on_change: SnapshotFn,
}

pub fn subscribe(on_change: SnapshotFn) -> Result<Subscription, String> {
    if let Some(snap) = read_snapshot() {
        on_change(snap);
    }

    let ctx = Box::new(CallbackCtx {
        on_change: on_change.clone(),
    });
    let ctx_ptr = Box::into_raw(ctx);

    let source_ref =
        unsafe { IOPSNotificationCreateRunLoopSource(power_callback, ctx_ptr as *mut c_void) };
    if source_ref.is_null() {
        unsafe {
            drop(Box::from_raw(ctx_ptr));
        }
        return Err("IOPSNotificationCreateRunLoopSource returned null".into());
    }

    let source = unsafe { CFRunLoopSource::wrap_under_create_rule(source_ref) };
    unsafe {
        CFRunLoop::get_main().add_source(&source, kCFRunLoopDefaultMode);
    }

    Ok(Subscription::keep(MacosWatch {
        source,
        context: ctx_ptr,
    }))
}

extern "C" fn power_callback(context: *mut c_void) {
    if context.is_null() {
        return;
    }
    let ctx = unsafe { &*(context as *const CallbackCtx) };
    if let Some(snap) = read_snapshot() {
        (ctx.on_change)(snap);
    }
}

pub fn read_snapshot() -> Option<BatterySnapshot> {
    unsafe { read_snapshot_iokit() }
}

unsafe fn read_snapshot_iokit() -> Option<BatterySnapshot> {
    let info = IOPSCopyPowerSourcesInfo();
    if info.is_null() {
        return None;
    }
    let list = IOPSCopyPowerSourcesList(info);
    if list.is_null() {
        CFRelease(info);
        return None;
    }

    let providing = IOPSGetProvidingPowerSourceType(info);
    let on_battery = if providing.is_null() {
        true
    } else {
        let name = CFString::wrap_under_create_rule(providing);
        name == "Battery Power"
    };

    let count = CFArrayGetCount(list);
    let mut present = false;
    let mut percent = 0u8;
    let mut is_charging = false;

    for i in 0..count {
        let ps = CFArrayGetValueAtIndex(list, i) as CFTypeRef;
        if ps.is_null() {
            continue;
        }
        let desc = IOPSGetPowerSourceDescription(info, ps);
        if desc.is_null() {
            continue;
        }
        let ty = dict_string(desc, "Type").unwrap_or_default();
        if ty != "InternalBattery" && ty != "UPS" {
            continue;
        }
        let is_present = dict_bool(desc, "Is Present").unwrap_or(true);
        if !is_present {
            continue;
        }
        let current = dict_i32(desc, "Current Capacity").unwrap_or(0);
        let max = dict_i32(desc, "Max Capacity").unwrap_or(0);
        let pct = if max > 0 {
            ((current.clamp(0, i32::MAX) as u64 * 100) / max as u64).min(100) as u8
        } else {
            current.clamp(0, 100) as u8
        };
        if !present {
            percent = pct;
            present = true;
        } else {
            percent = percent.min(pct);
        }
        is_charging = dict_bool(desc, "Is Charging").unwrap_or(false);
    }

    CFRelease(list as CFTypeRef);
    CFRelease(info);

    Some(BatterySnapshot {
        percent,
        on_battery,
        is_charging,
        present,
    })
}

unsafe fn dict_i32(dict: CFDictionaryRef, key: &str) -> Option<i32> {
    let cfkey = CFString::new(key);
    let val = CFDictionaryGetValue(dict, cfkey.as_concrete_TypeRef() as *const c_void);
    if val.is_null() {
        return None;
    }
    let num = CFNumber::wrap_under_get_rule(val as CFNumberRef);
    num.to_i32()
}

unsafe fn dict_bool(dict: CFDictionaryRef, key: &str) -> Option<bool> {
    let cfkey = CFString::new(key);
    let val = CFDictionaryGetValue(dict, cfkey.as_concrete_TypeRef() as *const c_void);
    if val.is_null() {
        return None;
    }
    let b = CFBoolean::wrap_under_get_rule(val as *const _);
    Some(b.into())
}

unsafe fn dict_string(dict: CFDictionaryRef, key: &str) -> Option<String> {
    let cfkey = CFString::new(key);
    let val = CFDictionaryGetValue(dict, cfkey.as_concrete_TypeRef() as *const c_void);
    if val.is_null() {
        return None;
    }
    let s = CFString::wrap_under_get_rule(val as CFStringRef);
    Some(s.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_power_snapshot() {
        let snap = super::read_snapshot().expect("IOKit snapshot");
        if snap.present {
            assert!(snap.percent <= 100);
        }
    }
}
