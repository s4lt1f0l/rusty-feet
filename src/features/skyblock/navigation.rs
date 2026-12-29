use crate::core::json::JsonValue;
use crate::core::location::Island;
use crate::core::repo::parse_sh_vec;
use crate::core::text::{clean_hypixel_text, strip_control_codes};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

const TARGET_REACHED_DIST_SQ: f64 = 9.0;
const ON_PATH_MAX_DIST_SQ: f64 = 49.0;

pub const MULTI_NAV_TAGS: &[&str] = &[
    "hoppity",
    "rift_effigy",
    "rift_montezuma",
    "crimson_miniboss",
    "SPIDER_RELIC",
    "end_golem",
    "fishing_hotspot",
    "fishing_wormhole",
    "fairy_soul",
    "hideonleaf",
    "hideonsun",
    "tree_protection_order",
    "honeyhive",
    "safari_bell",
    "hideyho",
    "pangolin_area",
    "sanger_area",
    "floor_drops",
];

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GraphNode {
    pub id: i32,
    pub pos: [f64; 3],
    pub name: Option<String>,
    pub clean_name: Option<String>,
    pub tags: Vec<String>,
    pub neighbors: Vec<(usize, f64)>,
}

#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    id_to_idx: HashMap<i32, usize>,
}

impl Graph {
    pub fn from_json(value: &JsonValue) -> Option<Self> {
        let entries = value.as_object()?;
        let mut nodes = Vec::with_capacity(entries.len());
        let mut raw_edges: Vec<Vec<(i32, f64)>> = Vec::with_capacity(entries.len());
        let mut id_to_idx = HashMap::with_capacity(entries.len());

        for (id_str, obj) in entries {
            let Ok(id) = id_str.parse::<i32>() else {
                continue;
            };
            let Some(pos) = obj
                .get("Position")
                .and_then(JsonValue::as_str)
                .and_then(parse_sh_vec)
            else {
                continue;
            };
            let name = obj.get("Name").and_then(JsonValue::as_str).map(str::to_owned);
            let clean_name = name.as_deref().map(|n| strip_control_codes(n).into_owned());
            let tags = obj
                .get("Tags")
                .and_then(JsonValue::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let mut edges = Vec::new();
            if let Some(nbrs) = obj.get("Neighbours").and_then(JsonValue::as_object) {
                for (nid_str, w_val) in nbrs {
                    if let (Ok(nid), Some(w)) = (nid_str.parse::<i32>(), w_val.as_f64())
                        && w.is_finite()
                        && w >= 0.0
                    {
                        edges.push((nid, w));
                    }
                }
            }
            let idx = nodes.len();
            id_to_idx.insert(id, idx);
            nodes.push(GraphNode {
                id,
                pos,
                name,
                clean_name,
                tags,
                neighbors: Vec::new(),
            });
            raw_edges.push(edges);
        }

        for (idx, edges) in raw_edges.into_iter().enumerate() {
            let mut resolved = Vec::with_capacity(edges.len());
            for (nid, w) in edges {
                if let Some(&n_idx) = id_to_idx.get(&nid) {
                    resolved.push((n_idx, w));
                }
            }
            nodes[idx].neighbors = resolved;
        }
        Some(Self { nodes, id_to_idx })
    }

    #[allow(dead_code)]
    pub fn node_by_id(&self, id: i32) -> Option<(usize, &GraphNode)> {
        self.id_to_idx.get(&id).map(|&i| (i, &self.nodes[i]))
    }

    pub fn nearest_node(&self, pos: [f64; 3]) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| dist_sq(a.pos, pos).total_cmp(&dist_sq(b.pos, pos)))
            .map(|(i, _)| i)
    }

    pub fn search_nodes(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.clean_name.is_some())
                .map(|(i, _)| i)
                .collect();
        }
        let mut exact = Vec::new();
        let mut contains = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            let Some(name) = n.clean_name.as_deref() else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            if lower == q {
                exact.push(i);
            } else if lower.contains(&q) {
                contains.push(i);
            }
        }
        exact.extend(contains);
        exact
    }

    pub fn nodes_with_tag(&self, tag_query: &str) -> Vec<usize> {
        let norm = tag_query.trim().replace(' ', "_").to_ascii_lowercase();
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.tags.iter().any(|t| t.to_ascii_lowercase() == norm))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn available_multi_tags(&self) -> Vec<&'static str> {
        let present: HashSet<String> = self
            .nodes
            .iter()
            .flat_map(|n| n.tags.iter().map(|t| t.to_ascii_lowercase()))
            .collect();
        MULTI_NAV_TAGS
            .iter()
            .copied()
            .filter(|t| present.contains(&t.to_ascii_lowercase()))
            .collect()
    }

    pub fn dijkstra(&self, start: usize, goal: Option<usize>) -> (Vec<f64>, Vec<Option<usize>>) {
        let n = self.nodes.len();
        let mut dist = vec![f64::INFINITY; n];
        let mut prev = vec![None; n];
        let mut heap = BinaryHeap::new();
        if start >= n {
            return (dist, prev);
        }
        dist[start] = 0.0;
        heap.push(HeapItem {
            node: start,
            cost: 0.0,
        });

        while let Some(HeapItem { node: u, cost }) = heap.pop() {
            if cost > dist[u] {
                continue;
            }
            if goal == Some(u) {
                break;
            }
            for &(v, w) in &self.nodes[u].neighbors {
                let next = cost + w;
                if next < dist[v] {
                    dist[v] = next;
                    prev[v] = Some(u);
                    heap.push(HeapItem {
                        node: v,
                        cost: next,
                    });
                }
            }
        }
        (dist, prev)
    }

    pub fn shortest_path(&self, start: usize, goal: usize) -> Option<(Vec<usize>, f64)> {
        if start >= self.nodes.len() || goal >= self.nodes.len() {
            return None;
        }
        let (dist, prev) = self.dijkstra(start, Some(goal));
        let total = dist[goal];
        if !total.is_finite() {
            return None;
        }
        let mut rev = Vec::new();
        let mut cur = Some(goal);
        while let Some(c) = cur {
            rev.push(c);
            if c == start {
                break;
            }
            cur = prev[c];
        }
        rev.reverse();
        Some((rev, total))
    }

    pub fn route_multi(&self, player_pos: [f64; 3], targets: &[usize]) -> Vec<usize> {
        if targets.len() <= 1 {
            return targets.to_vec();
        }
        let start = match self.nearest_node(player_pos) {
            Some(s) => s,
            None => return targets.to_vec(),
        };
        let mut dists: HashMap<usize, Vec<f64>> = HashMap::new();
        dists.insert(start, self.dijkstra(start, None).0);
        for &t in targets {
            dists.entry(t).or_insert_with(|| self.dijkstra(t, None).0);
        }
        let edge = |a: usize, b: usize| -> f64 {
            dists.get(&a).and_then(|v| v.get(b)).copied().unwrap_or(f64::INFINITY)
        };

        let mut remaining: Vec<usize> = targets.to_vec();
        let mut route = Vec::with_capacity(targets.len());
        let mut cur = start;
        while !remaining.is_empty() {
            let best_i = (0..remaining.len())
                .min_by(|&a, &b| edge(cur, remaining[a]).total_cmp(&edge(cur, remaining[b])))
                .unwrap_or(0);
            let next = remaining.swap_remove(best_i);
            route.push(next);
            cur = next;
        }

        if route.len() >= 3 {
            let mut improved = true;
            let mut iter = 0;
            while improved && iter < 150 {
                improved = false;
                iter += 1;
                for i in 0..route.len() - 1 {
                    let prev_n = if i == 0 { start } else { route[i - 1] };
                    for j in (i + 1)..route.len() {
                        let old = edge(prev_n, route[i])
                            + if j + 1 < route.len() {
                                edge(route[j], route[j + 1])
                            } else {
                                0.0
                            };
                        let new = edge(prev_n, route[j])
                            + if j + 1 < route.len() {
                                edge(route[i], route[j + 1])
                            } else {
                                0.0
                            };
                        if new + 1e-6 < old {
                            route[i..=j].reverse();
                            improved = true;
                        }
                    }
                }
            }
        }
        route
    }
}

