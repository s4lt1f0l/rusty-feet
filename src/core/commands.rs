//! Client-side `/feet` command parser.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeetCommand {
    OpenGui,
    OpenHudEditor,
    Status,
    Prices,
    ToggleModule(String),
    Help,
}

pub fn parse_command_line(line: &str) -> Option<FeetCommand> {
    let trimmed = line.trim();
    if trimmed.eq_ignore_ascii_case("feet") {
        return Some(FeetCommand::OpenGui);
    }
    let (head, rest) = trimmed.split_once(char::is_whitespace)?;
    if !head.eq_ignore_ascii_case("feet") {
        return None;
    }
    let args = rest.trim();
    if args.is_empty() || args.eq_ignore_ascii_case("gui") {
        return Some(FeetCommand::OpenGui);
    }
    if args.eq_ignore_ascii_case("hud") {
        return Some(FeetCommand::OpenHudEditor);
    }
    if args.eq_ignore_ascii_case("status") {
        return Some(FeetCommand::Status);
    }
    if args.eq_ignore_ascii_case("prices") {
        return Some(FeetCommand::Prices);
    }
    if let Some((sub, tail)) = args.split_once(char::is_whitespace)
        && sub.eq_ignore_ascii_case("toggle")
    {
        let id = tail.trim();
        if !id.is_empty() {
            return Some(FeetCommand::ToggleModule(id.to_ascii_lowercase()));
        }
        return Some(FeetCommand::Help);
    }
    Some(FeetCommand::Help)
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
        assert_eq!(parse_command_line("feet help"), Some(FeetCommand::Help));
        assert_eq!(parse_command_line("feet bogus"), Some(FeetCommand::Help));
        assert_eq!(parse_command_line("feetfoo"), None);
        assert_eq!(parse_command_line("help"), None);
    }
}
