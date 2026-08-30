use tray_icon::Icon;

pub const SIZE: u32 = 32;
const INNER_MAX_W: u32 = 16;

pub fn tray_icon() -> Icon {
    from_fill(10)
}

pub fn for_level(percent: u8, present: bool, paused: bool) -> Icon {
    let fill = if !present || paused {
        0
    } else {
        fill_width(percent)
    };
    from_fill(fill)
}

fn from_fill(fill_w: u32) -> Icon {
    Icon::from_rgba(rgba(fill_w), SIZE, SIZE).expect("tray icon")
}

fn fill_width(percent: u8) -> u32 {
    if percent == 0 {
        return 0;
    }
    ((u32::from(percent) * INNER_MAX_W) / 100).clamp(1, INNER_MAX_W)
}

fn rgba(fill_w: u32) -> Vec<u8> {
    let mut px = vec![0u8; (SIZE * SIZE * 4) as usize];
    // Battery body.
    fill_rect(&mut px, 4, 10, 22, 12, 255);
    fill_rect(&mut px, 6, 12, 18, 8, 0);
    fill_rect(&mut px, 26, 13, 3, 6, 255);
    if fill_w > 0 {
        fill_rect(&mut px, 7, 13, fill_w, 6, 220);
    }
    px
}

fn fill_rect(buf: &mut [u8], x: u32, y: u32, w: u32, h: u32, a: u8) {
    for row in y..y.saturating_add(h).min(SIZE) {
        for col in x..x.saturating_add(w).min(SIZE) {
            let i = ((row * SIZE + col) * 4) as usize;
            buf[i] = 0;
            buf[i + 1] = 0;
            buf[i + 2] = 0;
            buf[i + 3] = a;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_width_scales_with_percent() {
        assert_eq!(fill_width(0), 0);
        assert_eq!(fill_width(50), 8);
        assert_eq!(fill_width(100), 16);
    }
}
