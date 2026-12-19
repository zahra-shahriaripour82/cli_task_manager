# tasks: design

## 1. What it does

tasks is a terminal task manager, like a to-do list. I add my tasks
with a priority, see them all, mark them as done, and remove them.

## 2. Commands

| Command | Example           | What it does                           |
| ------- | ----------------- | -------------------------------------- |
| add     | add high Buy milk | add a task (priority: low/medium/high) |
| list    | list              | show all the tasks                     |
| done    | done 2            | mark task #2 as done                   |
| remove  | remove 2          | delete task #2                         |
| help    | help              | show the commands                      |
| quit    | quit              | exit                                   |

## 3. Types

- Priority: enum Low / Medium / High
- Status: enum Todo / Done (an enum, so a task can't be "done and not done")
- Task: struct with id, title, priority, status
- TaskList: struct with all the tasks (Vec<Task>) and the next id (private)
- Command: enum, one variant per command, with its data
  (Add { title, priority }, List, Done(id), Remove(id), Help, Quit)

## 4. Modules

- model.rs: Priority, Status, Task, TaskList
- command.rs: Command + parse_command (text → Command)
- main.rs: the loop, asking for input and printing

## 5. Not in version 1

- saving to a file (Day 3)
- edit a task (edit 2 Buy milk and apple)
- show only done tasks (list done)
- good error messages (Week 9)
