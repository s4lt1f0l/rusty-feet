//! #30 Peach Blossom — ambient falling cherry blossom petals (`PeachBlossom.kt`).

use std::f64::consts::TAU;

#[derive(Debug, Clone)]
pub struct PeachBlossomRng {
    state: u64,
}

impl Default for PeachBlossomRng {
    fn default() -> Self {
        Self {
            state: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

impl PeachBlossomRng {
    #[cfg(test)]
    pub fn seed(&mut self, seed: u64) {
        if seed != 0 {
            self.state = seed;
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Sample `density` petal spawn positions uniformly across a horizontal disk `height` above `player_pos`.
pub fn sample_petal_positions(
    player_pos: [f64; 3],
    density: usize,
    radius: f64,
    height: f64,
    rng: &mut PeachBlossomRng,
) -> Vec<[f64; 3]> {
    if density == 0 || !radius.is_finite() || radius <= 0.0 || !height.is_finite() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(density);
    for _ in 0..density {
        let r = radius * rng.next_f64().sqrt();
        let angle = rng.next_f64() * TAU;
        let x = player_pos[0] + r * angle.cos();
        let z = player_pos[2] + r * angle.sin();
        let y = player_pos[1] + height + (rng.next_f64() * 2.0 - 1.0);
        out.push([x, y, z]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_positions_within_disk_and_height_band() {
        let mut rng = PeachBlossomRng::default();
        rng.seed(12345);
        let center = [10.0, 64.0, -5.0];
        let pts = sample_petal_positions(center, 40, 12.0, 8.0, &mut rng);
        assert_eq!(pts.len(), 40);
        for p in pts {
            let dx = p[0] - center[0];
            let dz = p[2] - center[2];
            assert!((dx * dx + dz * dz).sqrt() <= 12.0 + 1e-6);
            assert!(p[1] >= 71.0 - 1e-6 && p[1] <= 73.0 + 1e-6);
        }
        assert!(sample_petal_positions(center, 0, 12.0, 8.0, &mut rng).is_empty());
        assert!(sample_petal_positions(center, 10, 0.0, 8.0, &mut rng).is_empty());
    }
}
