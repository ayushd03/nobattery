//! Synthesized alarm tones as 16-bit mono WAV (loop-friendly).

use std::f32::consts::PI;

const SR: u32 = 22_050;
const AMP: f32 = 0.88;

#[derive(Clone, Copy)]
pub enum AlarmKind {
    Siren,
    TwoTone,
    Klaxon,
    Whoop,
    Pulse,
    Horn,
    Beacon,
    Sweep,
}

impl AlarmKind {
    pub fn from_id(id: &str) -> Self {
        match id {
            "two-tone" => Self::TwoTone,
            "klaxon" => Self::Klaxon,
            "whoop" => Self::Whoop,
            "pulse" => Self::Pulse,
            "horn" => Self::Horn,
            "beacon" => Self::Beacon,
            "sweep" => Self::Sweep,
            _ => Self::Siren,
        }
    }
}

pub fn wav_for(id: &str) -> Vec<u8> {
    encode_wav(&render(AlarmKind::from_id(id)))
}

fn render(kind: AlarmKind) -> Vec<i16> {
    let mut samples = match kind {
        AlarmKind::Siren => siren(),
        AlarmKind::TwoTone => two_tone(),
        AlarmKind::Klaxon => klaxon(),
        AlarmKind::Whoop => whoop(),
        AlarmKind::Pulse => pulse(),
        AlarmKind::Horn => horn(),
        AlarmKind::Beacon => beacon(),
        AlarmKind::Sweep => sweep(),
    };
    fade_edges(&mut samples, (SR / 200) as usize);
    samples
}

fn siren() -> Vec<i16> {
    let secs = 1.4;
    let n = (SR as f32 * secs) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let freq = 720.0 + 480.0 * (2.0 * PI * t / secs).sin();
            sample_sine(t, freq)
        })
        .map(to_i16)
        .collect()
}

fn two_tone() -> Vec<i16> {
    let n = (SR as f32 * 1.6) as usize;
    let seg = (SR as f32 * 0.4) as usize;
    (0..n)
        .map(|i| {
            let local = i % (seg * 2);
            let freq = if local < seg { 960.0 } else { 760.0 };
            let t = (local % seg) as f32 / SR as f32;
            sample_sine(t, freq)
        })
        .map(to_i16)
        .collect()
}

fn klaxon() -> Vec<i16> {
    let n = (SR as f32 * 1.5) as usize;
    let on = (SR as f32 * 0.18) as usize;
    let cycle = (SR as f32 * 0.28) as usize;
    (0..n)
        .map(|i| {
            let local = i % cycle;
            if local < on {
                sample_square(local as f32 / SR as f32, 390.0) * 0.75
            } else {
                0.0
            }
        })
        .map(to_i16)
        .collect()
}

fn whoop() -> Vec<i16> {
    let n = (SR as f32 * 1.2) as usize;
    let sweep_n = (SR as f32 * 0.48) as usize;
    let gap = (SR as f32 * 0.12) as usize;
    let cycle = sweep_n + gap;
    (0..n)
        .map(|i| {
            let local = i % cycle;
            if local >= sweep_n {
                return 0.0;
            }
            let u = local as f32 / sweep_n as f32;
            let freq = 380.0 + 1400.0 * u * u;
            sample_sine(local as f32 / SR as f32, freq)
        })
        .map(to_i16)
        .collect()
}

fn pulse() -> Vec<i16> {
    let n = (SR as f32 * 1.28) as usize;
    let on = (SR as f32 * 0.09) as usize;
    let cycle = (SR as f32 * 0.16) as usize;
    (0..n)
        .map(|i| {
            let local = i % cycle;
            if local < on {
                sample_sine(local as f32 / SR as f32, 1450.0)
            } else {
                0.0
            }
        })
        .map(to_i16)
        .collect()
}

fn horn() -> Vec<i16> {
    let n = (SR as f32 * 1.25) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            (sample_sine(t, 311.0) + sample_sine(t, 392.0)) * 0.55
        })
        .map(to_i16)
        .collect()
}

fn beacon() -> Vec<i16> {
    let n = (SR as f32 * 1.5) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            beep_seg(t, 0.0, 0.12, 1080.0)
                + beep_seg(t, 0.2, 0.12, 1080.0)
                + beep_seg(t, 0.4, 0.12, 1080.0)
                + beep_seg(t, 0.7, 0.45, 1080.0)
        })
        .map(to_i16)
        .collect()
}

fn sweep() -> Vec<i16> {
    let secs = 1.0;
    let n = (SR as f32 * secs) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let freq = 500.0 + 1300.0 * (0.5 - 0.5 * (2.0 * PI * t * 2.0).cos());
            sample_sine(t, freq)
        })
        .map(to_i16)
        .collect()
}

fn beep_seg(t: f32, start: f32, dur: f32, freq: f32) -> f32 {
    if t >= start && t < start + dur {
        sample_sine(t - start, freq)
    } else {
        0.0
    }
}

fn sample_sine(t: f32, freq: f32) -> f32 {
    (2.0 * PI * freq * t).sin()
}

fn sample_square(t: f32, freq: f32) -> f32 {
    if (freq * t).fract().abs() < 0.5 {
        1.0
    } else {
        -1.0
    }
}

fn to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0 * AMP) as i16
}

fn fade_edges(samples: &mut [i16], fade: usize) {
    let fade = fade.min(samples.len() / 8);
    for i in 0..fade {
        let g = i as f32 / fade as f32;
        samples[i] = (samples[i] as f32 * g) as i16;
        let j = samples.len() - 1 - i;
        samples[j] = (samples[j] as f32 * g) as i16;
    }
}

fn encode_wav(pcm: &[i16]) -> Vec<u8> {
    let data_len = pcm.len() * 2;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36u32 + data_len as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SR.to_le_bytes());
    out.extend_from_slice(&(SR * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for s in pcm {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_has_riff_header() {
        let wav = wav_for("siren");
        assert!(wav.starts_with(b"RIFF"));
        assert!(wav.len() > 1000);
        let two = wav_for("two-tone");
        assert_ne!(wav, two);
    }
}
