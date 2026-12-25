/// Generates a clean 32x32 RGBA rounded-square dark icon with a crisp white checkmark.
pub fn generate_rgba_icon() -> (Vec<u8>, u32, u32) {
    let size: u32 = 32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let radius = 7.0_f32;
    let half = size as f32 / 2.0;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            // Signed distance to rounded square [1..31]
            let dx = (fx - half).abs() - (half - 1.0 - radius);
            let dy = (fy - half).abs() - (half - 1.0 - radius);
            let dist = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius;

            let idx = ((y * size + x) * 4) as usize;
            if dist <= 0.5 {
                let alpha = ((0.5 - dist).clamp(0.0, 1.0) * 255.0) as u8;
                // Checkmark segments: (8.5, 16.5) -> (13.8, 21.8) -> (23.5, 11.2)
                let d1 = dist_to_segment(fx, fy, 8.5, 16.5, 13.8, 21.8);
                let d2 = dist_to_segment(fx, fy, 13.8, 21.8, 23.5, 11.2);
                let check_d = d1.min(d2);

                if check_d < 2.2 {
                    let t = ((2.2 - check_d) / 1.0).clamp(0.0, 1.0);
                    let fg = (24.0 + (250.0 - 24.0) * t) as u8;
                    rgba[idx] = fg;
                    rgba[idx + 1] = fg;
                    rgba[idx + 2] = fg;
                    rgba[idx + 3] = alpha;
                } else {
                    // Clean near-black surface (#141418)
                    rgba[idx] = 20;
                    rgba[idx + 1] = 20;
                    rgba[idx + 2] = 24;
                    rgba[idx + 3] = alpha;
                }
            }
        }
    }

    (rgba, size, size)
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let apx = px - ax;
    let apy = py - ay;
    let len_sq = abx * abx + aby * aby;
    let t = if len_sq > 0.0 {
        ((apx * abx + apy * aby) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    (px - cx).hypot(py - cy)
}
