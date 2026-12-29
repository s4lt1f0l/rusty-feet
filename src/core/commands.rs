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
    ProtectToggleHeld,
    ProtectToggleId(Option<String>),
    ProtectList,
    ProtectClear,
    KeyShortcutsList,
    KeyShortcutsAdd { key: String, command: String },
    KeyShortcutsRemove(String),
    KeyShortcutsToggle(String),
    KeyShortcutsClear,
    KeyShortcutsReset,
    LoadoutList,
    LoadoutBind { target: String, key: String },
    LoadoutReset,
    PackDisablerOpen,
    PackDisablerWhitelistList,
    PackDisablerWhitelistAdd(Option<String>),
    PackDisablerWhitelistRemove(String),
    PackDisablerReplace {
        target_key: String,
        target_item: String,
        extra: String,
    },
    PackDisablerClear,
    SoundList,
    SoundMute(String),
    SoundVolume { id: String, percent: i32 },
    SoundReplace {
        id: String,
        replacement: String,
        pitch: Option<String>,
    },
    SoundRemove(String),
    SoundLogToggle,
    SoundClear,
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
        "protect" => parse_protect(&args[1..]),
        "ks" | "keyshortcuts" => parse_key_shortcuts(&args[1..]),
        "loadout" => parse_loadout(&args[1..]),
        "pd" | "packdisabler" => parse_pack_disabler(&args[1..]),
        "sound" => parse_sound(&args[1..]),
        _ => Some(FeetCommand::Help),
    }
}

fn parse_sound(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::SoundList);
    };
    match sub.to_ascii_lowercase().as_str() {
        "list" => Some(FeetCommand::SoundList),
        "mute" => args
            .get(1)
            .map(|id| FeetCommand::SoundMute((*id).to_owned()))
            .or(Some(FeetCommand::Help)),
        "vol" | "volume" => match (args.get(1), args.get(2)) {
            (Some(id), Some(pct)) => match pct.parse::<i32>() {
                Ok(percent) => Some(FeetCommand::SoundVolume {
                    id: (*id).to_owned(),
                    percent,
                }),
                Err(_) => Some(FeetCommand::Help),
            },
            _ => Some(FeetCommand::Help),
        },
        "replace" => match (args.get(1), args.get(2)) {
            (Some(id), Some(rep)) => Some(FeetCommand::SoundReplace {
                id: (*id).to_owned(),
                replacement: (*rep).to_owned(),
                pitch: args.get(3).map(|p| (*p).to_owned()),
            }),
            _ => Some(FeetCommand::Help),
        },
        "remove" | "rm" => args
            .get(1)
            .map(|id| FeetCommand::SoundRemove((*id).to_owned()))
            .or(Some(FeetCommand::Help)),
        "log" => Some(FeetCommand::SoundLogToggle),
        "clear" => Some(FeetCommand::SoundClear),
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

fn parse_protect(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::ProtectToggleHeld);
    };
    match sub.to_ascii_lowercase().as_str() {
        "id" => Some(FeetCommand::ProtectToggleId(
            args.get(1).map(|s| (*s).to_owned()),
        )),
        "list" => Some(FeetCommand::ProtectList),
        "clear" => Some(FeetCommand::ProtectClear),
        _ => Some(FeetCommand::Help),
    }
}

fn parse_key_shortcuts(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::KeyShortcutsList);
    };
    match sub.to_ascii_lowercase().as_str() {
        "list" => Some(FeetCommand::KeyShortcutsList),
        "add" => {
            let key = (*args.get(1)?).to_owned();
            if args.len() < 3 {
                return Some(FeetCommand::Help);
            }
            let command = args[2..].join(" ");
            Some(FeetCommand::KeyShortcutsAdd { key, command })
        }
        "remove" => args
            .get(1)
            .map(|k| FeetCommand::KeyShortcutsRemove((*k).to_owned()))
            .or(Some(FeetCommand::Help)),
        "toggle" => args
            .get(1)
            .map(|k| FeetCommand::KeyShortcutsToggle((*k).to_owned()))
            .or(Some(FeetCommand::Help)),
        "clear" => Some(FeetCommand::KeyShortcutsClear),
        "reset" => Some(FeetCommand::KeyShortcutsReset),
        _ => Some(FeetCommand::Help),
    }
}

fn parse_loadout(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::LoadoutList);
    };
    match sub.to_ascii_lowercase().as_str() {
        "list" => Some(FeetCommand::LoadoutList),
        "bind" => {
            let (Some(&target), Some(&key)) = (args.get(1), args.get(2)) else {
                return Some(FeetCommand::Help);
            };
            Some(FeetCommand::LoadoutBind {
                target: target.to_owned(),
                key: key.to_owned(),
            })
        }
        "reset" => Some(FeetCommand::LoadoutReset),
        _ => Some(FeetCommand::Help),
    }
}

