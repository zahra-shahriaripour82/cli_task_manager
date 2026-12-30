use crate::model::{Priority, Status, Task, TaskList};
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum StoreError {
    #[error("missing first line")]
    MissingFirstLine,
    #[error("bad next id")]
    BadNextId(#[from] ParseIntError),
    #[error("damaged line: {0}")]
    DamagedLine(usize),
    #[error("wrong next id")]
    WrongNextId,
}

pub fn to_text(list: &TaskList) -> String {
    let mut text = format!("{}\n", list.next_id());
    for task in list.tasks() {
        let line = format!(
            "{}|{}|{}|{}\n",
            task.id,
            task.status.label(),
            task.priority.label(),
            task.title
        );

        text.push_str(&line);
    }
    text
}

pub fn from_text(text: &str) -> Result<TaskList, StoreError> {
    let (first_line, rest) = text.split_once('\n').ok_or(StoreError::MissingFirstLine)?;
    let next_id = first_line.trim().parse::<u32>()?;
    let mut tasks = Vec::new();
    let mut line_number = 1;
    for line in rest.lines() {
        line_number += 1;
        let task = parse_task(line).ok_or(StoreError::DamagedLine(line_number))?;
        tasks.push(task);
    }
    TaskList::from_parts(tasks, next_id).ok_or(StoreError::WrongNextId)
}

fn parse_task(line: &str) -> Option<Task> {
    let (id_text, rest) = line.split_once('|')?;
    let (status_text, rest) = rest.split_once('|')?;
    let (priority_text, title) = rest.split_once('|')?;
    let id = id_text.parse::<u32>().ok()?;
    let status = Status::parse(status_text)?;
    let priority = Priority::parse(priority_text)?;
    Some(Task {
        id,
        title: title.to_string(),
        priority,
        status,
    })
}

// 1	there's no first line	MissingFirstLine	nothing
// 2	the first line isn't a number	BadNextId	the ParseIntError, with #[from]
// 3	a task line is damaged	DamagedLine	the line number
// 4	a task has an id that should still be free	WrongNextId	nothing

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskList {
        let mut list = TaskList::new();
        list.add("Buy milk", Priority::High);
        list.add("Learn Rust", Priority::Medium);
        list.done(2);
        list
    }

    #[test]
    fn writes_the_format() {
        assert_eq!(
            to_text(&sample()),
            "3\n1|todo|high|Buy milk\n2|done|medium|Learn Rust\n"
        );
    }

    #[test]
    fn save_then_load_gives_the_same_tasks() {
        let list = sample();
        let Ok(loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.tasks(), list.tasks());
        assert_eq!(loaded.next_id(), 3);
    }

    #[test]
    fn a_title_can_contain_the_separator() {
        let mut list = TaskList::new();
        list.add("tea | coffee", Priority::Low);
        let Ok(loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.tasks()[0].title, "tea | coffee");
    }

    #[test]
    fn removed_ids_stay_unused_after_loading() {
        let mut list = sample();
        list.remove(2);
        let Ok(mut loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.add("Walk", Priority::Low), 3);
    }

    #[test]
    fn damaged_text_gives_the_reason() {
        assert_eq!(from_text(""), Err(StoreError::MissingFirstLine));
        assert!(from_text("hello\n").is_err());
        assert_eq!(
            from_text("3\n1|todo|high|Buy milk\n2|maybe|high|Learn Rust\n"),
            Err(StoreError::DamagedLine(3))
        );
        assert_eq!(
            from_text("1\n1|todo|high|Buy milk\n"),
            Err(StoreError::WrongNextId)
        );
    }
}
