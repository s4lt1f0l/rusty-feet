//! #20 Mirrorverse Parkour — depth-tested block markers & shortcuts (`ParkourCourse.kt`).

use crate::core::json::JsonValue;
use crate::core::render3d::Aabb;
use crate::core::repo::parse_sh_vec;

#[derive(Debug, Clone)]
pub struct ParkourRenderBox {
    pub aabb: Aabb,
    pub color: u32,
    pub moving: bool,
}

#[derive(Debug, Clone)]
pub struct ParkourRenderFrame {
    pub segments: Vec<([f64; 3], [f64; 3], u32)>,
    pub boxes: Vec<ParkourRenderBox>,
    pub shortcuts: Vec<([f64; 3], [f64; 3], Aabb)>,
}

#[derive(Debug, Clone)]
pub struct ParkourCourse {
    pub locations: Vec<[f64; 3]>,
    pub shortcuts: Vec<(usize, usize)>,
    pub platform_size: f64,
    pub detection_range: f64,
    pub current: Option<usize>,
    pub visible: bool,
}

impl ParkourCourse {
    pub fn from_json(
        json: &JsonValue,
        offset: [f64; 3],
        platform_size: f64,
        detection_range: f64,
    ) -> Option<Self> {
        let loc_arr = json.get("locations")?.as_array()?;
        let mut locations = Vec::with_capacity(loc_arr.len());
        for item in loc_arr {
            if let Some(s) = item.as_str()
                && let Some(p) = parse_sh_vec(s)
            {
                locations.push([p[0] + offset[0], p[1] + offset[1], p[2] + offset[2]]);
            }
        }
        if locations.is_empty() {
            return None;
        }
        let mut shortcuts = Vec::new();
        if let Some(sc_arr) = json.get("shortCuts").and_then(JsonValue::as_array) {
            for sc in sc_arr {
                if let (Some(from), Some(to)) = (
                    sc.get("from").and_then(JsonValue::as_f64),
                    sc.get("to").and_then(JsonValue::as_f64),
                ) {
                    shortcuts.push((from as usize, to as usize));
                }
            }
        }
        Some(Self {
            locations,
            shortcuts,
            platform_size,
            detection_range,
            current: None,
            visible: false,
        })
    }

    pub fn reset(&mut self) {
        self.current = None;
        self.visible = false;
    }

    fn center(&self, p: [f64; 3]) -> [f64; 3] {
        [
            p[0] + self.platform_size * 0.5,
            p[1] + 1.0,
            p[2] + self.platform_size * 0.5,
        ]
    }

    fn block_aabb(&self, p: [f64; 3]) -> Aabb {
        Aabb::new(p, [p[0] + self.platform_size, p[1] + 1.0, p[2] + self.platform_size])
            .inflate(0.002)
    }

