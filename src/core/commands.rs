//! Client-side `/feet` command parser.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeetCommand {
    OpenGui,
    OpenHudEditor,
    Status,
    Prices,
    ToggleModule(String),
    PcmdStatus,
    PcmdRun(Option<u64>),
    PcmdDrop(u64),
    PcmdClear,
    PcmdBlacklistList,
    PcmdBlacklistAdd(String),
    PcmdBlacklistRemove(String),
    CorpseResetSession,
    CorpseResetAllTime,
    OpenDyePreview,
    TimecharmStatus,
    TimecharmReset,
    RoutesReload,
    EnigmaMark,
    EnigmaReset,
    KuudraReload,
    KuudraPb(Option<String>),
    KuudraChestsShow,
    KuudraChestsSet(u32),
    KuudraChestsReset,
    KuudraProfitReset { lifetime: bool },
    KuudraShitterAdd { name: String, reason: String },
    KuudraShitterRemove(String),
    KuudraShitterList,
    NavOpen,
    NavStop,
    NavSkip,
    NavUndo,
    NavReload,
    NavAll(String),
    NavClipboard { optimized: bool },
    NavQuery(String),
    Help,
}

pub fn parse_command_line(line: &str) -> Option<FeetCommand> {
    let trimmed = line.trim();
    if trimmed.eq_ignore_ascii_case("feet") {
        return Some(FeetCommand::OpenGui);
    }
    if trimmed.eq_ignore_ascii_case("fnav") || trimmed.eq_ignore_ascii_case("feetnav") {
        return Some(FeetCommand::NavOpen);
    }
    let (head, rest) = trimmed.split_once(char::is_whitespace)?;
    if head.eq_ignore_ascii_case("fnav") || head.eq_ignore_ascii_case("feetnav") {
        return Some(parse_nav(rest.trim()));
    }
    if !head.eq_ignore_ascii_case("feet") {
        return None;
    }
    let args: Vec<&str> = rest.split_whitespace().collect();
    let Some(&first) = args.first() else {
        return Some(FeetCommand::OpenGui);
    };
    match first.to_ascii_lowercase().as_str() {
        "gui" => Some(FeetCommand::OpenGui),
        "hud" => Some(FeetCommand::OpenHudEditor),
        "status" => Some(FeetCommand::Status),
        "prices" => Some(FeetCommand::Prices),
        "toggle" => match args.get(1) {
            Some(id) => Some(FeetCommand::ToggleModule(id.to_ascii_lowercase())),
            None => Some(FeetCommand::Help),
        },
        "pcmd" => parse_pcmd(&args[1..]),
        "corpse" => parse_corpse(&args[1..]),
        "dye" => Some(FeetCommand::OpenDyePreview),
        "timecharm" => {
            if args.get(1).is_some_and(|s| s.eq_ignore_ascii_case("reset")) {
                Some(FeetCommand::TimecharmReset)
            } else {
                Some(FeetCommand::TimecharmStatus)
            }
        }
        "routes" => {
            if args.get(1).is_some_and(|s| s.eq_ignore_ascii_case("reload")) {
                Some(FeetCommand::RoutesReload)
            } else {
                Some(FeetCommand::Help)
            }
        }
        "enigma" => match args.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("mark") => Some(FeetCommand::EnigmaMark),
            Some("reset") => Some(FeetCommand::EnigmaReset),
            _ => Some(FeetCommand::Help),
        },
        "kuudra" => parse_kuudra(&args[1..]),
        _ => Some(FeetCommand::Help),
    }
}

fn parse_nav(rest: &str) -> FeetCommand {
    if rest.is_empty() {
        return FeetCommand::NavOpen;
    }
    let (first, tail) = match rest.split_once(char::is_whitespace) {
        Some((f, t)) => (f, t.trim()),
        None => (rest, ""),
    };
    match first.to_ascii_lowercase().as_str() {
        "stop" if tail.is_empty() => FeetCommand::NavStop,
        "skip" if tail.is_empty() => FeetCommand::NavSkip,
        "undo" if tail.is_empty() => FeetCommand::NavUndo,
        "reload" if tail.is_empty() => FeetCommand::NavReload,
        "clipboard" => {
            if tail.eq_ignore_ascii_case("ordered") {
                FeetCommand::NavClipboard { optimized: false }
            } else {
                FeetCommand::NavClipboard { optimized: true }
            }
        }
        "all" if !tail.is_empty() => FeetCommand::NavAll(tail.to_owned()),
        _ => FeetCommand::NavQuery(rest.to_owned()),
    }
}

fn parse_pcmd(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::PcmdStatus);
    };
    match sub.to_ascii_lowercase().as_str() {
        "run" => match args.get(1) {
            None => Some(FeetCommand::PcmdRun(None)),
            Some(id_str) => match id_str.parse::<u64>() {
                Ok(id) => Some(FeetCommand::PcmdRun(Some(id))),
                Err(_) => Some(FeetCommand::Help),
            },
        },
        "drop" => args
            .get(1)
            .and_then(|s| s.parse::<u64>().ok())
            .map(FeetCommand::PcmdDrop)
            .or(Some(FeetCommand::Help)),
        "clear" => Some(FeetCommand::PcmdClear),
        "bl" => match args.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("list") | None => Some(FeetCommand::PcmdBlacklistList),
            Some("add") => args
                .get(2)
                .map(|n| FeetCommand::PcmdBlacklistAdd((*n).to_owned()))
                .or(Some(FeetCommand::Help)),
            Some("remove") => args
                .get(2)
                .map(|n| FeetCommand::PcmdBlacklistRemove((*n).to_owned()))
                .or(Some(FeetCommand::Help)),
            _ => Some(FeetCommand::Help),
        },
        _ => Some(FeetCommand::Help),
    }
}

