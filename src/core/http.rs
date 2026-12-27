//! Bounded, deduplicated HTTP request queue for Horizon's async `http_get` API.

use std::collections::{HashMap, VecDeque};

/// Keep at most 6 concurrent requests (safely under Horizon's `MAX_PENDING_HTTP = 8`).
pub const MAX_IN_FLIGHT: usize = 6;
const MAX_QUEUED: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum HttpPurpose {
    LowestBins,
    BazaarBulk,
    ItemsBulk,
    CoflnetBin { item_id: String },
    CoflnetBazaar { item_id: String },
    CoflnetPet { key: String },
    SkyHanniRepo { path: String },
    DyeList,
    Custom { tag: String },
}

#[derive(Debug, Clone)]
struct QueuedRequest {
    url: String,
    purpose: HttpPurpose,
}

#[derive(Debug, Clone)]
struct InFlightRequest {
    url: String,
    purpose: HttpPurpose,
}

#[derive(Debug, Default)]
pub struct HttpQueue {
    next_token: u64,
    pending: VecDeque<QueuedRequest>,
    in_flight: HashMap<u64, InFlightRequest>,
}

impl HttpQueue {
    pub fn enqueue(&mut self, url: impl Into<String>, purpose: HttpPurpose) -> bool {
        let url = url.into();
        if url.is_empty() || self.pending.len() >= MAX_QUEUED {
            return false;
        }
        if self.pending.iter().any(|r| r.url == url)
            || self.in_flight.values().any(|r| r.url == url)
        {
            return false;
        }
        self.pending.push_back(QueuedRequest { url, purpose });
        true
    }

    pub fn take_ready_to_send(&mut self, out: &mut Vec<(u64, String)>) {
        out.clear();
        while self.in_flight.len() < MAX_IN_FLIGHT {
            let Some(req) = self.pending.pop_front() else {
                break;
            };
            self.next_token = self.next_token.wrapping_add(1).max(1);
            let token = self.next_token;
            self.in_flight.insert(
                token,
                InFlightRequest {
                    url: req.url.clone(),
                    purpose: req.purpose,
                },
            );
            out.push((token, req.url));
        }
    }

    pub fn on_send_refused(&mut self, token: u64) {
        self.in_flight.remove(&token);
    }

    pub fn on_response(&mut self, token: u64) -> Option<HttpPurpose> {
        self.in_flight.remove(&token).map(|r| r.purpose)
    }

    pub fn clear_in_flight(&mut self) {
        self.in_flight.clear();
    }

    pub fn in_flight_count(&self) -> usize {
        self.in_flight.len()
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_caps_in_flight_and_completes_tokens() {
        let mut q = HttpQueue::default();
        assert!(q.enqueue("https://example.com/a", HttpPurpose::LowestBins));
        assert!(!q.enqueue("https://example.com/a", HttpPurpose::LowestBins));

        for i in 0..8 {
            q.enqueue(
                format!("https://example.com/{i}"),
                HttpPurpose::Custom {
                    tag: i.to_string(),
                },
            );
        }
        assert_eq!(q.pending_count(), 9);

        let mut ready = Vec::new();
        q.take_ready_to_send(&mut ready);
        assert_eq!(ready.len(), MAX_IN_FLIGHT);
        assert_eq!(q.in_flight_count(), MAX_IN_FLIGHT);
        assert_eq!(q.pending_count(), 3);

        // Dedup still applies to in-flight URLs.
        assert!(!q.enqueue("https://example.com/a", HttpPurpose::LowestBins));

        // Refuse one and complete another.
        q.on_send_refused(ready[0].0);
        assert_eq!(q.on_response(ready[1].0), Some(HttpPurpose::Custom { tag: "0".into() }));
        assert_eq!(q.in_flight_count(), MAX_IN_FLIGHT - 2);

        q.take_ready_to_send(&mut ready);
        assert_eq!(ready.len(), 2);
        assert_eq!(q.in_flight_count(), MAX_IN_FLIGHT);
        assert_eq!(q.pending_count(), 1);
    }
}
