use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::io::ErrorKind;
use std::process;

const TASKS_FILE: &str = "tasks.txt";

#[derive(Debug, PartialEq)]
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

    fn render(&self) -> String {
        let mark =
            if self.done { "x" } else { " " };
        format!("[{mark}] {}", self.description)
    }

    fn from_line(line: &str) -> Option<Self> {
        let (done, description) =
            match line.strip_prefix("[x] ") {
                Some(description) => {
                    (true, description)
                }
                None => (
                    false,
                    line.strip_prefix("[ ] ")?,
                ),
            };
        Some(Self {
            description: description.to_string(),
            done,
        })
    }

    fn complete(&mut self) {
        self.done = true;
    }
}

#[derive(Debug, PartialEq)]
enum Command {
    Add(Vec<String>),
    List,
    Done(usize),
    Help,
    Invalid(String),
}

impl Command {
    fn parse(args: &[String]) -> Self {
        match args.get(1) {
            None => Command::Help,
            Some(name) => match name.as_str() {
                "add" if args.len() > 2 => {
                    Command::Add(
                        args[2..].to_vec(),
                    )
                }
                "add" => Command::Invalid(
                    String::from(
                        "missing task description",
                    ),
                ),
                "list" => Command::List,
                "done" => match args.get(2) {
                    None => Command::Invalid(
                        String::from(
                            "missing task number",
                        ),
                    ),
                    Some(number) => match number
                        .parse()
                    {
                        Ok(0) | Err(_) => {
                            Command::Invalid(
                                format!(
                                    "invalid task number: {number}"
                                ),
                            )
                        }
                        Ok(number) => {
                            Command::Done(number)
                        }
                    },
                },
                "help" => Command::Help,
                other => {
                    Command::Invalid(format!(
                        "unknown command: {other}"
                    ))
                }
            },
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(error) = run(Command::parse(&args))
    {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

fn run(
    command: Command,
) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Add(descriptions) => {
            let mut tasks =
                load_tasks(TASKS_FILE)?;
            for description in &descriptions {
                tasks
                    .push(Task::new(description));
                println!("Added: {description}");
            }
            save_tasks(TASKS_FILE, &tasks)?;
        }
        Command::List => {
            print_tasks(&load_tasks(TASKS_FILE)?)
        }
        Command::Done(number) => {
            let mut tasks =
                load_tasks(TASKS_FILE)?;
            match tasks.get_mut(number - 1) {
                Some(task) => {
                    task.complete();
                    println!(
                        "Done: {}",
                        task.description
                    );
                }
                None => {
                    return Err(format!(
                        "no task #{number}"
                    )
                    .into());
                }
            }
            save_tasks(TASKS_FILE, &tasks)?;
        }
        Command::Help => println!("{}", usage()),
        Command::Invalid(message) => {
            return Err(message.into());
        }
    }
    Ok(())
}

fn load_tasks(
    path: &str,
) -> Result<Vec<Task>, Box<dyn Error>> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error)
            if error.kind()
                == ErrorKind::NotFound =>
        {
            return Ok(Vec::new());
        }
        Err(error) => return Err(error.into()),
    };
    let mut tasks = Vec::new();
    for (index, line) in
        content.lines().enumerate()
    {
        let task = Task::from_line(line).ok_or(
            format!(
                "{path}:{}: invalid line",
                index + 1
            ),
        )?;
        tasks.push(task);
    }
    Ok(tasks)
}

fn save_tasks(
    path: &str,
    tasks: &[Task],
) -> io::Result<()> {
    let mut content = String::new();
    for task in tasks {
        content.push_str(&task.render());
        content.push('\n');
    }
    fs::write(path, content)
}

fn print_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("(no tasks yet)");
    }
    for (index, task) in tasks.iter().enumerate()
    {
        println!(
            "{}. {}",
            index + 1,
            task.render()
        );
    }
}

fn usage() -> String {
    String::from(
        "Usage: tasks <add|list|done|help> [args]",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        let mut result =
            vec![String::from("tasks")];
        for item in list {
            result.push(item.to_string());
        }
        result
    }

    #[test]
    fn from_line_read_a_pending_task() {
        assert_eq!(
            Task::from_line("[ ] Bread"),
            Some(Task::new("Bread"))
        );
    }

    #[test]
    fn from_line_read_a_completed_task() {
        let task =
            Task::from_line("[x] Bread").unwrap();
        assert!(task.done);
        assert_eq!(task.description, "Bread");
    }

    #[test]
    fn from_line_reject_a_line_without_mark() {
        assert_eq!(
            Task::from_line("Bread"),
            None
        );
    }

    #[test]
    fn render_and_from_line_round_trip() {
        let mut task = Task::new("Call Paul");
        task.complete();
        assert_eq!(
            Task::from_line(&task.render()),
            Some(task)
        );
    }

    #[test]
    fn parse_without_arguments_is_help() {
        assert_eq!(
            Command::parse(&args(&[])),
            Command::Help
        );
    }

    #[test]
    fn parse_reads_the_task_number() {
        assert_eq!(
            Command::parse(&args(&["done", "2"])),
            Command::Done(2)
        );
    }

    #[test]
    fn parse_rejects_task_number_zero() {
        assert!(matches!(
            Command::parse(&args(&["done", "0"])),
            Command::Invalid(_)
        ));
    }

    #[test]
    fn save_then_load_keeps_the_tasks()
    -> Result<(), Box<dyn Error>> {
        let path = env::temp_dir()
            .join("tasks-save-then-load.txt");
        let path = path
            .to_str()
            .ok_or("temp path is not UTF-8")?;
        let tasks = vec![
            Task::new("Bread"),
            Task::new("Milk"),
        ];
        save_tasks(path, &tasks)?;
        assert_eq!(load_tasks(path)?, tasks);
        fs::remove_file(path)?;
        Ok(())
    }
}
