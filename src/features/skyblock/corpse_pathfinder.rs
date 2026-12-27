//! #15 Corpse Pathfinder — 3D voxel A*/Dijkstra + Held-Karp TSP (`VoxelPathfinder.kt`).

use crate::core::json::JsonValue;
use crate::core::repo::parse_sh_vec;
use crate::core::text::clean_hypixel_text;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const PASSABLE: u8 = 0;
pub const CLIMBABLE: u8 = 1;
pub const WATER: u8 = 2;
pub const SOLID: u8 = 3;
pub const TALL_SOLID: u8 = 4;
pub const UNLOADED: u8 = 5;

const MAX_SPAN_XZ: usize = 128;
const MAX_SPAN_Y: usize = 72;
const MAX_DROP: i32 = 18;
const DIAG_COST: f32 = std::f32::consts::SQRT_2;
const DIRS: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

pub fn classify_voxel(block_id: &str, max_collision_y: Option<f64>) -> u8 {
    let path = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    if path.contains("ladder") || path.contains("vine") || path.contains("scaffolding") {
        return CLIMBABLE;
    }
    if path == "water" || path == "bubble_column" {
        return WATER;
    }
    let Some(max_y) = max_collision_y else {
        return PASSABLE;
    };
    if max_y <= 0.25 {
        PASSABLE
    } else if max_y > 1.0 {
        TALL_SOLID
    } else {
        SOLID
    }
}

#[derive(Debug, Clone)]
pub struct VoxelGrid {
    pub min_x: i32,
    pub min_y: i32,
    pub min_z: i32,
    pub size_x: usize,
    pub size_y: usize,
    pub size_z: usize,
    pub cells: Vec<u8>,
}

impl VoxelGrid {
    pub fn from_sampler<F>(points: &[[i32; 3]], pad_xz: i32, pad_down: i32, pad_up: i32, mut sample: F) -> Self
    where
        F: FnMut([i32; 3]) -> u8,
    {
        if points.is_empty() {
            return Self {
                min_x: 0,
                min_y: 0,
                min_z: 0,
                size_x: 1,
                size_y: 1,
                size_z: 1,
                cells: vec![UNLOADED],
            };
        }
        let mut b_min = [i32::MAX; 3];
        let mut b_max = [i32::MIN; 3];
        for p in points {
            for i in 0..3 {
                b_min[i] = b_min[i].min(p[i]);
                b_max[i] = b_max[i].max(p[i]);
            }
        }
        let mut min_x = b_min[0] - pad_xz;
        let mut max_x = b_max[0] + pad_xz;
        let mut min_z = b_min[2] - pad_xz;
        let mut max_z = b_max[2] + pad_xz;
        let mut min_y = (b_min[1] - pad_down).max(-64);
        let mut max_y = (b_max[1] + pad_up).min(319);

        if (max_x - min_x + 1) as usize > MAX_SPAN_XZ {
            let cx = (b_min[0] + b_max[0]) / 2;
            min_x = cx - (MAX_SPAN_XZ as i32) / 2;
            max_x = min_x + (MAX_SPAN_XZ as i32) - 1;
        }
        if (max_z - min_z + 1) as usize > MAX_SPAN_XZ {
            let cz = (b_min[2] + b_max[2]) / 2;
            min_z = cz - (MAX_SPAN_XZ as i32) / 2;
            max_z = min_z + (MAX_SPAN_XZ as i32) - 1;
        }
        if (max_y - min_y + 1) as usize > MAX_SPAN_Y {
            let cy = (b_min[1] + b_max[1]) / 2;
            min_y = cy - (MAX_SPAN_Y as i32) / 2;
            max_y = min_y + (MAX_SPAN_Y as i32) - 1;
        }

        let size_x = (max_x - min_x + 1) as usize;
        let size_y = (max_y - min_y + 1) as usize;
        let size_z = (max_z - min_z + 1) as usize;
        let mut cells = vec![UNLOADED; size_x * size_y * size_z];
        let stride_y = size_z * size_x;
        for y in min_y..=max_y {
            let y_base = (y - min_y) as usize * stride_y;
            for z in min_z..=max_z {
                let z_base = y_base + (z - min_z) as usize * size_x;
                for x in min_x..=max_x {
                    cells[z_base + (x - min_x) as usize] = sample([x, y, z]);
                }
            }
        }
        Self {
            min_x,
            min_y,
            min_z,
            size_x,
            size_y,
            size_z,
            cells,
        }
    }

