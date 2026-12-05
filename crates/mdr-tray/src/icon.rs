use eframe::egui::IconData;
use ksni::Icon;
use std::io::Cursor;

const EMBEDDED_APP_ICON_PNG: &[u8] = include_bytes!("../../../packaging/open-mdr-tray-64.png");

/// Decodes the embedded 64x64 RGBA application icon for the eframe window.
pub fn load_window_icon() -> Option<IconData> {
    let decoder = png::Decoder::new(Cursor::new(EMBEDDED_APP_ICON_PNG));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Some(IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// Renders a crisp 32x32 ARGB32 headphone + battery indicator icon for StatusNotifierItem.
pub fn render_tray_icon(connected: bool, battery_pct: Option<u8>, charging: bool) -> Icon {
    const SIZE: i32 = 32;
    let mut argb = vec![0u8; (SIZE * SIZE * 4) as usize];

    let fg_rgb = if !connected {
        [148u8, 163, 184] // muted slate when disconnected
    } else if charging {
        [56u8, 189, 248] // sky cyan when charging
    } else {
        [241u8, 245, 249] // crisp ice white when connected
    };

    let blend_pixel = |buf: &mut [u8], x: i32, y: i32, rgb: [u8; 3], alpha: f32| {
        if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&y) || alpha <= 0.0 {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        let idx = ((y * SIZE + x) * 4) as usize;
        if a > buf[idx] {
            buf[idx] = a;
            buf[idx + 1] = rgb[0];
            buf[idx + 2] = rgb[1];
            buf[idx + 3] = rgb[2];
        }
    };

    // Anti-aliased headband arc centered at (15.5, 13.5).
    for y in 2..17 {
        for x in 2..30 {
            let dx = (x as f32) - 15.5;
            let dy = (y as f32) - 13.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring_dist = (dist - 10.3).abs();
            if ring_dist < 1.8 && y <= 15 {
                let cov = (1.8 - ring_dist).clamp(0.0, 1.0) * if connected { 1.0 } else { 0.85 };
                blend_pixel(&mut argb, x, y, fg_rgb, cov);
            }
        }
    }

    // Left and right earcups with rounded corners.
    for y in 13..22 {
        for x in 4..9 {
            let corner = (x == 4 || x == 8) && (y == 13 || y == 21);
            blend_pixel(&mut argb, x, y, fg_rgb, if corner { 0.45 } else { 1.0 });
        }
        for x in 23..28 {
            let corner = (x == 23 || x == 27) && (y == 13 || y == 21);
            blend_pixel(&mut argb, x, y, fg_rgb, if corner { 0.45 } else { 1.0 });
        }
    }

    // Subtle accent inner cushion line when connected.
    if connected {
        let accent = [56u8, 189, 248];
        for y in 15..20 {
            blend_pixel(&mut argb, 9, y, accent, 0.9);
            blend_pixel(&mut argb, 22, y, accent, 0.9);
        }

        // Bottom battery bar pill (x: 5..27, y: 25..30)
        let pct = battery_pct.unwrap_or(0).min(100);
        let fill_rgb = if charging {
            [56u8, 189, 248]
        } else if pct <= 20 {
            [248u8, 113, 113]
        } else if pct <= 40 {
            [251u8, 191, 36]
        } else {
            [52u8, 211, 153]
        };

        for y in 25..30 {
            for x in 5..27 {
                let border = x == 5 || x == 26 || y == 25 || y == 29;
                if border {
                    blend_pixel(&mut argb, x, y, [30, 41, 59], 0.92);
                } else {
                    blend_pixel(&mut argb, x, y, [15, 23, 42], 0.85);
                }
            }
        }

        let fill_w = ((pct as f32 / 100.0) * 20.0).round() as i32;
        for y in 26..29 {
            for x in 6..(6 + fill_w).min(26) {
                blend_pixel(&mut argb, x, y, fill_rgb, 1.0);
            }
        }
    }

    Icon {
        width: SIZE,
        height: SIZE,
        data: argb,
    }
}