#[derive(Copy, Clone)]
struct HeapItem {
    node: usize,
    cost: f64,
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.cost.to_bits() == other.cost.to_bits() && self.node == other.node
    }
}

impl Eq for HeapItem {}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.total_cmp(&self.cost)
    }
}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn island_graph_name(island: Island, sidebar_lines: &[String]) -> Option<&'static str> {
    match island {
        Island::Hub => Some("HUB"),
        Island::SpiderDen => Some("SPIDER_DEN"),
        Island::CrimsonIsle => Some("CRIMSON_ISLE"),
        Island::TheEnd => Some("THE_END"),
        Island::GoldMine => Some("GOLD_MINES"),
        Island::DeepCaverns => Some("DEEP_CAVERNS"),
        Island::DwarvenMines => {
            let glacite = sidebar_lines.iter().any(|raw| {
                let clean = clean_hypixel_text(raw);
                clean.contains("Glacite Tunnels")
                    || clean.contains("Dwarven Base Camp")
                    || clean.contains("Great Glacite Lake")
                    || clean.contains("Fossil Research Center")
            });
            if glacite {
                Some("GLACITE_TUNNELS")
            } else {
                Some("DWARVEN_MINES")
            }
        }
        Island::CrystalHollows => Some("CRYSTAL_HOLLOWS"),
        Island::FarmingIsland => Some("THE_FARMING_ISLANDS"),
        Island::ThePark => Some("THE_PARK"),
        Island::DungeonHub => Some("DUNGEON_HUB"),
        Island::JerryWorkshop => Some("WINTER"),
        Island::Rift => Some("THE_RIFT"),
        Island::BackwaterBayou => Some("BACKWATER_BAYOU"),
        Island::LotusAtoll => Some("LOTUS_ATOLL"),
        Island::TorrhusCanyon => Some("TORRHUS_CANYON"),
        Island::Safari => Some("SAFARI"),
        Island::Galatea => Some("GALATEA"),
        _ => None,
    }
}