    pub fn volume(&self) -> usize {
        self.size_x * self.size_y * self.size_z
    }

    pub fn in_bounds(&self, x: i32, y: i32, z: i32) -> bool {
        x >= self.min_x
            && x < self.min_x + self.size_x as i32
            && y >= self.min_y
            && y < self.min_y + self.size_y as i32
            && z >= self.min_z
            && z < self.min_z + self.size_z as i32
    }

    pub fn index(&self, x: i32, y: i32, z: i32) -> usize {
        (((y - self.min_y) as usize * self.size_z) + (z - self.min_z) as usize) * self.size_x
            + (x - self.min_x) as usize
    }

    pub fn coords(&self, idx: usize) -> [i32; 3] {
        let x = self.min_x + (idx % self.size_x) as i32;
        let t = idx / self.size_x;
        let z = self.min_z + (t % self.size_z) as i32;
        let y = self.min_y + (t / self.size_z) as i32;
        [x, y, z]
    }

    pub fn cell(&self, x: i32, y: i32, z: i32) -> u8 {
        if self.in_bounds(x, y, z) {
            self.cells[self.index(x, y, z)]
        } else {
            UNLOADED
        }
    }

    pub const fn is_passable(c: u8) -> bool {
        c == PASSABLE || c == CLIMBABLE || c == WATER
    }

    pub const fn can_stand_on(c: u8) -> bool {
        c == SOLID || c == TALL_SOLID
    }

    pub fn is_standable(&self, x: i32, y: i32, z: i32) -> bool {
        let c = self.cell(x, y, z);
        if !Self::is_passable(c) || !Self::is_passable(self.cell(x, y + 1, z)) {
            return false;
        }
        c == CLIMBABLE || c == WATER || Self::can_stand_on(self.cell(x, y - 1, z))
    }

    pub fn snap_standable(&self, target: [i32; 3], max_radius: i32, prefer_down: bool) -> Option<usize> {
        if prefer_down {
            for dy in (0..=5).rev().map(|d| -d).rev() {
                let y = target[1] + dy;
                if self.is_standable(target[0], y, target[2]) {
                    return Some(self.index(target[0], y, target[2]));
                }
            }
        }
        let mut best: Option<(usize, i32, i32)> = None;
        for dy in -max_radius..=max_radius {
            for dz in -max_radius..=max_radius {
                for dx in -max_radius..=max_radius {
                    let d_sq = dx * dx + dy * dy + dz * dz;
                    let abs_dy = dy.abs();
                    if let Some((_, bd, ba)) = best
                        && (d_sq > bd || (d_sq == bd && abs_dy >= ba))
                    {
                        continue;
                    }
                    let [x, y, z] = [target[0] + dx, target[1] + dy, target[2] + dz];
                    if self.is_standable(x, y, z) {
                        best = Some((self.index(x, y, z), d_sq, abs_dy));
                    }
                }
            }
        }
        best.map(|(i, _, _)| i)
    }
}

#[derive(Copy, Clone)]
struct QueueEntry {
    node: usize,
    dist: f32,
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && self.dist.to_bits() == other.dist.to_bits()
    }
}

impl Eq for QueueEntry {}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.dist.total_cmp(&self.dist)
    }
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct DijkstraOut {
    dist: Vec<f32>,
    parent: Vec<Option<usize>>,
}

