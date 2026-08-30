//! Loud, looping synthesized alarms. Starts with the overlay and stops on dismiss.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use super::tone;

static LOOPING: AtomicBool = AtomicBool::new(false);
static CURRENT: Mutex<String> = Mutex::new(String::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundOption {
    pub id: &'static str,
    pub label: &'static str,
}

pub const SOUNDS: &[SoundOption] = &[
    SoundOption {
        id: "siren",
        label: "Siren",
    },
    SoundOption {
        id: "two-tone",
        label: "Two-tone",
    },
    SoundOption {
        id: "klaxon",
        label: "Klaxon",
    },
    SoundOption {
        id: "whoop",
        label: "Whoop",
    },
    SoundOption {
        id: "pulse",
        label: "Pulse",
    },
    SoundOption {
        id: "horn",
        label: "Horn",
    },
    SoundOption {
        id: "beacon",
        label: "Beacon",
    },
    SoundOption {
        id: "sweep",
        label: "Sweep",
    },
];

pub fn default_sound_id() -> &'static str {
    SOUNDS[0].id
}

pub fn resolve(name: &str) -> &'static SoundOption {
    SOUNDS
        .iter()
        .find(|opt| opt.id.eq_ignore_ascii_case(name) || opt.label.eq_ignore_ascii_case(name))
        .unwrap_or(&SOUNDS[0])
}

fn set_current(name: &str) {
    let id = resolve(name).id;
    if let Ok(mut slot) = CURRENT.lock() {
        slot.clear();
        slot.push_str(id);
    }
}

fn current_id() -> String {
    CURRENT
        .lock()
        .ok()
        .map(|slot| slot.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default_sound_id().to_string())
}

pub fn start(name: &str) {
    set_current(name);
    LOOPING.store(true, Ordering::SeqCst);
    start_loop();
}

pub fn stop() {
    LOOPING.store(false, Ordering::SeqCst);
    stop_loop();
}

pub fn pulse() {
    if !LOOPING.load(Ordering::SeqCst) {
        return;
    }
    play_once(&current_id(), false);
}

pub fn preview(name: &str) {
    set_current(name);
    play_once(name, false);
}

fn start_loop() {
    play_once(&current_id(), true);
}

fn stop_loop() {
    #[cfg(target_os = "macos")]
    macos::stop_loop();
    #[cfg(target_os = "windows")]
    windows::stop_loop();
    #[cfg(target_os = "linux")]
    linux::stop_loop();
}

fn play_once(name: &str, looping: bool) {
    let wav = tone::wav_for(resolve(name).id);
    #[cfg(target_os = "macos")]
    macos::play_wav(&wav, looping);
    #[cfg(target_os = "windows")]
    windows::play_wav(&wav, looping);
    #[cfg(target_os = "linux")]
    linux::play_wav(&wav, looping);
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;

    use objc2::rc::Retained;
    use objc2::AnyThread;
    use objc2_app_kit::NSSound;
    use objc2_foundation::NSData;

    thread_local! {
        static LOOP_SOUND: RefCell<Option<Retained<NSSound>>> = const { RefCell::new(None) };
        static ONESHOT: RefCell<Option<Retained<NSSound>>> = const { RefCell::new(None) };
    }

    pub fn play_wav(wav: &[u8], looping: bool) {
        let data = NSData::with_bytes(wav);
        let Some(sound) = NSSound::initWithData(NSSound::alloc(), &data) else {
            eprintln!("nobattery: could not decode alarm wav");
            return;
        };
        sound.setVolume(1.0);
        sound.setLoops(looping);
        let _ = sound.play();
        if looping {
            stop_loop();
            LOOP_SOUND.with(|slot| *slot.borrow_mut() = Some(sound));
        } else {
            ONESHOT.with(|slot| *slot.borrow_mut() = Some(sound));
        }
    }

    pub fn stop_loop() {
        LOOP_SOUND.with(|slot| {
            if let Some(sound) = slot.borrow_mut().take() {
                let _ = sound.stop();
            }
        });
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use std::sync::Mutex;

    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_LOOP: u32 = 0x0008;
    const SND_MEMORY: u32 = 0x0004;
    const SND_PURGE: u32 = 0x0040;

    static HELD: Mutex<Option<Vec<u8>>> = Mutex::new(None);

    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundA(psz_sound: *const u8, hmod: *mut core::ffi::c_void, fdw_sound: u32) -> i32;
    }

    pub fn play_wav(wav: &[u8], looping: bool) {
        stop_loop();
        let mut flags = SND_MEMORY | SND_ASYNC | SND_NODEFAULT;
        if looping {
            flags |= SND_LOOP;
        }
        if let Ok(mut held) = HELD.lock() {
            *held = Some(wav.to_vec());
            if let Some(buf) = held.as_ref() {
                unsafe {
                    PlaySoundA(buf.as_ptr(), core::ptr::null_mut(), flags);
                }
            }
        }
    }

    pub fn stop_loop() {
        unsafe {
            PlaySoundA(core::ptr::null(), core::ptr::null_mut(), SND_PURGE);
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::Duration;

    use super::LOOPING;

    pub fn play_wav(wav: &[u8], looping: bool) {
        let path = std::env::temp_dir().join("nobattery-alarm.wav");
        if std::fs::write(&path, wav).is_err() {
            return;
        }
        if looping {
            thread::spawn(move || {
                while LOOPING.load(std::sync::atomic::Ordering::SeqCst) {
                    let _ = Command::new("paplay")
                        .arg(&path)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                    thread::sleep(Duration::from_millis(40));
                }
            });
        } else {
            let _ = Command::new("paplay")
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    }

    pub fn stop_loop() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_alarms_and_legacy_names() {
        assert_eq!(resolve("siren").id, "siren");
        assert_eq!(resolve("Two-tone").id, "two-tone");
        assert_eq!(resolve("Sosumi").id, default_sound_id());
    }
}
