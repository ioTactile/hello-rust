use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::process;
use std::str::FromStr;

const TASKS_FILE: &str = "tasks.json";

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Task {
    description: String,
    done: bool,
}

impl Task {
    fn new(description: &str) -> Self {
        Task {
            description: description.to_string(),
            done: false,
        }
    }

    fn complete(&mut self) {
        self.done = true;
    }

    fn undo(&mut self) {
        self.done = false;
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        write!(f, "[{mark}] {}", self.description)
    }
}

impl FromStr for Task {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (done, description) = match line.strip_prefix("[x] ") {
            Some(description) => (true, description),
            None => (
                false,
                line.strip_prefix("[ ] ").ok_or(format!("invalid task line: {line}"))?,
            ),
        };
        Ok(Self {
            description: description.to_string(),
            done,
        })
    }
}

/// A minimal task manager
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Path of the JSON tasks file
    #[arg(default_value_t = String::from(TASKS_FILE), long, global = true)]
    file: String,
}

#[derive(Subcommand, Debug, PartialEq)]
enum Command {
    /// Add one or more tasks
    Add {
        /// Task descriptions
        #[arg(required = true)]
        descriptions: Vec<String>,
    },
    /// List all tasks
    List {
        /// Show only pending tasks
        #[arg(long)]
        pending: bool,
    },
    /// Mark a task as done
    Done {
        /// Task number, as shown by `list`
        number: NonZeroUsize,
    },
    /// Mark a task as not done
    Undo {
        /// Task number, as shown by `list`
        number: NonZeroUsize,
    },
    /// Clear all done tasks
    Clear,
    /// Import tasks from a text file
    Import {
        /// Path of the text file, one `[ ] task` per line
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(error) = run(cli.command, &cli.file) {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

fn run(command: Command, file: &str) -> Result<(), Box<dyn Error>> {
    let mut tasks = load_tasks(file)?;
    match command {
        Command::Add { descriptions } => {
            for description in &descriptions {
                tasks.push(Task::new(description));
                println!("Added: {description}");
            }
        }
        Command::List { pending } => {
            print_tasks(&tasks, pending);
            return Ok(());
        }
        Command::Done { number } => {
            let task = update_task(&mut tasks, number, |t| t.complete())?;
            println!("Done: {}", task.description);
        }
        Command::Undo { number } => {
            let task = update_task(&mut tasks, number, |t| t.undo())?;
            println!("Undone: {}", task.description);
        }
        Command::Clear => {
            let removed = clear_done(&mut tasks);
            println!("Removed {removed} done tasks");
        }
        Command::Import { path } => {
            let imported = read_text_tasks(&path)?;
            println!("Imported {} tasks from {path}", imported.len());
            tasks.extend(imported);
        }
    }
    save_tasks(file, &tasks)
}

// fn complete_task(tasks: &mut [Task], number: NonZeroUsize) -> Result<&Task, String> {
//     let task = tasks.get_mut(number.get() - 1).ok_or(format!("no task #{number}"))?;
//     task.complete();
//     Ok(task)
// }

// fn undo_task(tasks: &mut [Task], number: NonZeroUsize) -> Result<&Task, String> {
//     let task = tasks.get_mut(number.get() - 1).ok_or(format!("no task #{number}"))?;
//     task.undo();
//     Ok(task)
// }

fn update_task(
    tasks: &mut [Task],
    number: NonZeroUsize,
    change: impl FnOnce(&mut Task),
) -> Result<&Task, String> {
    let task = tasks.get_mut(number.get() - 1).ok_or(format!("no task #{number}"))?;
    change(task);
    Ok(task)
}

fn count_done(tasks: &[Task]) -> usize {
    tasks.iter().filter(|task| task.done).count()
}

fn clear_done(tasks: &mut Vec<Task>) -> usize {
    let original_len = tasks.len();
    tasks.retain(|task| !task.done);
    original_len - tasks.len()
}

fn load_tasks(path: &str) -> Result<Vec<Task>, Box<dyn Error>> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&content)?)
}

fn save_tasks(path: &str, tasks: &[Task]) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(path, json + "\n")?;
    Ok(())
}

fn read_text_tasks(path: &str) -> Result<Vec<Task>, Box<dyn Error>> {
    let content = fs::read_to_string(path)?;
    let mut tasks = Vec::new();
    for line in content.lines() {
        tasks.push(line.parse()?);
    }
    Ok(tasks)
}