pub fn parse_coords(input: &str) -> Option<[f64; 3]> {
    let clean = clean_hypixel_text(input);
    if let Some(v) = parse_labeled_coords(&clean) {
        return Some(v);
    }
    if let Some(v) = parse_plain_coords(&clean) {
        return Some(v);
    }
    let body = extract_chat_body(&clean)?;
    if let Some(v) = parse_plain_coords(body) {
        return Some(v);
    }
    parse_first_three_number_run(body)
}

fn is_coord_filler_char(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            ',' | ';' | '/' | '|' | ':' | 'x' | 'y' | 'z' | 'X' | 'Y' | 'Z' | '=' | '(' | ')' | '[' | ']'
        )
}

fn extract_numbers_in_order(text: &str) -> Vec<(usize, usize, f64)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let prev = if i == 0 { None } else { Some(bytes[i - 1]) };
        let prev_blocks = prev.is_some_and(|p| p == b'.' || p.is_ascii_digit() || p == b'-');
        let starts_num = bytes[i].is_ascii_digit()
            || (bytes[i] == b'-' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit());
        if !prev_blocks && starts_num {
            let start = i;
            if bytes[i] == b'-' {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if let Ok(val) = text[start..i].parse::<f64>()
                && val.is_finite()
            {
                out.push((start, i, val));
            }
            continue;
        }
        i += 1;
    }
    out
}

fn parse_plain_coords(text: &str) -> Option<[f64; 3]> {
    let nums = extract_numbers_in_order(text);
    if nums.len() != 3 {
        return None;
    }
    let mut cursor = 0usize;
    for &(start, end, _) in &nums {
        if !text[cursor..start].chars().all(is_coord_filler_char) {
            return None;
        }
        cursor = end;
    }
    if !text[cursor..].chars().all(is_coord_filler_char) {
        return None;
    }
    Some([nums[0].2, nums[1].2, nums[2].2])
}

fn is_run_separator(sep: &str) -> bool {
    if sep.is_empty() {
        return false;
    }
    let mut delims = 0usize;
    let mut has_ws = false;
    for c in sep.chars() {
        if c.is_whitespace() {
            has_ws = true;
        } else if matches!(c, ',' | ';' | '/') {
            delims += 1;
        } else {
            return false;
        }
    }
    delims <= 1 && (delims == 1 || has_ws)
}

fn parse_first_three_number_run(body: &str) -> Option<[f64; 3]> {
    let nums = extract_numbers_in_order(body);
    if nums.len() < 3 {
        return None;
    }
    for w in nums.windows(3) {
        let s1 = &body[w[0].1..w[1].0];
        let s2 = &body[w[1].1..w[2].0];
        if is_run_separator(s1) && is_run_separator(s2) {
            let after_ok = w[2].1 >= body.len()
                || body[w[2].1..]
                    .chars()
                    .next()
                    .is_some_and(|c| !c.is_ascii_alphanumeric() && c != '.');
            if after_ok {
                return Some([w[0].2, w[1].2, w[2].2]);
            }
        }
    }
    None
}