    pub fn update_and_build(
        &mut self,
        player_pos: [f64; 3],
        on_ground: bool,
        look_ahead_setting: usize,
        rainbow: bool,
        static_color: u32,
    ) -> Option<ParkourRenderFrame> {
        if self.locations.is_empty() {
            return None;
        }
        let look_ahead = look_ahead_setting + 1;
        if self.current == Some(self.locations.len() - 1) {
            self.visible = false;
        }
        if self.visible && on_ground {
            for (idx, &loc) in self.locations.iter().enumerate() {
                if dist(self.center(loc), player_pos) < self.detection_range {
                    self.current = Some(idx);
                }
            }
        }
        let to_start = dist(self.center(self.locations[0]), player_pos);
        if to_start < self.detection_range {
            self.visible = true;
            if self.current.is_none() {
                self.current = Some(0);
            }
        } else if to_start > 15.0 && self.current.unwrap_or(0) < 1 {
            self.visible = false;
        }
        let cur = self.current?;
        if !self.visible {
            return None;
        }

        let mut segments = Vec::new();
        let mut boxes = Vec::new();
        let end = (cur + look_ahead).min(self.locations.len());
        for i in cur..end {
            let color = color_for(i, rainbow, static_color);
            boxes.push(ParkourRenderBox {
                aabb: self.block_aabb(self.locations[i]),
                color,
                moving: false,
            });
            if i + 1 < end {
                segments.push((
                    self.center(self.locations[i]),
                    self.center(self.locations[i + 1]),
                    color,
                ));
            }
        }

        // Animated in-progress platform preview.
        if cur + look_ahead < self.locations.len() {
            let c0 = self.center(self.locations[cur]);
            let c1 = self.center(self.locations[cur + 1]);
            let span = dist(c0, c1);
            if span > 1e-4 && dist(player_pos, c1) <= span {
                let factor = (dist(player_pos, c0) / span).clamp(0.0, 1.0);
                let s = self.locations[cur + look_ahead - 1];
                let e = self.locations[cur + look_ahead];
                let interp = [
                    s[0] + (e[0] - s[0]) * factor,
                    s[1] + (e[1] - s[1]) * factor,
                    s[2] + (e[2] - s[2]) * factor,
                ];
                let base_c = color_for(cur + look_ahead, rainbow, static_color);
                let alpha = (((base_c >> 24) & 0xFF) as f32 * 0.6).round() as u32;
                let moving_c = (base_c & 0x00FF_FFFF) | (alpha << 24);
                segments.push((self.center(s), self.center(interp), moving_c));
                boxes.push(ParkourRenderBox {
                    aabb: self.block_aabb(interp).inflate(0.01),
                    color: moving_c,
                    moving: true,
                });
            }
        }

        let mut shortcuts = Vec::new();
        for &(from, to) in &self.shortcuts {
            if from >= cur && from < cur + look_ahead && to < self.locations.len() {
                shortcuts.push((
                    self.center(self.locations[from]),
                    self.center(self.locations[to]),
                    self.block_aabb(self.locations[to]),
                ));
            }
        }

        Some(ParkourRenderFrame {
            segments,
            boxes,
            shortcuts,
        })
    }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub fn color_for(index: usize, rainbow: bool, static_color: u32) -> u32 {
    if !rainbow {
        return static_color;
    }
    let hue = (-(index as f32) / 12.0).rem_euclid(1.0);
    hsv_to_argb(hue, 1.0, 0.75, 0xCC)
}

fn hsv_to_argb(h: f32, s: f32, v: f32, a: u32) -> u32 {
    let sector = (h * 6.0).floor() as i32;
    let f = h * 6.0 - sector as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match sector.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    (a << 24)
        | (((r * 255.0).round() as u32) << 16)
        | (((g * 255.0).round() as u32) << 8)
        | ((b * 255.0).round() as u32)
}

#[derive(Debug, Default)]
pub struct MirrorverseParkourState {
    pub lava_maze: Option<ParkourCourse>,
    pub upside_down: Option<ParkourCourse>,
    pub tubulator: Option<ParkourCourse>,
}

impl MirrorverseParkourState {
    pub fn reset_progress(&mut self) {
        if let Some(c) = &mut self.lava_maze {
            c.reset();
        }
        if let Some(c) = &mut self.upside_down {
            c.reset();
        }
        if let Some(c) = &mut self.tubulator {
            c.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::json::parse_json;

    #[test]
    fn parses_course_and_builds_lookahead_frame() {
        let json = parse_json(
            r#"{"locations":["0:64:0","2:64:0","4:64:0","6:64:0"],"shortCuts":[{"from":0,"to":3}]}"#,
        )
        .expect("valid json");
        let mut course = ParkourCourse::from_json(&json, [0.0, 0.0, 0.0], 1.0, 2.0).unwrap();
        let frame = course
            .update_and_build([0.5, 65.0, 0.5], true, 2, true, 0xCC55_FF55)
            .expect("visible near start");
        assert!(frame.boxes.len() >= 3);
        assert_eq!(frame.shortcuts.len(), 1);
        assert_ne!(color_for(0, true, 0), color_for(3, true, 0));
    }
}
