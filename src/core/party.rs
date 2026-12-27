//! Hypixel party tracking ported from `PartyUtils.kt` (zero regex dependencies).

use crate::core::text::clean_hypixel_text;

const QUEUED_DUNGEON: &str = "Party Finder > Your party has been queued in the dungeon finder!";
const QUEUED_PARTY: &str = "Party Finder > Your party has been queued in the party finder!";

const DISBAND_EXACT: &[&str] = &[
    "The party was disbanded because all invites expired and the party was empty.",
    "The party was disbanded because the party leader disconnected.",
    "You left the party.",
    "You are not currently in a party.",
];

fn is_valid_username(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Strip an optional `[RANK]` prefix + space and return a validated Minecraft username.
fn parse_ranked_name(s: &str) -> Option<&str> {
    let trimmed = s.trim();
    let rest = if let Some(after_open) = trimmed.strip_prefix('[') {
        let close = after_open.find(']')?;
        after_open[close + 1..].trim_start()
    } else {
        trimmed
    };
    is_valid_username(rest).then_some(rest)
}

#[derive(Debug, Clone, Default)]
pub struct PartyState {
    pub members: Vec<String>,
    pub leader: Option<String>,
    pub in_party: bool,
    pub last_leave_ms: u64,
}

impl PartyState {
    pub fn reset(&mut self) {
        self.members.clear();
        self.leader = None;
        self.in_party = false;
        self.last_leave_ms = 0;
    }

    /// Process a received chat message and return `true` if party state changed.
    pub fn on_chat_message(&mut self, raw_message: &str, self_name: Option<&str>, now_ms: u64) -> bool {
        let msg = clean_hypixel_text(raw_message);
        if msg.is_empty() {
            return false;
        }

        if let Some(rest) = msg.strip_suffix(" joined the party.")
            && let Some(name) = parse_ranked_name(rest)
        {
            self.add_member(name);
            return true;
        }

        if let Some(rest) = msg.strip_prefix("You have joined ") {
            let trimmed = rest
                .strip_suffix("'s party!")
                .or_else(|| rest.strip_suffix("' party!"));
            if let Some(name_part) = trimmed
                && let Some(leader) = parse_ranked_name(name_part)
            {
                self.add_member(leader);
                self.leader = Some(leader.to_owned());
                if let Some(self_n) = self_name {
                    self.add_member(self_n);
                }
                return true;
            }
        }

        if let Some(rest) = msg.strip_suffix(" has left the party.")
            && let Some(name) = parse_ranked_name(rest)
        {
            return self.remove_member(name, now_ms);
        }

        if let Some(rest) = msg.strip_suffix(" has been removed from the party.")
            && let Some(name) = parse_ranked_name(rest)
        {
            return self.remove_member(name, now_ms);
        }

        if let Some(rest) = msg
            .strip_prefix("Kicked ")
            .and_then(|s| s.strip_suffix(" because they were offline."))
            && let Some(name) = parse_ranked_name(rest)
        {
            return self.remove_member(name, now_ms);
        }

        if let Some(rest) = msg.strip_suffix(" was removed from your party because they disconnected.")
            && let Some(name) = parse_ranked_name(rest)
        {
            return self.remove_member(name, now_ms);
        }

        if let Some(rest) = msg.strip_prefix("The party was transferred to ") {
            if let Some((to_part, from_part)) = rest.split_once(" because ")
                && let Some(from_part) = from_part.strip_suffix(" left")
                && let (Some(to_name), Some(from_name)) =
                    (parse_ranked_name(to_part), parse_ranked_name(from_part))
            {
                self.add_member(to_name);
                self.leader = Some(to_name.to_owned());
                self.remove_member(from_name, now_ms);
                return true;
            }
            if let Some((to_part, from_part)) = rest.split_once(" by ")
                && let (Some(to_name), Some(from_name)) =
                    (parse_ranked_name(to_part), parse_ranked_name(from_part))
            {
                self.add_member(to_name);
                self.add_member(from_name);
                self.leader = Some(to_name.to_owned());
                return true;
            }
        }

        if let Some(rest) = msg
            .strip_prefix("The party leader, ")
            .and_then(|s| s.strip_suffix(" has disconnected, they have 5 minutes to rejoin before the party is disbanded."))
            && let Some(name) = parse_ranked_name(rest)
        {
            self.leader = Some(name.to_owned());
            return true;
        }

        if let Some(rest) = msg
            .strip_prefix("The party leader ")
            .and_then(|s| s.strip_suffix(" has rejoined."))
            && let Some(name) = parse_ranked_name(rest)
        {
            self.leader = Some(name.to_owned());
            return true;
        }

        if let Some(rest) = msg.strip_prefix("Party > ")
            && let Some((sender_raw, _body)) = rest.split_once(": ")
        {
            let sender_clean = sender_raw
                .trim_end()
                .trim_end_matches(['\u{1317}', '\u{2692}'])
                .trim_end();
            if let Some(name) = parse_ranked_name(sender_clean) {
                self.add_member(name);
                return true;
            }
        }

        if let Some((inviter_raw, rest)) = msg.split_once(" invited ")
            && rest.ends_with(" to the party! They have 60 seconds to accept.")
            && let Some(inviter) = parse_ranked_name(inviter_raw)
        {
            self.add_member(inviter);
            if self.leader.is_none() {
                self.leader = Some(inviter.to_owned());
            }
            return true;
        }

        if let Some((who, rest)) = msg.split_once(" entered ")
            && (rest.starts_with("The Catacombs")
                || rest.starts_with("MM The Catacombs")
                || rest.starts_with("Kuudra's Hollow")
                || rest.starts_with("MM Kuudra's Hollow"))
        {
            let candidate = who.split_whitespace().last().unwrap_or(who);
            if is_valid_username(candidate) {
                self.leader = Some(candidate.to_owned());
                return true;
            }
        }

        if msg == QUEUED_DUNGEON || msg == QUEUED_PARTY {
            if let Some(self_n) = self_name {
                self.add_member(self_n);
                if self.leader.is_none() {
                    self.leader = Some(self_n.to_owned());
                }
                return true;
            }
            return false;
        }

        if DISBAND_EXACT.contains(&msg.as_str())
            || msg
                .strip_suffix(" has disbanded the party!")
                .and_then(parse_ranked_name)
                .is_some()
            || msg
                .strip_prefix("You have been kicked from the party by ")
                .and_then(parse_ranked_name)
                .is_some()
        {
            self.disband(now_ms);
            return true;
        }

        if let Some(rest) = msg
            .strip_prefix("Party Leader: ")
            .map(|list| ("Leader", list))
            .or_else(|| msg.strip_prefix("Party Moderators: ").map(|list| ("Moderators", list)))
            .or_else(|| msg.strip_prefix("Party Members: ").map(|list| ("Members", list)))
        {
            let (kind, list) = rest;
            let mut any = false;
            for segment in list.split('●') {
                if let Some(member) = parse_ranked_name(segment) {
                    self.add_member(member);
                    if kind == "Leader" {
                        self.leader = Some(member.to_owned());
                    }
                    any = true;
                }
            }
            return any;
        }

        if let Some(list) = msg.strip_prefix("You'll be partying with: ") {
            let mut any = false;
            for segment in list.split(", ") {
                if let Some(member) = parse_ranked_name(segment) {
                    self.add_member(member);
                    any = true;
                }
            }
            return any;
        }

        if let Some(rest) = msg.strip_prefix("Party Finder > ") {
            if let Some((who, tail)) = rest.split_once(" joined the dungeon group! (")
                && tail.ends_with(')')
                && is_valid_username(who)
            {
                self.add_member(who);
                return true;
            }
            if let Some((who, tail)) = rest.split_once(" joined the group! (Combat Level ")
                && tail.strip_suffix(')').is_some_and(|lvl| !lvl.is_empty() && lvl.bytes().all(|b| b.is_ascii_digit()))
                && let Some(name) = parse_ranked_name(who)
            {
                self.add_member(name);
                return true;
            }
        }

        false
    }

    #[allow(dead_code)]
    pub fn is_leader(&self, self_name: Option<&str>) -> bool {
        match (self.leader.as_deref(), self_name) {
            (Some(leader), Some(me)) => leader.eq_ignore_ascii_case(me),
            _ => false,
        }
    }

    #[allow(dead_code)]
    pub fn find_member<'a>(&'a self, partial: &'a str) -> &'a str {
        let lower = partial.to_ascii_lowercase();
        self.members
            .iter()
            .find(|m| m.to_ascii_lowercase().starts_with(&lower))
            .map(String::as_str)
            .unwrap_or(partial)
    }

    fn add_member(&mut self, name: &str) {
        self.in_party = true;
        if !self.members.iter().any(|m| m.eq_ignore_ascii_case(name)) {
            self.members.push(name.to_owned());
        }
    }

    fn remove_member(&mut self, name: &str, now_ms: u64) -> bool {
        let before = self.members.len();
        self.members.retain(|m| !m.eq_ignore_ascii_case(name));
        if self.members.len() == before {
            return false;
        }
        self.last_leave_ms = now_ms;
        if self.members.is_empty() {
            self.disband(now_ms);
        }
        true
    }

    fn disband(&mut self, now_ms: u64) {
        self.last_leave_ms = now_ms;
        self.members.clear();
        self.leader = None;
        self.in_party = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_join_leave_transfer_and_disband() {
        let mut p = PartyState::default();
        assert!(p.on_chat_message("§eYou have joined §b[MVP++] Alice§e's party!", Some("Me"), 100));
        assert!(p.in_party);
        assert_eq!(p.leader.as_deref(), Some("Alice"));
        assert_eq!(p.members, vec!["Alice", "Me"]);
        assert!(!p.is_leader(Some("me")));

        assert!(p.on_chat_message("[VIP] Bob joined the party.", Some("Me"), 200));
        assert_eq!(p.find_member("bo"), "Bob");

        assert!(p.on_chat_message("The party was transferred to [VIP] Bob by [MVP++] Alice", Some("Me"), 300));
        assert_eq!(p.leader.as_deref(), Some("Bob"));

        assert!(p.on_chat_message("The party was transferred to Me because Bob left", Some("Me"), 400));
        assert!(p.is_leader(Some("ME")));
        assert_eq!(p.members, vec!["Alice", "Me"]);

        assert!(p.on_chat_message("Alice has left the party.", Some("Me"), 500));
        assert!(p.in_party);
        assert!(p.on_chat_message("Me has left the party.", Some("Me"), 600));
        assert!(!p.in_party);
        assert!(p.leader.is_none());
        assert_eq!(p.last_leave_ms, 600);
    }

    #[test]
    fn handles_party_chat_lists_pf_and_disband_messages() {
        let mut p = PartyState::default();
        assert!(p.on_chat_message("Party > [MVP+] Carol \u{1317}: !pt", Some("Me"), 10));
        assert!(p.on_chat_message("Party Leader: [MVP++] Dave ●", Some("Me"), 20));
        assert!(p.on_chat_message("Party Members: [VIP] Eve ● Frank ●", Some("Me"), 30));
        assert!(p.on_chat_message("You'll be partying with: Grace, [MVP] Hank", Some("Me"), 40));
        assert!(p.on_chat_message(
            "Party Finder > Ivy joined the dungeon group! (Mage Level 38)",
            Some("Me"),
            50
        ));
        assert!(p.on_chat_message(
            "Party Finder > [MVP+] Jack joined the group! (Combat Level 60)",
            Some("Me"),
            60
        ));
        assert_eq!(p.leader.as_deref(), Some("Dave"));
        assert!(p.members.contains(&"Carol".to_owned()));
        assert!(p.members.contains(&"Hank".to_owned()));
        assert!(p.members.contains(&"Ivy".to_owned()));
        assert!(p.members.contains(&"Jack".to_owned()));

        assert!(p.on_chat_message("You have been kicked from the party by [MVP++] Dave", Some("Me"), 70));
        assert!(!p.in_party);
        assert!(p.members.is_empty());

        assert!(p.on_chat_message(QUEUED_DUNGEON, Some("Me"), 80));
        assert!(p.is_leader(Some("Me")));
        assert!(p.on_chat_message("Dave entered MM The Catacombs, Floor VII!", Some("Me"), 90));
        assert_eq!(p.leader.as_deref(), Some("Dave"));

        assert!(p.on_chat_message("[MVP++] Dave has disbanded the party!", Some("Me"), 100));
        assert!(!p.in_party);
    }
}
