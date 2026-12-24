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

# Review of your 32-week Rust roadmap, and faster options

I read the whole roadmap (all 10 phases, every day, every gate). Short version: **it is a very good plan for learning Rust deeply, but it is slower than it needs to be for someone who already programs.** You can keep its spine and finish in roughly two thirds of the time without losing depth.

## What the plan gets right (keep these)

1. **Ownership gets 4 weeks (Phase 2).** This is the single most important decision in the plan. Ownership and borrowing are where most people quit Rust, and everything later (lifetimes, smart pointers, threads, async) is ownership in disguise.
2. **The Brown University edition of the Book** is the best free textbook for this. Its ownership chapter and quizzes are better than the official version.
3. **Lifetimes are split**: a gentle intro in Week 7, real annotations in Weeks 18 to 19, after you have intuition. That order is correct.
4. **"Why" is built in.** Stack vs heap, memory bugs, data races, how async compiles, what `unsafe` really allows. This is exactly the "learn it deeply" part you asked for.
5. **Gates with concrete tests.** They stop you from moving on with gaps.
6. **Professional habits from Phase 4**: `Result` errors, tests, docs, Clippy, CI. Many tutorials never teach this.
7. **Real projects**: guessing game, `wordstat`, `tasks`, `minigrep`, an INI parser, `dupfind`, an async chat server, and a capstone.

## Where it is weaker

| Issue                                                                                                            | Why it matters                                                                                                                        |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Slow start (Weeks 1 to 4).** Four weeks on variables, loops, functions and a unit converter.                   | You already know these ideas from another language. Only the memory parts (stack, heap, overflow) are new. This can be about 2 weeks. |
| **Ritual overhead.** Every 60-minute session spends 10 to 15 minutes on recall cards, journaling and committing. | That is about 20 to 25% of 192 hours. Useful in moderation, but cards for syntax facts are low value.                                 |
| **60-minute sessions are short for project days.**                                                               | You spend 10 minutes re-loading context each time. Projects go faster in longer blocks.                                               |
| **Long time before building what _you_ want.** Your own project starts in Week 30.                               | Motivation is the real risk in an 8-month plan.                                                                                       |
| **Some project repetition.** `wordstat`, `tasks`, and `minigrep` are all small text CLIs.                        | Fine for practice, but one could be dropped.                                                                                          |
| **Phase 9 is dense for one week each** (compilation, linking, syscalls, unsafe, FFI, macros, profiling).         | It is valuable but can be treated as optional depth if time is short.                                                                 |

Nothing in the plan is wrong. The links and chapter numbers match the 2024-edition Book.

## Faster options

| Option                               | Length                                                              | What changes                                                                                                                                                                                                                                | Trade-off                                                                            |
| ------------------------------------ | ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| **A. Original plan**                 | 32 weeks at 1 h/day                                                 | Nothing                                                                                                                                                                                                                                     | Deepest and safest, but slow; high risk of losing motivation                         |
| **B. Compressed plan (recommended)** | about 20 to 22 weeks at 1 h/day, or about 12 to 14 weeks at 2 h/day | Weeks 1 to 4 become 2 weeks; Phase 3 becomes 3 weeks; Phase 4 becomes 2 weeks; Phase 9 becomes 1 week; one of the small CLI projects is dropped; recall cards only for real concepts; ownership (Phase 2) and lifetimes stay at full length | Still deep; you lose a little practice volume in the easy parts                      |
| **C. Fast track, project first**     | about 10 to 12 weeks                                                | Book ch. 1 to 10 + Rustlings in 3 to 4 weeks, then 100 Exercises to Learn Rust, then build your own project and learn smart pointers, concurrency and async when the project needs them                                                     | Fast and motivating, but gaps in the "why" (memory model, lifetimes, unsafe)         |
| **D. Comprehensive Rust sprint**     | about 2 to 3 weeks, then projects                                   | Google's course for experienced engineers, then build things                                                                                                                                                                                | Fastest way to _write_ Rust; shallow on ownership; not what you asked for ("deeply") |

## My recommendation

Go with **Option B**. It matches your goal (deep understanding) while cutting the time you spend on things you already know. The two rules I would never break:

1. **Do not compress Phase 2 (ownership and borrowing)** or skip Gate 2.
2. **Do not skip the review/gate days.** Cut extra exercises instead.

If you can do **2 hours a day on some days**, use them for project days (J) and you will finish even faster.

Your Day 1 lesson is the same in every option, so nothing you have done is wasted.
