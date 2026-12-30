#[derive(Debug, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn parse(text: &str) -> Option<Priority> {
        match text {
            "low" | "l" => Some(Priority::Low),
            "medium" | "m" => Some(Priority::Medium),
            "high" | "h" => Some(Priority::High),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Status {
    Todo,
    Done,
    Doing,
}

impl Status {
    pub fn parse(text: &str) -> Option<Status> {
        match text {
            "todo" => Some(Status::Todo),
            "done" => Some(Status::Done),
            "doing" => Some(Status::Doing),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Done => "done",
            Status::Doing => "doing",
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub status: Status,
}

impl Task {
    pub fn new(id: u32, title: &str, priority: Priority) -> Task {
        Task {
            id,
            title: title.to_string(),
            priority,
            status: Status::Todo,
        }
    }
    pub fn start(&mut self) {
        self.status = Status::Doing;
    }
    pub fn mark_done(&mut self) {
        self.status = Status::Done;
    }

    pub fn describe(&self) -> String {
        let check = match self.status {
            Status::Todo => "[ ]",
            Status::Done => "[x]",
            Status::Doing => "[~]",
        };
        format!(
            "{} #{} {} ({})",
            check,
            self.id,
            self.title,
            self.priority.label()
        )
    }
}
#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>, // private!
    next_id: u32,     // private!
}
impl TaskList {
    pub fn new() -> TaskList {
        TaskList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: &str, priority: Priority) -> u32 {
        let id = self.next_id;
        self.tasks.push(Task::new(id, title, priority));
        self.next_id += 1;
        id // give back the new id
    }

    pub fn start(&mut self, id: u32) -> bool {
        for i in 0..self.tasks.len() {
            if self.tasks[i].id == id {
                self.tasks[i].start();
                return true;
            }
        }
        false
    }

    pub fn done(&mut self, id: u32) -> bool {
        for i in 0..self.tasks.len() {
            if self.tasks[i].id == id {
                self.tasks[i].mark_done();
                return true; // found it
            }
        }
        false // no task with this id
    }

    pub fn remove(&mut self, id: u32) -> bool {
        for i in 0..self.tasks.len() {
            if self.tasks[i].id == id {
                self.tasks.remove(i);
                return true;
            }
        }
        false // no task whith this id 
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks // a read-only view of all tasks
    }

    pub fn next_id(&self) -> u32 {
        self.next_id
    }

    pub fn from_parts(tasks: Vec<Task>, next_id: u32) -> Option<TaskList> {
        for task in &tasks {
            if task.id >= next_id {
                return None; // this id would be used twice!
            }
        }
        Some(TaskList { tasks, next_id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_priorities() {
        assert_eq!(Priority::parse("high"), Some(Priority::High));
        assert_eq!(Priority::parse("l"), Some(Priority::Low));
        assert_eq!(Priority::parse("urgent"), None);
    }

    #[test]
    fn new_task_is_todo() {
        let task = Task::new(1, "Buy milk", Priority::High);
        assert_eq!(task.status, Status::Todo);
        assert_eq!(task.describe(), "[ ] #1 Buy milk (high)");
    }

    #[test]
    fn ids_go_up_from_one() {
        let mut list = TaskList::new();
        assert_eq!(list.add("Buy milk", Priority::High), 1);
        assert_eq!(list.add("Learn Rust", Priority::Medium), 2);
        assert_eq!(list.tasks().len(), 2);
    }
    #[test]
    fn done_marks_the_right_task() {
        let mut list = TaskList::new();
        list.add("Buy milk", Priority::High);
        list.add("Learn Rust", Priority::Medium);
        assert!(list.done(2));
        assert_eq!(list.tasks()[0].status, Status::Todo);
        assert_eq!(list.tasks()[1].status, Status::Done);
    }
    #[test]
    fn done_with_unknown_id_is_false() {
        let mut list = TaskList::new();
        list.add("Buy milk", Priority::High);
        assert!(!list.done(99));
    }

    #[test]
    fn remove_deletes_and_ids_are_not_reused() {
        let mut list = TaskList::new();
        list.add("Buy milk", Priority::High);
        list.add("Learn Rust", Priority::Medium);
        assert!(list.remove(1));
        assert!(!list.remove(1));
        assert_eq!(list.tasks().len(), 1);
        assert_eq!(list.add("Walk", Priority::Low), 3);
    }
}