fn extract_chat_body(clean: &str) -> Option<&str> {
    let (prefix, body) = clean.split_once(": ")?;
    let trimmed_body = body.trim();
    if trimmed_body.is_empty() {
        return None;
    }
    let mut in_bracket = 0usize;
    let mut in_paren = 0usize;
    let mut has_sender = false;
    let mut tok_start: Option<usize> = None;
    for (i, ch) in prefix.char_indices() {
        match ch {
            '[' => {
                if let Some(s) = tok_start.take()
                    && in_bracket == 0
                    && in_paren == 0
                    && (1..=16).contains(&(i - s))
                {
                    has_sender = true;
                }
                in_bracket += 1;
            }
            ']' => in_bracket = in_bracket.saturating_sub(1),
            '(' => {
                if let Some(s) = tok_start.take()
                    && in_bracket == 0
                    && in_paren == 0
                    && (1..=16).contains(&(i - s))
                {
                    has_sender = true;
                }
                in_paren += 1;
            }
            ')' => in_paren = in_paren.saturating_sub(1),
            c if in_bracket == 0 && in_paren == 0 && (c.is_ascii_alphanumeric() || c == '_') => {
                if tok_start.is_none() {
                    tok_start = Some(i);
                }
            }
            _ => {
                if let Some(s) = tok_start.take()
                    && in_bracket == 0
                    && in_paren == 0
                    && (1..=16).contains(&(i - s))
                {
                    has_sender = true;
                }
            }
        }
    }
    if let Some(s) = tok_start
        && in_bracket == 0
        && in_paren == 0
        && (1..=16).contains(&(prefix.len() - s))
    {
        has_sender = true;
    }
    has_sender.then_some(trimmed_body)
}

fn parse_axis_after_from(s: &str, start_idx: usize, label: char) -> Option<(f64, usize, usize)> {
    let bytes = s.as_bytes();
    let lower = label.to_ascii_lowercase() as u8;
    let mut i = start_idx;
    while i < bytes.len() {
        let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if bytes[i].to_ascii_lowercase() == lower && prev_ok {
            let mut j = i + 1;
            let sep_start = j;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && (bytes[j] == b':' || bytes[j] == b'=') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
            }
            if j > sep_start {
                let start = j;
                if j < bytes.len() && bytes[j] == b'-' {
                    j += 1;
                }
                let mut digits = 0usize;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                    digits += 1;
                }
                if digits > 0 && j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1].is_ascii_digit() {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                }
                if digits > 0
                    && (j >= bytes.len() || !(bytes[j].is_ascii_digit() || bytes[j] == b'.'))
                    && let Ok(val) = s[start..j].parse::<f64>()
                    && val.is_finite()
                {
                    return Some((val, i, j));
                }
            }
        }
        i += 1;
    }
    None
}

fn parse_labeled_coords(s: &str) -> Option<[f64; 3]> {
    let mut x_search = 0usize;
    while let Some((x, x_idx, x_end)) = parse_axis_after_from(s, x_search, 'x') {
        let after_x = &s[x_end..];
        if let Some((y, y_idx, y_rel_end)) = parse_axis_after_from(after_x, 0, 'y') {
            let sep1 = &after_x[..y_idx];
            if !sep1.is_empty() && sep1.bytes().all(|b| b.is_ascii_whitespace() || matches!(b, b',' | b';' | b'/' | b'|')) {
                let after_y = &after_x[y_rel_end..];
                if let Some((z, z_idx, _)) = parse_axis_after_from(after_y, 0, 'z') {
                    let sep2 = &after_y[..z_idx];
                    if !sep2.is_empty() && sep2.bytes().all(|b| b.is_ascii_whitespace() || matches!(b, b',' | b';' | b'/' | b'|')) {
                        return Some([x, y, z]);
                    }
                }
            }
        }
        x_search = x_idx + 1;
    }
    None
}

pub fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn nearest_dist_sq_on_polyline(points: &[[f64; 3]], pos: [f64; 3]) -> f64 {
    if points.is_empty() {
        return f64::INFINITY;
    }
    if points.len() == 1 {
        return dist_sq(points[0], pos);
    }
    let mut best = f64::INFINITY;
    for w in points.windows(2) {
        let a = w[0];
        let b = w[1];
        let abx = b[0] - a[0];
        let aby = b[1] - a[1];
        let abz = b[2] - a[2];
        let len_sq = abx * abx + aby * aby + abz * abz;
        let p = if len_sq < 1e-9 {
            a
        } else {
            let t = (((pos[0] - a[0]) * abx + (pos[1] - a[1]) * aby + (pos[2] - a[2]) * abz)
                / len_sq)
                .clamp(0.0, 1.0);
            [a[0] + abx * t, a[1] + aby * t, a[2] + abz * t]
        };
        best = best.min(dist_sq(p, pos));
    }
    best
}