fn print_tasks(tasks: &[Task], pending_only: bool) {
    if tasks.is_empty() {
        println!("(no tasks yet)");
        return;
    }
    for (index, task) in tasks.iter().enumerate().filter(|(_, task)| !pending_only || !task.done) {
        println!("{}. {task}", index + 1);
    }
    println!("{}/{} done", count_done(tasks), tasks.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use std::env;

    #[test]
    fn display_shows_the_mark_and_description() {
        let mut task = Task::new("Bread");
        assert_eq!(task.to_string(), "[ ] Bread");
        task.complete();
        assert_eq!(format!("{task}"), "[x] Bread");
    }

    #[test]
    fn parse_reads_a_pending_task() {
        assert_eq!("[ ] Bread".parse::<Task>(), Ok(Task::new("Bread")));
    }

    #[test]
    fn parse_reads_a_done_task() {
        let task: Task = "[x] Bread".parse().unwrap();
        assert!(task.done);
    }

    #[test]
    fn parse_rejects_a_line_without_mark() {
        assert!("Bread".parse::<Task>().is_err());
    }

    #[test]
    fn display_and_parse_round_trip() {
        let mut task = Task::new("Call Paul");
        task.complete();
        assert_eq!(task.to_string().parse(), Ok(task));
    }

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn cli_reads_the_task_number() {
        let cli = Cli::try_parse_from(["tasks", "done", "2"]).unwrap();
        assert_eq!(
            cli.command,
            Command::Done {
                number: NonZeroUsize::new(2).unwrap()
            }
        );
    }

    #[test]
    fn cli_rejects_task_number_zero() {
        assert!(Cli::try_parse_from(["tasks", "done", "0"]).is_err());
    }

    #[test]
    fn cli_rejects_add_without_description() {
        assert!(Cli::try_parse_from(["tasks", "add"]).is_err());
    }

    #[test]
    fn save_then_load_keeps_the_tasks() -> Result<(), Box<dyn Error>> {
        let path = env::temp_dir().join("tasks-save-then-load.json");
        let path = path.to_str().ok_or("temp path is not UTF-8")?;
        let tasks = vec![Task::new("Bread"), Task::new("Milk")];
        save_tasks(path, &tasks)?;
        assert_eq!(load_tasks(path)?, tasks);
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn update_changes_the_task_shown_with_that_number() {
        let mut tasks = vec![Task::new("Bread"), Task::new("Milk")];
        let task = update_task(&mut tasks, NonZeroUsize::new(1).unwrap(), Task::complete).unwrap();
        assert_eq!(task.description, "Bread");
        assert!(tasks[0].done);
        assert!(!tasks[1].done);
    }

    #[test]
    fn undo_marks_the_task_shown_with_that_number_as_not_done() {
        let mut tasks = vec![Task::new("Bread"), Task::new("Milk")];
        let task = update_task(&mut tasks, NonZeroUsize::new(1).unwrap(), Task::complete).unwrap();
        assert_eq!(task.description, "Bread");
        assert!(task.done);
        let task = update_task(&mut tasks, NonZeroUsize::new(1).unwrap(), Task::undo).unwrap();
        assert_eq!(task.description, "Bread");
        assert!(!task.done);
    }

    #[test]
    fn update_accepts_a_closure() {
        let mut tasks = vec![Task::new("Bread")];
        update_task(&mut tasks, NonZeroUsize::new(1).unwrap(), |task| {
            task.description.push_str(" and butter")
        })
        .unwrap();
        assert_eq!(tasks[0].description, "Bread and butter");
    }

    #[test]
    fn update_rejects_a_missing_task() {
        let mut tasks = vec![Task::new("Bread")];
        assert!(update_task(&mut tasks, NonZeroUsize::new(2).unwrap(), Task::complete).is_err());
    }

    #[test]
    fn count_done_counts_only_done_tasks() {
        let mut tasks = vec![Task::new("Bread"), Task::new("Milk"), Task::new("Eggs")];
        assert_eq!(count_done(&tasks), 0);
        tasks[0].complete();
        tasks[2].complete();
        assert_eq!(count_done(&tasks), 2);
    }

    #[test]
    fn clear_done_keeps_pending_tasks_in_order() {
        let mut tasks = vec![Task::new("Bread"), Task::new("Milk"), Task::new("Eggs")];
        tasks[1].complete();
        assert_eq!(clear_done(&mut tasks), 1);
        assert_eq!(tasks, vec![Task::new("Bread"), Task::new("Eggs")]);
    }

    #[test]
    fn cli_reads_the_pending_flag() {
        let cli = Cli::try_parse_from(["tasks", "list", "--pending"]).unwrap();
        assert_eq!(cli.command, Command::List { pending: true });
    }

    #[test]
    fn json_round_trip_keeps_the_task() -> Result<(), serde_json::Error> {
        let task = Task::new("Bread");
        let json = serde_json::to_string(&task)?;
        assert_eq!(json, r#"{"description":"Bread","done":false}"#);
        assert_eq!(serde_json::from_str::<Task>(&json)?, task);
        Ok(())
    }

    #[test]
    fn json_without_done_is_rejected() {
        let result = serde_json::from_str::<Task>(r#"{"description":"Bread"}"#);
        assert!(result.is_err());
    }
}