fn run_dijkstra(
    grid: &VoxelGrid,
    start_idx: usize,
    goal_set: &[bool],
    goal_count: usize,
    max_expansions: usize,
) -> DijkstraOut {
    let vol = grid.volume();
    let mut dist = vec![f32::INFINITY; vol];
    let mut parent = vec![None; vol];
    let mut settled = vec![false; vol];
    let mut heap = BinaryHeap::with_capacity(256);

    dist[start_idx] = 0.0;
    heap.push(QueueEntry {
        node: start_idx,
        dist: 0.0,
    });
    let mut remaining = goal_count;
    if goal_set[start_idx] {
        remaining = remaining.saturating_sub(1);
    }
    let mut expansions = 0;

    while let Some(QueueEntry { node: u, dist: d }) = heap.pop() {
        if remaining == 0 || expansions >= max_expansions {
            break;
        }
        if settled[u] || d > dist[u] {
            continue;
        }
        settled[u] = true;
        expansions += 1;
        if goal_set[u] && u != start_idx {
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
        let [x, y, z] = grid.coords(u);
        let cur = grid.cells[u];

        let mut relax = |nx: i32, ny: i32, nz: i32, cost: f32| {
            if !grid.in_bounds(nx, ny, nz) {
                return;
            }
            let ni = grid.index(nx, ny, nz);
            if settled[ni] {
                return;
            }
            let nd = d + cost;
            if nd < dist[ni] {
                dist[ni] = nd;
                parent[ni] = Some(u);
                heap.push(QueueEntry { node: ni, dist: nd });
            }
        };

        if cur == CLIMBABLE || cur == WATER {
            if VoxelGrid::is_passable(grid.cell(x, y + 1, z))
                && VoxelGrid::is_passable(grid.cell(x, y + 2, z))
            {
                relax(x, y + 1, z, 1.3);
            }
            if grid.is_standable(x, y - 1, z) {
                relax(x, y - 1, z, 1.1);
            }
        }
        if grid.cell(x, y - 1, z) == CLIMBABLE && VoxelGrid::is_passable(grid.cell(x, y, z)) {
            relax(x, y - 1, z, 1.1);
        }

        for &(dx, dz) in &DIRS {
            let is_diag = dx != 0 && dz != 0;
            let base = if is_diag { DIAG_COST } else { 1.0 };
            if is_diag
                && (!VoxelGrid::is_passable(grid.cell(x + dx, y, z))
                    || !VoxelGrid::is_passable(grid.cell(x, y, z + dz))
                    || !VoxelGrid::is_passable(grid.cell(x + dx, y + 1, z))
                    || !VoxelGrid::is_passable(grid.cell(x, y + 1, z + dz)))
            {
                continue;
            }
            let nx = x + dx;
            let nz = z + dz;
            if grid.is_standable(nx, y, nz) {
                relax(nx, y, nz, base);
            } else if VoxelGrid::is_passable(grid.cell(x, y + 2, z))
                && grid.cell(nx, y, nz) != TALL_SOLID
                && grid.is_standable(nx, y + 1, nz)
                && (!is_diag
                    || (VoxelGrid::is_passable(grid.cell(x + dx, y + 1, z))
                        && VoxelGrid::is_passable(grid.cell(x, y + 1, z + dz))
                        && VoxelGrid::is_passable(grid.cell(x + dx, y + 2, z))
                        && VoxelGrid::is_passable(grid.cell(x, y + 2, z + dz))))
            {
                relax(nx, y + 1, nz, base + 0.4);
            } else if VoxelGrid::is_passable(grid.cell(nx, y, nz))
                && VoxelGrid::is_passable(grid.cell(nx, y + 1, nz))
            {
                let mut dropped = false;
                for dy in 1..=MAX_DROP {
                    let ty = y - dy;
                    if !VoxelGrid::is_passable(grid.cell(nx, ty, nz)) {
                        break;
                    }
                    if grid.is_standable(nx, ty, nz) {
                        relax(nx, ty, nz, base + dy as f32 * 0.35);
                        dropped = true;
                        break;
                    }
                }
                if !dropped
                    && !is_diag
                    && VoxelGrid::is_passable(grid.cell(x, y + 2, z))
                    && VoxelGrid::is_passable(grid.cell(nx, y + 2, nz))
                {
                    let jx = x + 2 * dx;
                    let jz = z + 2 * dz;
                    if grid.is_standable(jx, y, jz) {
                        relax(jx, y, jz, 2.8);
                    } else if VoxelGrid::is_passable(grid.cell(jx, y, jz))
                        && grid.is_standable(jx, y - 1, jz)
                    {
                        relax(jx, y - 1, jz, 3.0);
                    }
                }
            }
        }
    }

    DijkstraOut { dist, parent }
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct TourResult {
    pub ordered_ids: Vec<usize>,
    pub segments: Vec<Vec<[f64; 3]>>,
}

pub fn solve_tour(
    grid: &VoxelGrid,
    start_pos: [i32; 3],
    targets: &[(usize, [i32; 3])],
    max_expansions: usize,
) -> TourResult {
    if targets.is_empty() {
        return TourResult {
            ordered_ids: Vec::new(),
            segments: Vec::new(),
        };
    }
    let Some(start_idx) = grid.snap_standable(start_pos, 4, true) else {
        return TourResult {
            ordered_ids: Vec::new(),
            segments: Vec::new(),
        };
    };

    let mut goal_set = vec![false; grid.volume()];
    let mut goal_count = 0;
    let mut snapped = Vec::with_capacity(targets.len());
    for &(id, pos) in targets {
        if let Some(idx) = grid.snap_standable(pos, 3, false) {
            if !goal_set[idx] {
                goal_set[idx] = true;
                goal_count += 1;
            }
            snapped.push((id, idx));
        }
    }
    if snapped.is_empty() {
        return TourResult {
            ordered_ids: Vec::new(),
            segments: Vec::new(),
        };
    }

    let start_res = run_dijkstra(grid, start_idx, &goal_set, goal_count, max_expansions);
    let mut reach: Vec<(usize, usize, f32)> = Vec::new();
    for (id, idx) in snapped {
        let d = start_res.dist[idx];
        if d.is_finite() {
            reach.push((id, idx, d));
        }
    }
    let m = reach.len();
    if m == 0 {
        return TourResult {
            ordered_ids: Vec::new(),
            segments: Vec::new(),
        };
    }
    if m == 1 {
        let seg = reconstruct_segment(grid, start_idx, reach[0].1, &start_res.parent);
        return TourResult {
            ordered_ids: vec![reach[0].0],
            segments: vec![seg],
        };
    }

    let mut from_target = Vec::with_capacity(m);
    let mut matrix = vec![vec![f32::INFINITY; m]; m];
    for i in 0..m {
        let res = run_dijkstra(grid, reach[i].1, &goal_set, goal_count, max_expansions);
        for j in 0..m {
            matrix[i][j] = res.dist[reach[j].1];
        }
        from_target.push(res);
    }

    let start_dists: Vec<f32> = reach.iter().map(|r| r.2).collect();
    let order = if m <= 10 {
        solve_held_karp(m, &start_dists, &matrix)
    } else {
        solve_greedy(m, &start_dists, &matrix)
    };

    let ordered_ids = order.iter().map(|&i| reach[i].0).collect();
    let mut segments = Vec::with_capacity(order.len());
    segments.push(reconstruct_segment(
        grid,
        start_idx,
        reach[order[0]].1,
        &start_res.parent,
    ));
    for w in order.windows(2) {
        let a = w[0];
        let b = w[1];
        if matrix[a][b].is_finite() {
            let seg = reconstruct_segment(grid, reach[a].1, reach[b].1, &from_target[a].parent);
            if !seg.is_empty() {
                segments.push(seg);
            }
        }
    }
    TourResult {
        ordered_ids,
        segments,
    }
}

fn solve_held_karp(m: usize, start_dist: &[f32], dist: &[Vec<f32>]) -> Vec<usize> {
    let full = (1usize << m) - 1;
    let mut dp = vec![vec![f32::INFINITY; m]; 1 << m];
    let mut prev = vec![vec![None::<usize>; m]; 1 << m];
    for i in 0..m {
        dp[1 << i][i] = start_dist[i];
    }
    for mask in 1..=full {
        for last in 0..m {
            let cur = dp[mask][last];
            if !cur.is_finite() {
                continue;
            }
            for next in 0..m {
                let bit = 1usize << next;
                if mask & bit != 0 {
                    continue;
                }
                let edge = dist[last][next];
                if !edge.is_finite() {
                    continue;
                }
                let nmask = mask | bit;
                let cand = cur + edge;
                if cand < dp[nmask][next] {
                    dp[nmask][next] = cand;
                    prev[nmask][next] = Some(last);
                }
            }
        }
    }
    let Some(mut cur) = (0..m)
        .filter(|&i| dp[full][i].is_finite())
        .min_by(|&a, &b| dp[full][a].total_cmp(&dp[full][b]))
    else {
        return solve_greedy(m, start_dist, dist);
    };
    let mut order = vec![0; m];
    let mut mask = full;
    for pos in (0..m).rev() {
        order[pos] = cur;
        let p = prev[mask][cur];
        mask ^= 1usize << cur;
        if let Some(prev_node) = p {
            cur = prev_node;
        }
    }
    order
}

fn solve_greedy(m: usize, start_dist: &[f32], dist: &[Vec<f32>]) -> Vec<usize> {
    let mut visited = vec![false; m];
    let mut order = Vec::with_capacity(m);
    let Some(mut cur) = (0..m).min_by(|&a, &b| start_dist[a].total_cmp(&start_dist[b])) else {
        return order;
    };
    visited[cur] = true;
    order.push(cur);
    while order.len() < m {
        let next = (0..m)
            .filter(|&j| !visited[j])
            .min_by(|&a, &b| dist[cur][a].total_cmp(&dist[cur][b]));
        let Some(n) = next else { break };
        visited[n] = true;
        order.push(n);
        cur = n;
    }
    order
}

fn reconstruct_segment(
    grid: &VoxelGrid,
    start_idx: usize,
    goal_idx: usize,
    parent: &[Option<usize>],
) -> Vec<[f64; 3]> {
    let to_vec = |idx: usize| -> [f64; 3] {
        let [x, y, z] = grid.coords(idx);
        let y_off = if grid.cells[idx] == CLIMBABLE { 0.5 } else { 0.35 };
        [f64::from(x) + 0.5, f64::from(y) + y_off, f64::from(z) + 0.5]
    };
    if start_idx == goal_idx {
        return vec![to_vec(start_idx)];
    }
    let mut rev = Vec::new();
    let mut cur = Some(goal_idx);
    let mut guard = grid.volume();
    while let Some(c) = cur {
        if guard == 0 {
            break;
        }
        guard -= 1;
        rev.push(to_vec(c));
        if c == start_idx {
            break;
        }
        cur = parent[c];
    }
    if rev.is_empty() || cur != Some(start_idx) {
        return Vec::new();
    }
    rev.reverse();
    simplify_collinear(rev)
}

pub fn simplify_collinear(points: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    if points.len() <= 2 {
        return points;
    }
    let mut out = Vec::with_capacity(points.len());
    out.push(points[0]);
    for i in 1..points.len() - 1 {
        let a = *out.last().unwrap_or(&points[0]);
        let b = points[i];
        let c = points[i + 1];
        let v1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v2 = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
        let l1 = (v1[0] * v1[0] + v1[1] * v1[1] + v1[2] * v1[2]).sqrt();
        let l2 = (v2[0] * v2[0] + v2[1] * v2[1] + v2[2] * v2[2]).sqrt();
        if l1 < 1e-6 || l2 < 1e-6 {
            continue;
        }
        let dot = (v1[0] * v2[0] + v1[1] * v2[1] + v1[2] * v2[2]) / (l1 * l2);
        if dot < 1.0 - 1e-4 {
            out.push(b);
        }
    }
    if let Some(&last) = points.last() {
        out.push(last);
    }
    out
}

#[allow(dead_code)]
pub fn trim_polyline(points: &[[f64; 3]], player_pos: [f64; 3]) -> Vec<[f64; 3]> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let (next_idx, proj) = project_onto(points, player_pos);
    let mut out = Vec::with_capacity(points.len() - next_idx + 2);
    let start = [player_pos[0], player_pos[1] + 0.35, player_pos[2]];
    out.push(start);
    let d_sq = dist3_sq(start, proj);
    if d_sq > 0.04 {
        out.push(proj);
    }
    out.extend_from_slice(&points[next_idx..]);
    out
}

pub fn distance_along(points: &[[f64; 3]], from: [f64; 3]) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    if points.len() == 1 {
        return dist3_sq(from, points[0]).sqrt();
    }
    let (next_idx, proj) = project_onto(points, from);
    let mut total = dist3_sq(proj, points[next_idx]).sqrt();
    for w in points[next_idx..].windows(2) {
        total += dist3_sq(w[0], w[1]).sqrt();
    }
    total
}

