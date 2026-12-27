//! Shared SkyHanni-REPO JSON loader with in-memory + `ConfigFiles` disk cache.

use crate::core::http::{HttpPurpose, HttpQueue};
use crate::core::json::{JsonValue, parse_json};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{HashMap, HashSet};

pub const SKYHANNI_REPO_BASE: &str =
    "https://raw.githubusercontent.com/hannibal002/SkyHanni-REPO/main/constants/";
const MAX_REPO_BYTES: usize = 1024 * 1024;

pub fn repo_url(path: &str) -> String {
    format!("{SKYHANNI_REPO_BASE}{path}.json")
}

pub fn sanitize_cache_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len() + 16);
    out.push_str("feet/repo/");
    for ch in path.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    out.push_str(".json");
    out
}

/// Parse SkyHanni-REPO `"x:y:z"` coordinate string into `[f64; 3]`.
pub fn parse_sh_vec(s: &str) -> Option<[f64; 3]> {
    let mut parts = s.trim().split(':');
    let x = parts.next()?.trim().parse::<f64>().ok()?;
    let y = parts.next()?.trim().parse::<f64>().ok()?;
    let z = parts.next()?.trim().parse::<f64>().ok()?;
    if parts.next().is_some() || !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return None;
    }
    Some([x, y, z])
}

#[derive(Debug, Default)]
pub struct RepoStore {
    cache: HashMap<String, JsonValue>,
    requested: HashSet<String>,
    disk_checked: HashSet<String>,
    failed: HashSet<String>,
}

impl RepoStore {
    pub fn get(&self, path: &str) -> Option<&JsonValue> {
        self.cache.get(path)
    }

    #[allow(dead_code)]
    pub fn has_failed(&self, path: &str) -> bool {
        self.failed.contains(path)
    }

    /// Return cached JSON if available, else try loading from disk cache, else enqueue HTTP fetch.
    /// Returns `true` if `self.get(path)` is now populated in memory.
    pub fn ensure_loaded(
        &mut self,
        path: &str,
        files: &dyn ConfigFiles,
        http_queue: &mut HttpQueue,
        force: bool,
    ) -> bool {
        if !force && self.cache.contains_key(path) {
            return true;
        }
        if !force && !self.disk_checked.contains(path) {
            self.disk_checked.insert(path.to_owned());
            if let Ok(cfg_path) = ConfigPath::new(&sanitize_cache_path(path))
                && let Ok(bytes) = files.read(&cfg_path)
                && bytes.len() <= MAX_REPO_BYTES
                && let Ok(text) = std::str::from_utf8(&bytes)
                && let Ok(val) = parse_json(text)
            {
                self.cache.insert(path.to_owned(), val);
                self.failed.remove(path);
                return true;
            }
        }
        if force || !self.requested.contains(path) {
            if force {
                self.failed.remove(path);
                self.requested.remove(path);
            }
            let url = repo_url(path);
            if http_queue.enqueue(
                url,
                HttpPurpose::SkyHanniRepo {
                    path: path.to_owned(),
                },
            ) {
                self.requested.insert(path.to_owned());
            }
        }
        self.cache.contains_key(path)
    }

    pub fn on_http_response(
        &mut self,
        path: &str,
        status: Option<u16>,
        body: Option<&[u8]>,
        files: &dyn ConfigFiles,
    ) -> bool {
        let Some(200) = status else {
            self.failed.insert(path.to_owned());
            return false;
        };
        let Some(bytes) = body else {
            self.failed.insert(path.to_owned());
            return false;
        };
        if bytes.is_empty() || bytes.len() > MAX_REPO_BYTES {
            self.failed.insert(path.to_owned());
            return false;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            self.failed.insert(path.to_owned());
            return false;
        };
        let Ok(val) = parse_json(text) else {
            self.failed.insert(path.to_owned());
            return false;
        };
        if let Ok(cfg_path) = ConfigPath::new(&sanitize_cache_path(path)) {
            let _ = files.write(&cfg_path, bytes);
        }
        self.cache.insert(path.to_owned(), val);
        self.failed.remove(path);
        true
    }

    #[allow(dead_code)]
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.requested.clear();
        self.disk_checked.clear();
        self.failed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skyhanni_vec_strings() {
        assert_eq!(parse_sh_vec("10:-5.5:20"), Some([10.0, -5.5, 20.0]));
        assert_eq!(parse_sh_vec(" 1 : 2 : 3 "), Some([1.0, 2.0, 3.0]));
        assert_eq!(parse_sh_vec("1:2"), None);
        assert_eq!(parse_sh_vec("1:2:3:4"), None);
        assert_eq!(parse_sh_vec("NaN:0:0"), None);
        assert_eq!(parse_sh_vec("a:b:c"), None);
    }

    #[test]
    fn sanitizes_repo_cache_paths() {
        assert_eq!(
            sanitize_cache_path("island_graphs/HUB"),
            "feet/repo/island_graphs_HUB.json"
        );
        assert_eq!(
            sanitize_cache_path("DanceRoomInstructions"),
            "feet/repo/DanceRoomInstructions.json"
        );
        assert_eq!(
            sanitize_cache_path("../evil/path"),
            "feet/repo/___evil_path.json"
        );
    }
}
