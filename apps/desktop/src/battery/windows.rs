//! Dedicated message-only window thread for WM_POWERBROADCAST.

use std::cell::RefCell;
use std::sync::OnceLock;

use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    GetSystemPowerStatus, RegisterPowerSettingNotification, DEVICE_NOTIFY_WINDOW_HANDLE,
    SYSTEM_POWER_STATUS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, PostQuitMessage,
    RegisterClassW, TranslateMessage, CS_HREDRAW, CS_VREDRAW, HWND_MESSAGE, MSG, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_DESTROY, WM_POWERBROADCAST, WNDCLASSW,
};

use super::{BatterySnapshot, SnapshotFn, Subscription};

const PBT_APMPOWERSTATUSCHANGE: usize = 0xA;
const PBT_POWERSETTINGCHANGE: usize = 0x8013;

thread_local! {
    static SINK: RefCell<Option<SnapshotFn>> = const { RefCell::new(None) };
}

static CLASS_REGISTERED: OnceLock<BOOL> = OnceLock::new();

pub fn subscribe(on_change: SnapshotFn) -> Result<Subscription, String> {
    if let Some(snap) = read_snapshot() {
        on_change(snap);
    }

    let sink = on_change.clone();
    let handle = std::thread::Builder::new()
        .name("nobattery-power".into())
        .spawn(move || {
            if let Err(err) = message_loop(sink) {
                eprintln!("nobattery: windows power thread exited: {err}");
            }
        })
        .map_err(|err| err.to_string())?;

    Ok(Subscription::keep(handle))
}

pub fn read_snapshot() -> Option<BatterySnapshot> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;

    // 128 = no system battery, 255 = unknown percent.
    if status.BatteryFlag == 128 || status.BatteryLifePercent == 255 {
        return Some(BatterySnapshot {
            percent: 0,
            on_battery: false,
            is_charging: false,
            present: false,
        });
    }

    Some(BatterySnapshot {
        percent: status.BatteryLifePercent.min(100),
        on_battery: status.ACLineStatus == 0,
        is_charging: (status.BatteryFlag & 8) != 0 || status.ACLineStatus == 1,
        present: true,
    })
}

fn message_loop(on_change: SnapshotFn) -> Result<(), String> {
    SINK.with(|slot| {
        *slot.borrow_mut() = Some(on_change);
    });

    unsafe {
        let instance = GetModuleHandleW(None).map_err(|err| err.to_string())?;
        CLASS_REGISTERED.get_or_init(|| {
            let class = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wndproc),
                hInstance: instance.into(),
                lpszClassName: w!("NoBatteryPowerWnd"),
                ..Default::default()
            };
            RegisterClassW(&class)
        });

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("NoBatteryPowerWnd"),
            w!("NoBattery"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(instance.into()),
            None,
        )
        .map_err(|err| err.to_string())?;

        let _notify = RegisterPowerSettingNotification(
            hwnd,
            &windows::Win32::System::Power::GUID_BATTERY_PERCENTAGE_REMAINING,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
        .map_err(|err| err.to_string())?;

        let _ac = RegisterPowerSettingNotification(
            hwnd,
            &windows::Win32::System::Power::GUID_ACDC_POWER_SOURCE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_POWERBROADCAST => {
            let kind = wparam.0;
            if kind == PBT_APMPOWERSTATUSCHANGE || kind == PBT_POWERSETTINGCHANGE {
                if let Some(snap) = read_snapshot() {
                    SINK.with(|slot| {
                        if let Some(cb) = slot.borrow().as_ref() {
                            cb(snap);
                        }
                    });
                }
            }
            LRESULT(1)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