fn project_onto(points: &[[f64; 3]], pos: [f64; 3]) -> (usize, [f64; 3]) {
    let mut best_d = f64::INFINITY;
    let mut best_next = 1;
    let mut best_p = points[0];
    for (i, w) in points.windows(2).enumerate() {
        let a = w[0];
        let b = w[1];
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len_sq = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
        let p = if len_sq < 1e-9 {
            a
        } else {
            let t = (((pos[0] - a[0]) * ab[0]
                + (pos[1] - a[1]) * ab[1]
                + (pos[2] - a[2]) * ab[2])
                / len_sq)
                .clamp(0.0, 1.0);
            [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t]
        };
        let d = dist3_sq(p, pos);
        if d < best_d {
            best_d = d;
            best_next = i + 1;
            best_p = p;
        }
    }
    (best_next, best_p)
}

fn dist3_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[derive(Debug, Clone)]
pub struct CorpseSpot {
    pub id: usize,
    pub label: String,
    pub pos: [i32; 3],
    pub looted: bool,
}

#[derive(Debug, Default)]
pub struct CorpsePathfinderState {
    pub spots: Vec<CorpseSpot>,
    pub tour: TourResult,
    pub dirty: bool,
    pub last_solve_tick: u64,
    next_id: usize,
}

impl CorpsePathfinderState {
    pub fn reset_level(&mut self) {
        self.spots.clear();
        self.tour = TourResult::default();
        self.dirty = false;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn register_corpse(&mut self, label: &str, pos: [i32; 3]) {
        let already = self.spots.iter().any(|s| {
            let dx = s.pos[0] - pos[0];
            let dy = s.pos[1] - pos[1];
            let dz = s.pos[2] - pos[2];
            dx * dx + dy * dy + dz * dz <= 9
        });
        if !already {
            self.next_id += 1;
            self.spots.push(CorpseSpot {
                id: self.next_id,
                label: label.to_owned(),
                pos,
                looted: false,
            });
            self.dirty = true;
        }
    }

    pub fn on_chat(&mut self, raw: &str, player_pos: Option<[f64; 3]>) {
        let clean = clean_hypixel_text(raw);
        if clean.contains("CORPSE LOOT!")
            && let Some(pp) = player_pos
            && let Some(nearest) = self
                .spots
                .iter_mut()
                .filter(|s| !s.looted)
                .min_by(|a, b| {
                    let da = dist3_sq(
                        pp,
                        [a.pos[0] as f64, a.pos[1] as f64, a.pos[2] as f64],
                    );
                    let db = dist3_sq(
                        pp,
                        [b.pos[0] as f64, b.pos[1] as f64, b.pos[2] as f64],
                    );
                    da.total_cmp(&db)
                })
        {
            nearest.looted = true;
            self.dirty = true;
        }
    }

    pub fn active_spots(&self) -> Vec<(usize, [i32; 3])> {
        self.spots
            .iter()
            .filter(|s| !s.looted)
            .map(|s| (s.id, s.pos))
            .collect()
    }

    pub fn hud_text(&self, player_pos: [f64; 3]) -> Option<String> {
        let remaining = self.spots.iter().filter(|s| !s.looted).count();
        if remaining == 0 {
            return None;
        }
        let next_dist = self
            .tour
            .segments
            .first()
            .map(|seg| distance_along(seg, player_pos));
        Some(match next_dist {
            Some(d) => format!("Corpses left: {remaining} | Next: {d:.1}m"),
            None => format!("Corpses left: {remaining}"),
        })
    }

    #[allow(dead_code)]
    pub fn parse_known_corpse_labels(repo_json: &JsonValue) -> Vec<(String, [i32; 3])> {
        let mut out = Vec::new();
        if let Some(entries) = repo_json.as_object() {
            for (k, v) in entries {
                if let Some(arr) = v.get("locations").and_then(JsonValue::as_array) {
                    for item in arr {
                        if let Some(vec_s) = item.as_str()
                            && let Some(p) = parse_sh_vec(vec_s)
                        {
                            out.push((k.clone(), [p[0] as i32, p[1] as i32, p[2] as i32]));
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_flat_step_drop_ladder_and_held_karp_tour() {
        let points = [[0, 64, 0], [6, 64, 0], [10, 64, 0]];
        let grid = VoxelGrid::from_sampler(&points, 2, 4, 4, |[_, y, _]| {
            if y < 64 { SOLID } else { PASSABLE }
        });
        let tour = solve_tour(&grid, [0, 64, 0], &[(2, [10, 64, 0]), (1, [6, 64, 0])], 20_000);
        // Should visit closer spot 1 before farther spot 2.
        assert_eq!(tour.ordered_ids, vec![1, 2]);
        assert_eq!(tour.segments.len(), 2);

        // Step-up 1 block + drop test.
        let step_grid = VoxelGrid::from_sampler(&[[0, 64, 0], [3, 65, 0]], 2, 3, 4, |[x, y, _]| {
            if (x >= 2 && y <= 64) || y < 64 {
                SOLID
            } else {
                PASSABLE
            }
        });
        let step_tour = solve_tour(&step_grid, [0, 64, 0], &[(7, [3, 65, 0])], 5_000);
        assert_eq!(step_tour.ordered_ids, vec![7]);

        // Ladder climb test.
        let ladder_grid = VoxelGrid::from_sampler(&[[0, 64, 0], [0, 67, 0]], 2, 2, 3, |[x, y, z]| {
            if y < 64 {
                SOLID
            } else if x == 0 && z == 0 && (64..=67).contains(&y) {
                CLIMBABLE
            } else {
                PASSABLE
            }
        });
        let climb = solve_tour(&ladder_grid, [0, 64, 0], &[(9, [0, 67, 0])], 5_000);
        assert_eq!(climb.ordered_ids, vec![9]);
    }

    #[test]
    fn simplifies_collinear_and_trims_polyline() {
        let pts = vec![[0.5, 64.35, 0.5], [1.5, 64.35, 0.5], [2.5, 64.35, 0.5], [2.5, 64.35, 2.5]];
        let simplified = simplify_collinear(pts);
        assert_eq!(simplified.len(), 3);
        let trimmed = trim_polyline(&simplified, [1.5, 64.0, 0.5]);
        assert_eq!(trimmed.len(), 3);
        assert!((distance_along(&simplified, [1.5, 64.0, 0.5]) - 3.0).abs() < 0.5);
    }
}
