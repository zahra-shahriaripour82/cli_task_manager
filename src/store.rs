use crate::model::{Priority, Status, Task, TaskList};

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

pub fn from_text(text: &str) -> Option<TaskList> {
    let (first_line, rest) = text.split_once('\n')?;
    let next_id = first_line.trim().parse::<u32>().ok()?;
    let mut tasks = Vec::new();
    for line in rest.lines() {
        tasks.push(parse_task(line)?);
    }
    TaskList::from_parts(tasks, next_id)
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
        let Some(loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.tasks(), list.tasks());
        assert_eq!(loaded.next_id(), 3);
    }

    #[test]
    fn a_title_can_contain_the_separator() {
        let mut list = TaskList::new();
        list.add("tea | coffee", Priority::Low);
        let Some(loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.tasks()[0].title, "tea | coffee");
    }

    #[test]
    fn removed_ids_stay_unused_after_loading() {
        let mut list = sample();
        list.remove(2);
        let Some(mut loaded) = from_text(&to_text(&list)) else {
            panic!("the text should load");
        };
        assert_eq!(loaded.add("Walk", Priority::Low), 3);
    }

    #[test]
    fn damaged_text_is_none() {
        assert!(from_text("").is_none());
        assert!(from_text("hello\n").is_none());
        assert!(from_text("3\n1|todo|high\n").is_none());
        assert!(from_text("3\n1|maybe|high|Buy milk\n").is_none());
    }
}
