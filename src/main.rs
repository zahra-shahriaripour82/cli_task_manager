use std::io;

use tasks::command::{Command, parse_command};
use tasks::model::TaskList;

fn ask(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

fn print_help() {
    println!("Commands:");
    println!("  add <low|medium|high> <title>   add a task (l, m, h also work)");
    println!("  list                            show all tasks");
    println!("  done <id>                       mark a task as done");
    println!("  remove <id>                     delete a task");
    println!("  help                            show this help");
    println!("  quit                            exit");
}

fn print_tasks(list: &TaskList) {
    if list.tasks().is_empty() {
        println!("No tasks yet. Add one with: add high Buy milk");
        return;
    }
    for task in list.tasks() {
        // each task is a &Task (a borrow)
        println!("{}", task.describe());
    }
}

fn main() {
    let mut list = TaskList::new();
    println!("tasks 📝 Type 'help' to see the commands.");

    loop {
        let line = ask(">");
        let Some(command) = parse_command(&line) else {
            println!("I don't understand '{}'. Type 'help'.", line);
            continue;
        };
        match command {
            Command::Add { title, priority } => {
                let id = list.add(&title, priority);
                println!("Added task #{}", id);
            }
            Command::List => print_tasks(&list),
            Command::Done(id) => {
                if list.done(id) {
                    println!("Task #{} is done ✅", id);
                } else {
                    println!("There is no task #{}", id);
                }
            }
            Command::Remove(id) => {
                if list.remove(id) {
                    println!("Removed task #{} ", id);
                } else {
                    println!("There is no task #{}", id);
                }
            }
            Command::Start(id) => {
                if list.start(id) {
                    println!("Task #{} is now in progress ⏳", id);
                } else {
                    println!("There is no task #{}", id);
                }
            }

            Command::Help => print_help(),
            Command::Quit => break,
        }
    }
    println!("Bye! 👋");
}