fn remaining_path_distance(points: &[[f64; 3]], player: [f64; 3]) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    if points.len() == 1 {
        return dist_sq(player, points[0]).sqrt();
    }
    let mut best_d_sq = f64::INFINITY;
    let mut best_next = 1;
    let mut best_proj = points[0];
    for (i, w) in points.windows(2).enumerate() {
        let a = w[0];
        let b = w[1];
        let abx = b[0] - a[0];
        let aby = b[1] - a[1];
        let abz = b[2] - a[2];
        let len_sq = abx * abx + aby * aby + abz * abz;
        let p = if len_sq < 1e-9 {
            a
        } else {
            let t = (((player[0] - a[0]) * abx
                + (player[1] - a[1]) * aby
                + (player[2] - a[2]) * abz)
                / len_sq)
                .clamp(0.0, 1.0);
            [a[0] + abx * t, a[1] + aby * t, a[2] + abz * t]
        };
        let d = dist_sq(p, player);
        if d < best_d_sq {
            best_d_sq = d;
            best_next = i + 1;
            best_proj = p;
        }
    }
    let mut total = dist_sq(best_proj, points[best_next]).sqrt();
    for w in points[best_next..].windows(2) {
        total += dist_sq(w[0], w[1]).sqrt();
    }
    total
}

#[derive(Debug, Default)]
pub struct NavigationState {
    pub loaded_graph_name: Option<&'static str>,
    pub graph: Option<Graph>,
    pub target: Option<[f64; 3]>,
    pub target_label: String,
    pub path: Vec<[f64; 3]>,
    pub total_distance: f64,
    pub progress_text: Option<String>,
    pub queue: Vec<(String, [f64; 3])>,
    pub history: Vec<(String, [f64; 3])>,
    pub last_chat_ms: u64,
    tick: u64,
}

impl NavigationState {
    pub fn reset_world(&mut self) {
        self.loaded_graph_name = None;
        self.graph = None;
        self.stop();
    }

    pub fn stop(&mut self) {
        self.target = None;
        self.target_label.clear();
        self.path.clear();
        self.total_distance = 0.0;
        self.progress_text = None;
        self.queue.clear();
        self.history.clear();
    }

    pub fn start_to(&mut self, pos: [f64; 3], label: String, player_pos: [f64; 3]) {
        self.target = Some(pos);
        self.target_label = label;
        self.total_distance = 0.0;
        self.recompute_path(player_pos);
    }

    pub fn start_queue(&mut self, items: Vec<(String, [f64; 3])>, player_pos: [f64; 3]) -> usize {
        let count = items.len();
        self.history.clear();
        self.queue = items;
        if let Some((label, pos)) = self.queue.first().cloned() {
            self.queue.remove(0);
            self.start_to(pos, label, player_pos);
        }
        count
    }

    pub fn skip(&mut self, player_pos: [f64; 3]) -> Option<String> {
        if let Some(prev_pos) = self.target {
            self.history.push((self.target_label.clone(), prev_pos));
        }
        if let Some((label, pos)) = self.queue.first().cloned() {
            self.queue.remove(0);
            self.start_to(pos, label.clone(), player_pos);
            Some(label)
        } else {
            self.stop();
            None
        }
    }

    pub fn undo(&mut self, player_pos: [f64; 3]) -> Option<String> {
        let (label, pos) = self.history.pop()?;
        if let Some(cur_pos) = self.target {
            self.queue.insert(0, (self.target_label.clone(), cur_pos));
        }
        self.start_to(pos, label.clone(), player_pos);
        Some(label)
    }

    pub fn recompute_path(&mut self, player_pos: [f64; 3]) {
        let Some(target) = self.target else {
            self.path.clear();
            return;
        };
        let mut pts = Vec::new();
        if let Some(graph) = &self.graph
            && let (Some(s), Some(g)) = (graph.nearest_node(player_pos), graph.nearest_node(target))
            && let Some((node_path, _)) = graph.shortest_path(s, g)
        {
            pts.extend(node_path.into_iter().map(|i| graph.nodes[i].pos));
        }
        pts.push(target);
        self.path = pts;
    }