fn parse_pack_disabler(args: &[&str]) -> Option<FeetCommand> {
    let Some(&sub) = args.first() else {
        return Some(FeetCommand::PackDisablerOpen);
    };
    match sub.to_ascii_lowercase().as_str() {
        "gui" | "open" | "edit" => Some(FeetCommand::PackDisablerOpen),
        "wl" | "whitelist" => {
            let Some(&act) = args.get(1) else {
                return Some(FeetCommand::PackDisablerWhitelistList);
            };
            match act.to_ascii_lowercase().as_str() {
                "list" => Some(FeetCommand::PackDisablerWhitelistList),
                "add" => Some(FeetCommand::PackDisablerWhitelistAdd(
                    args.get(2).map(|s| (*s).to_owned()),
                )),
                "remove" | "rm" | "del" => args
                    .get(2)
                    .map(|s| FeetCommand::PackDisablerWhitelistRemove((*s).to_owned()))
                    .or(Some(FeetCommand::Help)),
                _ => Some(FeetCommand::PackDisablerWhitelistAdd(Some(act.to_owned()))),
            }
        }
        "replace" | "rep" => {
            let (Some(&target_key), Some(&target_item)) = (args.get(1), args.get(2)) else {
                return Some(FeetCommand::Help);
            };
            let extra = if args.len() > 3 {
                args[3..].join(" ")
            } else {
                String::new()
            };
            Some(FeetCommand::PackDisablerReplace {
                target_key: target_key.to_owned(),
                target_item: target_item.to_owned(),
                extra,
            })
        }
        "clear" => Some(FeetCommand::PackDisablerClear),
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
        assert_eq!(parse_command_line("feet pd"), Some(FeetCommand::PackDisablerOpen));
        assert_eq!(
            parse_command_line("feet pd whitelist add GYROKINETIC_WAND"),
            Some(FeetCommand::PackDisablerWhitelistAdd(Some(
                "GYROKINETIC_WAND".to_owned()
            )))
        );
        assert_eq!(
            parse_command_line("feet pd whitelist remove GYROKINETIC_WAND"),
            Some(FeetCommand::PackDisablerWhitelistRemove(
                "GYROKINETIC_WAND".to_owned()
            ))
        );
        assert_eq!(
            parse_command_line("feet pd replace HYPERION diamond_sword"),
            Some(FeetCommand::PackDisablerReplace {
                target_key: "HYPERION".to_owned(),
                target_item: "diamond_sword".to_owned(),
                extra: String::new(),
            })
        );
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
        assert_eq!(
            parse_command_line("feet protect"),
            Some(FeetCommand::ProtectToggleHeld)
        );
        assert_eq!(
            parse_command_line("feet protect id"),
            Some(FeetCommand::ProtectToggleId(None))
        );
        assert_eq!(
            parse_command_line("feet protect id HYPERION"),
            Some(FeetCommand::ProtectToggleId(Some("HYPERION".into())))
        );
        assert_eq!(
            parse_command_line("feet protect list"),
            Some(FeetCommand::ProtectList)
        );
        assert_eq!(
            parse_command_line("feet protect clear"),
            Some(FeetCommand::ProtectClear)
        );
        assert_eq!(
            parse_command_line("feet protect bogus"),
            Some(FeetCommand::Help)
        );
        assert_eq!(
            parse_command_line("feet ks"),
            Some(FeetCommand::KeyShortcutsList)
        );
        assert_eq!(
            parse_command_line("feet keyshortcuts add m5 /loadouts"),
            Some(FeetCommand::KeyShortcutsAdd {
                key: "m5".into(),
                command: "/loadouts".into(),
            })
        );
        assert_eq!(
            parse_command_line("feet ks add f /gfs ender pearl 32"),
            Some(FeetCommand::KeyShortcutsAdd {
                key: "f".into(),
                command: "/gfs ender pearl 32".into(),
            })
        );
        assert_eq!(
            parse_command_line("feet ks remove 2"),
            Some(FeetCommand::KeyShortcutsRemove("2".into()))
        );
        assert_eq!(
            parse_command_line("feet ks toggle f"),
            Some(FeetCommand::KeyShortcutsToggle("f".into()))
        );
        assert_eq!(
            parse_command_line("feet ks clear"),
            Some(FeetCommand::KeyShortcutsClear)
        );
        assert_eq!(
            parse_command_line("feet ks reset"),
            Some(FeetCommand::KeyShortcutsReset)
        );
        assert_eq!(
            parse_command_line("feet loadout"),
            Some(FeetCommand::LoadoutList)
        );
        assert_eq!(
            parse_command_line("feet loadout bind 4 q"),
            Some(FeetCommand::LoadoutBind {
                target: "4".into(),
                key: "q".into(),
            })
        );
        assert_eq!(
            parse_command_line("feet loadout reset"),
            Some(FeetCommand::LoadoutReset)
        );
        assert_eq!(parse_command_line("feet sound"), Some(FeetCommand::SoundList));
        assert_eq!(
            parse_command_line("feet sound mute entity.generic.explode"),
            Some(FeetCommand::SoundMute("entity.generic.explode".into()))
        );
        assert_eq!(
            parse_command_line("feet sound vol entity.enderman.teleport 50"),
            Some(FeetCommand::SoundVolume {
                id: "entity.enderman.teleport".into(),
                percent: 50,
            })
        );
        assert_eq!(
            parse_command_line("feet sound replace entity.arrow.hit_player block.note_block.pling 1.5"),
            Some(FeetCommand::SoundReplace {
                id: "entity.arrow.hit_player".into(),
                replacement: "block.note_block.pling".into(),
                pitch: Some("1.5".into()),
            })
        );
        assert_eq!(
            parse_command_line("feet sound remove entity.generic.explode"),
            Some(FeetCommand::SoundRemove("entity.generic.explode".into()))
        );
        assert_eq!(
            parse_command_line("feet sound log"),
            Some(FeetCommand::SoundLogToggle)
        );
        assert_eq!(
            parse_command_line("feet sound clear"),
            Some(FeetCommand::SoundClear)
        );
    }
}
