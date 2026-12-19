use crate::model::Priority; // crate = this library. Go to its model module

#[derive(Debug, PartialEq)]
pub enum Command {
    Add { title: String, priority: Priority },
    List,
    Done(u32),
    Remove(u32),
    Start(u32),
    Help,
    Quit,
}

pub fn parse_command(line: &str) -> Option<Command> {
    let line = line.trim();
    let (name, rest) = match line.split_once(' ') {
        Some((name, rest)) => (name, rest.trim()),
        None => (line, ""),
    };
    match name {
        "add" => parse_add(rest),
        "list" => Some(Command::List),
        "done" => {
            let Some(id) = parse_id(rest) else {
                return None;
            };
            Some(Command::Done(id))
        }
        "remove" => {
            let Some(id) = parse_id(rest) else {
                return None;
            };

            Some(Command::Remove(id))
        }
        "help" => Some(Command::Help),
        "start" => {
            let Some(id) = parse_id(rest) else {
                return None;
            };
            Some(Command::Start(id))
        }
        "quit" => Some(Command::Quit),

        _ => None,
    }
}

fn parse_add(rest: &str) -> Option<Command> {
    // rest = "high Buy milk"
    let Some((priority_text, title)) = rest.split_once(' ') else {
        return None; // "add high" → no title
    };
    let Some(priority) = Priority::parse(priority_text) else {
        return None;
    };

    let title = title.trim();
    if title.is_empty() {
        return None;
    }
    Some(Command::Add {
        title: title.to_string(),
        priority,
    })
}

fn parse_id(text: &str) -> Option<u32> {
    match text.parse::<u32>() {
        Ok(id) => Some(id),
        Err(_) => None,
    }
}

//tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_add() {
        assert_eq!(
            parse_command("add high Buy milk"),
            Some(Command::Add {
                title: String::from("Buy milk"),
                priority: Priority::High,
            })
        );
    }

    #[test]
    fn add_needs_a_priority_and_a_title() {
        assert_eq!(parse_command("add Buy milk"), None); // "Buy" isn't a priority
        assert_eq!(parse_command("add high"), None); // no title
        assert_eq!(parse_command("add"), None);
    }

    #[test]
    fn parses_done_and_remove() {
        assert_eq!(parse_command("done 3"), Some(Command::Done(3)));
        assert_eq!(parse_command("remove 1"), Some(Command::Remove(1)));
    }

    #[test]

    fn done_needs_a_number() {
        assert_eq!(parse_command("done"), None);
        assert_eq!(parse_command("done abc"), None); // "abc" isn't a number
        assert_eq!(parse_command("done -1"), None); // negative numbers aren't valid IDs
    }

    #[test]
    fn parses_simple_commands() {
        assert_eq!(parse_command("list"), Some(Command::List));
        assert_eq!(parse_command("  help  "), Some(Command::Help));
        assert_eq!(parse_command("quit"), Some(Command::Quit));
    }

    #[test]
    fn unknown_and_empty_are_none() {
        assert_eq!(parse_command("fly"), None);
        assert_eq!(parse_command(""), None);
    }
}
