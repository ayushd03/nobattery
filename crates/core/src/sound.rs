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
