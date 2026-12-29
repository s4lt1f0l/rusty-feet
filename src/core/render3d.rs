use mod_api::{DrawError, WorldBeam, WorldDepth, WorldDrawContext, WorldLine, WorldQuad, WorldText};
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[allow(dead_code)]
impl Aabb {
    pub const fn new(min: [f64; 3], max: [f64; 3]) -> Self {
        Self { min, max }
    }

    pub fn from_block(pos: [i32; 3]) -> Self {
        let min = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
        Self {
            min,
            max: [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0],
        }
    }

    pub fn inflate(self, delta: f64) -> Self {
        Self {
            min: [
                self.min[0] - delta,
                self.min[1] - delta,
                self.min[2] - delta,
            ],
            max: [
                self.max[0] + delta,
                self.max[1] + delta,
                self.max[2] + delta,
            ],
        }
    }

    pub fn center(self) -> [f64; 3] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
            (self.min[2] + self.max[2]) * 0.5,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BoxStyle {
    Filled,
    Outline,
    FilledOutline,
}

pub fn multiply_alpha(argb: u32, factor: f32) -> u32 {
    let a = ((argb >> 24) & 0xFF) as f32;
    let clamped = (a * factor).round().clamp(0.0, 255.0) as u32;
    (argb & 0x00FF_FFFF) | (clamped << 24)
}

pub fn box_outline_segments(aabb: Aabb) -> [([f64; 3], [f64; 3]); 12] {
    let [x0, y0, z0] = aabb.min;
    let [x1, y1, z1] = aabb.max;
    let c = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    [
        (c[0], c[1]),
        (c[1], c[5]),
        (c[5], c[4]),
        (c[4], c[0]),
        (c[3], c[2]),
        (c[2], c[6]),
        (c[6], c[7]),
        (c[7], c[3]),
        (c[0], c[3]),
        (c[1], c[2]),
        (c[5], c[6]),
        (c[4], c[7]),
    ]
}

pub fn box_face_quads(aabb: Aabb) -> [[[f64; 3]; 4]; 6] {
    let [x0, y0, z0] = aabb.min;
    let [x1, y1, z1] = aabb.max;
    [
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        [[x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [x0, y0, z1]],
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
    ]
}

pub fn cylinder_segments(
    center: [f64; 3],
    radius: f64,
    height: f64,
    segments: usize,
) -> Vec<([f64; 3], [f64; 3])> {
    if !radius.is_finite() || radius <= 0.0 || !height.is_finite() {
        return Vec::new();
    }
    let segs = segments.clamp(3, 128);
    let step = TAU / segs as f64;
    let mut out = Vec::with_capacity(segs * 3);
    for i in 0..segs {
        let a1 = i as f64 * step;
        let a2 = (i + 1) as f64 * step;
        let p1_bot = [
            center[0] + radius * a1.cos(),
            center[1],
            center[2] + radius * a1.sin(),
        ];
        let p2_bot = [
            center[0] + radius * a2.cos(),
            center[1],
            center[2] + radius * a2.sin(),
        ];
        let p1_top = [p1_bot[0], center[1] + height, p1_bot[2]];
        let p2_top = [p2_bot[0], center[1] + height, p2_bot[2]];
        out.push((p1_top, p2_top));
        out.push((p1_bot, p2_bot));
        out.push((p1_bot, p1_top));
    }
    out
}

#[allow(dead_code)]
pub fn draw_line_strip(
    draw: &mut dyn WorldDrawContext,
    points: &[[f64; 3]],
    color: u32,
    width: f32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    if points.len() < 2 {
        return Ok(());
    }
    let lines: Vec<WorldLine> = points
        .windows(2)
        .map(|w| WorldLine::new(w[0], w[1], color, width, depth))
        .collect();
    draw.lines(&lines)
}

#[allow(dead_code)]
pub fn draw_wireframe_box(
    draw: &mut dyn WorldDrawContext,
    aabb: Aabb,
    color: u32,
    width: f32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    let segs = box_outline_segments(aabb);
    let lines: Vec<WorldLine> = segs
        .iter()
        .map(|&(from, to)| WorldLine::new(from, to, color, width, depth))
        .collect();
    draw.lines(&lines)
}

#[allow(dead_code)]
pub fn draw_filled_box(
    draw: &mut dyn WorldDrawContext,
    aabb: Aabb,
    color: u32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    let faces = box_face_quads(aabb);
    let quads: Vec<WorldQuad> = faces
        .iter()
        .map(|&corners| WorldQuad::new(corners, color, depth))
        .collect();
    draw.quads(&quads)
}

#[allow(dead_code)]
pub fn draw_styled_box(
    draw: &mut dyn WorldDrawContext,
    aabb: Aabb,
    color: u32,
    style: BoxStyle,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    match style {
        BoxStyle::Filled => draw_filled_box(draw, aabb, color, depth),
        BoxStyle::Outline => draw_wireframe_box(draw, aabb, color, 2.5, depth),
        BoxStyle::FilledOutline => {
            draw_filled_box(draw, aabb.inflate(0.0005), multiply_alpha(color, 0.5), depth)?;
            draw_wireframe_box(draw, aabb, color, 2.5, depth)
        }
    }
}

#[allow(dead_code)]
pub fn draw_beacon_beam(
    draw: &mut dyn WorldDrawContext,
    block_pos: [i32; 3],
    height: u32,
    color: u32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    let base = [
        f64::from(block_pos[0]) + 0.5,
        f64::from(block_pos[1]),
        f64::from(block_pos[2]) + 0.5,
    ];
    draw_beacon_beam_at(draw, base, height, color, depth)
}

pub fn draw_beacon_beam_at(
    draw: &mut dyn WorldDrawContext,
    base: [f64; 3],
    height: u32,
    color: u32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    draw.beam(&WorldBeam::new(base, height, color, depth))
}

#[allow(dead_code)]
pub fn draw_world_text(
    draw: &mut dyn WorldDrawContext,
    at: [f64; 3],
    text: impl Into<String>,
    color: u32,
    scale: f32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    draw.text(&WorldText::new(at, text, color, depth).scale(scale))
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub struct CylinderSpec {
    pub center: [f64; 3],
    pub radius: f64,
    pub height: f64,
    pub segments: usize,
}

pub fn ring_segments(
    center: [f64; 3],
    radius: f64,
    segments: usize,
) -> Vec<([f64; 3], [f64; 3])> {
    if !radius.is_finite() || radius <= 0.0 {
        return Vec::new();
    }
    let segs = segments.clamp(3, 128);
    let step = TAU / segs as f64;
    let mut out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a1 = i as f64 * step;
        let a2 = (i + 1) as f64 * step;
        out.push((
            [
                center[0] + radius * a1.cos(),
                center[1],
                center[2] + radius * a1.sin(),
            ],
            [
                center[0] + radius * a2.cos(),
                center[1],
                center[2] + radius * a2.sin(),
            ],
        ));
    }
    out
}

#[allow(dead_code)]
pub fn draw_ring(
    draw: &mut dyn WorldDrawContext,
    center: [f64; 3],
    radius: f64,
    segments: usize,
    color: u32,
    width: f32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    let segs = ring_segments(center, radius, segments);
    if segs.is_empty() {
        return Ok(());
    }
    let lines: Vec<WorldLine> = segs
        .into_iter()
        .map(|(from, to)| WorldLine::new(from, to, color, width, depth))
        .collect();
    draw.lines(&lines)
}

#[allow(dead_code)]
pub fn draw_cylinder(
    draw: &mut dyn WorldDrawContext,
    spec: CylinderSpec,
    color: u32,
    width: f32,
    depth: WorldDepth,
) -> Result<(), DrawError> {
    let segs = cylinder_segments(spec.center, spec.radius, spec.height, spec.segments);
    if segs.is_empty() {
        return Ok(());
    }
    let lines: Vec<WorldLine> = segs
        .into_iter()
        .map(|(from, to)| WorldLine::new(from, to, color, width, depth))
        .collect();
    draw.lines(&lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aabb_and_box_geometry_builders() {
        let b = Aabb::from_block([1, 2, 3]);
        assert_eq!(b.center(), [1.5, 2.5, 3.5]);
        let inflated = b.inflate(0.5);
        assert_eq!(inflated.min, [0.5, 1.5, 2.5]);
        assert_eq!(inflated.max, [2.5, 3.5, 4.5]);
        assert_eq!(box_outline_segments(b).len(), 12);
        assert_eq!(box_face_quads(b).len(), 6);
    }

    #[test]
    fn cylinder_segments_and_alpha_helper() {
        assert_eq!(cylinder_segments([0.0, 0.0, 0.0], 2.0, 1.0, 8).len(), 24);
        assert_eq!(cylinder_segments([0.0, 0.0, 0.0], 2.0, 1.0, 1).len(), 9);
        assert!(cylinder_segments([0.0, 0.0, 0.0], 0.0, 1.0, 8).is_empty());
        assert!(cylinder_segments([0.0, 0.0, 0.0], f64::NAN, 1.0, 8).is_empty());
        assert_eq!(multiply_alpha(0xFF11_2233, 0.5), 0x8011_2233);
        assert_eq!(ring_segments([0.0, 1.0, 0.0], 12.0, 48).len(), 48);
        assert_eq!(ring_segments([0.0, 1.0, 0.0], 12.0, 1).len(), 3);
        assert!(ring_segments([0.0, 1.0, 0.0], 0.0, 16).is_empty());
        assert!(ring_segments([0.0, 1.0, 0.0], f64::NAN, 16).is_empty());
    }
}
