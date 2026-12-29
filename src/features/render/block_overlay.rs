pub const BLOCK_OVERLAY_STYLES: &[&str] = &["Outline", "Filled", "Filled + Outline"];
pub const BLOCK_OVERLAY_COLORS: &[&str] = &[
    "White",
    "Cyan",
    "Violet",
    "Green",
    "Gold",
    "Red",
    "Rainbow",
];

const BOX_INFLATE: f64 = 0.002;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockOverlayConfig {
    pub enabled: bool,
    pub style: usize,
    pub color: usize,
    pub line_width: f64,
    pub outline_opacity: f64,
    pub fill_opacity: f64,
}

impl Default for BlockOverlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            style: 2,
            color: 1,
            line_width: 2.5,
            outline_opacity: 0.9,
            fill_opacity: 0.25,
        }
    }
}

pub fn hsv_to_rgb(hue_deg: f64, sat: f64, val: f64) -> u32 {
    let h = hue_deg.rem_euclid(360.0);
    let c = val * sat;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = val - c;
    let (r, g, b) = match h as i32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let ri = ((r + m).clamp(0.0, 1.0) * 255.0).round() as u32;
    let gi = ((g + m).clamp(0.0, 1.0) * 255.0).round() as u32;
    let bi = ((b + m).clamp(0.0, 1.0) * 255.0).round() as u32;
    (ri << 16) | (gi << 8) | bi
}

pub fn resolve_color_rgb(choice: usize, now_ms: i64) -> u32 {
    match choice {
        0 => 0x00FF_FFFF,
        1 => 0x0022_D3EE,
        2 => 0x008B_5CF6,
        3 => 0x0010_B981,
        4 => 0x00F5_9E0B,
        5 => 0x00EF_4444,
        6 => {
            let hue = ((now_ms.rem_euclid(4000)) as f64 / 4000.0) * 360.0;
            hsv_to_rgb(hue, 0.85, 1.0)
        }
        _ => 0x0022_D3EE,
    }
}

pub fn pack_argb(rgb: u32, opacity: f64) -> u32 {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let a = (op * 255.0).round() as u32;
    (a << 24) | (rgb & 0x00FF_FFFF)
}

pub fn boxes_for_target(pos: [i32; 3], collisions: &[[f64; 6]]) -> Vec<([f64; 3], [f64; 3])> {
    let ox = f64::from(pos[0]);
    let oy = f64::from(pos[1]);
    let oz = f64::from(pos[2]);
    if collisions.is_empty() {
        return vec![(
            [ox - BOX_INFLATE, oy - BOX_INFLATE, oz - BOX_INFLATE],
            [
                ox + 1.0 + BOX_INFLATE,
                oy + 1.0 + BOX_INFLATE,
                oz + 1.0 + BOX_INFLATE,
            ],
        )];
    }
    let mut out = Vec::with_capacity(collisions.len());
    for c in collisions {
        if c.iter().all(|v| v.is_finite()) {
            out.push((
                [
                    ox + c[0] - BOX_INFLATE,
                    oy + c[1] - BOX_INFLATE,
                    oz + c[2] - BOX_INFLATE,
                ],
                [
                    ox + c[3] + BOX_INFLATE,
                    oy + c[4] + BOX_INFLATE,
                    oz + c[5] + BOX_INFLATE,
                ],
            ));
        }
    }
    if out.is_empty() {
        out.push((
            [ox - BOX_INFLATE, oy - BOX_INFLATE, oz - BOX_INFLATE],
            [
                ox + 1.0 + BOX_INFLATE,
                oy + 1.0 + BOX_INFLATE,
                oz + 1.0 + BOX_INFLATE,
            ],
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_block_local_collisions_to_world_and_inflates() {
        let pos = [10, 64, -5];
        let slab = [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];
        let boxes = boxes_for_target(pos, &slab);
        assert_eq!(boxes.len(), 1);
        let (min, max) = boxes[0];
        assert!((min[0] - (10.0 - BOX_INFLATE)).abs() < 1e-9);
        assert!((min[1] - (64.0 - BOX_INFLATE)).abs() < 1e-9);
        assert!((min[2] - (-5.0 - BOX_INFLATE)).abs() < 1e-9);
        assert!((max[0] - (11.0 + BOX_INFLATE)).abs() < 1e-9);
        assert!((max[1] - (64.5 + BOX_INFLATE)).abs() < 1e-9);
        assert!((max[2] - (-4.0 + BOX_INFLATE)).abs() < 1e-9);
    }

    #[test]
    fn empty_collision_falls_back_to_full_block() {
        let boxes = boxes_for_target([1, 2, 3], &[]);
        assert_eq!(boxes.len(), 1);
        assert!((boxes[0].0[0] - (1.0 - BOX_INFLATE)).abs() < 1e-9);
        assert!((boxes[0].1[1] - (3.0 + BOX_INFLATE)).abs() < 1e-9);
    }

    #[test]
    fn color_presets_rainbow_and_alpha_packing() {
        assert_eq!(resolve_color_rgb(0, 0), 0x00FF_FFFF);
        assert_eq!(resolve_color_rgb(1, 0), 0x0022_D3EE);
        let r0 = resolve_color_rgb(6, 0);
        let r1 = resolve_color_rgb(6, 1500);
        assert_ne!(r0, r1);
        assert_eq!(pack_argb(0x0022_D3EE, 0.5), 0x8022_D3EE);
        assert_eq!(pack_argb(0xFF22_D3EE, 2.0), 0xFF22_D3EE);
        assert_eq!(pack_argb(0x0022_D3EE, -1.0), 0x0022_D3EE);
    }
}
