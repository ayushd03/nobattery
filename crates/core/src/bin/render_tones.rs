use std::fs;
use std::path::PathBuf;

use nobattery_core::sound::SOUNDS;
use nobattery_core::tone;

fn main() {
    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/alarms");
    fs::create_dir_all(&out_dir).expect("create assets/alarms");
    for opt in SOUNDS {
        let path = out_dir.join(format!("{}.wav", opt.id));
        fs::write(&path, tone::wav_for(opt.id)).unwrap_or_else(|err| {
            panic!("write {}: {err}", path.display());
        });
        println!("wrote {}", path.display());
    }
}
