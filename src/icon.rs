use tray_icon::Icon;

pub const SIZE: u32 = 32;

pub fn tray_icon() -> Icon {
    Icon::from_rgba(rgba(), SIZE, SIZE).expect("tray icon")
}

fn rgba() -> Vec<u8> {
    let mut px = vec![0u8; (SIZE * SIZE * 4) as usize];
    // Battery body.
    fill_rect(&mut px, 4, 10, 22, 12, 255);
    fill_rect(&mut px, 6, 12, 18, 8, 0);
    fill_rect(&mut px, 26, 13, 3, 6, 255);
    fill_rect(&mut px, 7, 13, 10, 6, 220);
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