fn parse_corpse(args: &[&str]) -> Option<FeetCommand> {
    if args.len() >= 2 && args[0].eq_ignore_ascii_case("reset") {
        if args[1].eq_ignore_ascii_case("session") {
            return Some(FeetCommand::CorpseResetSession);
        }
        if args[1].eq_ignore_ascii_case("alltime") {
            return Some(FeetCommand::CorpseResetAllTime);
        }
    }
    Some(FeetCommand::Help)
}

fn parse_kuudra(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::Help);
    };
    match sub.to_ascii_lowercase().as_str() {
        "reload" => Some(FeetCommand::KuudraReload),
        "pb" => Some(FeetCommand::KuudraPb(args.get(1).map(|s| (*s).to_owned()))),
        "chests" => match args.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
            None => Some(FeetCommand::KuudraChestsShow),
            Some("reset") => Some(FeetCommand::KuudraChestsReset),
            Some("set") => args
                .get(2)
                .and_then(|s| s.parse::<u32>().ok())
                .map(FeetCommand::KuudraChestsSet)
                .or(Some(FeetCommand::Help)),
            _ => Some(FeetCommand::Help),
        },
        "profit" => {
            if args.len() >= 3 && args[1].eq_ignore_ascii_case("reset") {
                if args[2].eq_ignore_ascii_case("lifetime") {
                    return Some(FeetCommand::KuudraProfitReset { lifetime: true });
                }
                if args[2].eq_ignore_ascii_case("session") {
                    return Some(FeetCommand::KuudraProfitReset { lifetime: false });
                }
            }
            Some(FeetCommand::Help)
        }
        "shitter" => match args.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("list") | None => Some(FeetCommand::KuudraShitterList),
            Some("remove") => args
                .get(2)
                .map(|n| FeetCommand::KuudraShitterRemove((*n).to_owned()))
                .or(Some(FeetCommand::Help)),
            Some("add") => args
                .get(2)
                .map(|n| FeetCommand::KuudraShitterAdd {
                    name: (*n).to_owned(),
                    reason: args[3..].join(" "),
                })
                .or(Some(FeetCommand::Help)),
            _ => Some(FeetCommand::Help),
        },
        _ => Some(FeetCommand::Help),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_feet_subcommands() {
        assert_eq!(parse_command_line("feet"), Some(FeetCommand::OpenGui));
        assert_eq!(parse_command_line("  FEET gui "), Some(FeetCommand::OpenGui));
        assert_eq!(parse_command_line("feet hud"), Some(FeetCommand::OpenHudEditor));
        assert_eq!(parse_command_line("feet status"), Some(FeetCommand::Status));
        assert_eq!(parse_command_line("feet prices"), Some(FeetCommand::Prices));
        assert_eq!(
            parse_command_line("feet toggle Click_GUI"),
            Some(FeetCommand::ToggleModule("click_gui".into()))
        );
        assert_eq!(parse_command_line("feet toggle   "), Some(FeetCommand::Help));
        assert_eq!(parse_command_line("feet pcmd"), Some(FeetCommand::PcmdStatus));
        assert_eq!(parse_command_line("feet pcmd run"), Some(FeetCommand::PcmdRun(None)));
        assert_eq!(
            parse_command_line("feet pcmd run 42"),
            Some(FeetCommand::PcmdRun(Some(42)))
        );
        assert_eq!(
            parse_command_line("feet pcmd drop 7"),
            Some(FeetCommand::PcmdDrop(7))
        );
        assert_eq!(parse_command_line("feet pcmd clear"), Some(FeetCommand::PcmdClear));
        assert_eq!(
            parse_command_line("feet pcmd bl list"),
            Some(FeetCommand::PcmdBlacklistList)
        );
        assert_eq!(
            parse_command_line("feet pcmd bl add Bob"),
            Some(FeetCommand::PcmdBlacklistAdd("Bob".into()))
        );
        assert_eq!(
            parse_command_line("feet pcmd bl remove Bob"),
            Some(FeetCommand::PcmdBlacklistRemove("Bob".into()))
        );
        assert_eq!(
            parse_command_line("feet corpse reset session"),
            Some(FeetCommand::CorpseResetSession)
        );
        assert_eq!(
            parse_command_line("feet corpse reset alltime"),
            Some(FeetCommand::CorpseResetAllTime)
        );
        assert_eq!(parse_command_line("feet help"), Some(FeetCommand::Help));
        assert_eq!(parse_command_line("feet bogus"), Some(FeetCommand::Help));
        assert_eq!(parse_command_line("feetfoo"), None);
        assert_eq!(parse_command_line("help"), None);
    }
}