    pub fn on_tick(&mut self, player_pos: [f64; 3]) -> Option<String> {
        let target = self.target?;
        if dist_sq(player_pos, target) < TARGET_REACHED_DIST_SQ {
            let reached = self.target_label.clone();
            self.history.push((reached.clone(), target));
            if let Some((next_label, next_pos)) = self.queue.first().cloned() {
                self.queue.remove(0);
                self.start_to(next_pos, next_label, player_pos);
            } else {
                self.stop();
            }
            return Some(reached);
        }

        self.tick = self.tick.wrapping_add(1);
        if self.tick.is_multiple_of(10)
            && nearest_dist_sq_on_polyline(&self.path, player_pos) > ON_PATH_MAX_DIST_SQ
        {
            self.recompute_path(player_pos);
        }

        let rem = remaining_path_distance(&self.path, player_pos);
        if self.total_distance == 0.0 || rem > self.total_distance {
            self.total_distance = rem.max(0.1);
        }
        let pct = ((1.0 - rem / self.total_distance) * 100.0).clamp(0.0, 100.0);
        let queue_suffix = if self.queue.is_empty() {
            String::new()
        } else {
            format!(" (+{} left)", self.queue.len())
        };
        self.progress_text = Some(format!(
            "Navigating to {} [{rem:.1}m] ({pct:.1}%){queue_suffix}",
            self.target_label
        ));
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::json::parse_json;

    #[test]
    fn parses_graph_and_finds_shortest_path_and_multi_route() {
        let raw = r#"{
            "1": {"Position": "0:64:0", "Name": "Start", "Neighbours": {"2": 10, "3": 100}},
            "2": {"Position": "10:64:0", "Name": "Mid", "Tags": ["fairy_soul"], "Neighbours": {"1": 10, "3": 10}},
            "3": {"Position": "20:64:0", "Name": "§aGoal", "Tags": ["fairy_soul"], "Neighbours": {"2": 10}}
        }"#;
        let json = parse_json(raw).expect("valid graph json");
        let g = Graph::from_json(&json).expect("graph built");
        assert_eq!(g.nodes.len(), 3);
        let (path, cost) = g.shortest_path(0, 2).expect("path exists");
        assert_eq!(path.len(), 3);
        assert!((cost - 20.0).abs() < 1e-6);
        assert_eq!(g.search_nodes("goal").len(), 1);
        assert_eq!(g.nodes_with_tag("FAIRY_SOUL").len(), 2);

        let route = g.route_multi([0.0, 64.0, 0.0], &[2, 1]);
        assert_eq!(route, vec![1, 2]);
    }

    #[test]
    fn parses_coordinate_variants_and_maps_islands() {
        assert_eq!(parse_coords("10 64 -20"), Some([10.0, 64.0, -20.0]));
        assert_eq!(parse_coords("10, 64, -20"), Some([10.0, 64.0, -20.0]));
        assert_eq!(
            parse_coords("x: 12.5, y: 70, z: -3"),
            Some([12.5, 70.0, -3.0])
        );
        assert_eq!(
            parse_coords("[MVP+] Alice: 100 65 200"),
            Some([100.0, 65.0, 200.0])
        );
        assert_eq!(
            parse_coords("[18:14] [469] [MVP+] Alice: 100 65 -200 vanguard"),
            Some([100.0, 65.0, -200.0])
        );
        assert_eq!(
            parse_coords("Party > [VIP] Bob: x: -87.5, y: 78, z: -127.5 shop safe"),
            Some([-87.5, 78.0, -127.5])
        );
        assert_eq!(
            parse_coords("Party > Alice: x cannon x: -143, y: 76, z: -125"),
            Some([-143.0, 76.0, -125.0])
        );
        assert_eq!(
            parse_coords("Party > Alice: x10 x: 10, y: 64, z: -20"),
            Some([10.0, 64.0, -20.0])
        );
        assert_eq!(parse_coords("box 1 y 2 z 3"), None);
        assert_eq!(parse_coords("auction house"), None);

        assert_eq!(island_graph_name(Island::Hub, &[]), Some("HUB"));
        assert_eq!(
            island_graph_name(Island::DwarvenMines, &["⏣ Glacite Tunnels".into()]),
            Some("GLACITE_TUNNELS")
        );
        assert_eq!(island_graph_name(Island::Dungeon, &[]), None);
    }
}
