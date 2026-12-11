mod database;
mod logic;

use database::{Database, TaskState};
use logic::{Exceptions, Response};
use std::io::{self, Write};

/// Prints a prompt, reads one line from stdin and returns it trimmed.
/// On EOF (Ctrl+D) the program exits cleanly instead of looping forever.
fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("failed to flush stdout");

    let mut buf = String::new();
    let bytes = io::stdin()
        .read_line(&mut buf)
        .expect("failed to read from stdin");

    if bytes == 0 {
        println!("\nEOF reached, exiting...");
        std::process::exit(0);
    }

    buf.trim().to_string()
}

/// Reads a task ID; returns None (after printing a message) if it is not a valid u32.
fn read_id() -> Option<u32> {
    match read_line("Task ID: ").parse::<u32>() {
        Ok(id) => Some(id),
        Err(_) => {
            println!("Invalid ID: please enter a positive whole number.");
            None
        }
    }
}

fn parse_state(input: &str) -> Option<TaskState> {
    match input {
        "1" => Some(TaskState::Incomplete),
        "2" => Some(TaskState::InProgress),
        "3" => Some(TaskState::Complete),
        _ => None,
    }
}

/// Maps every logic-layer error to a user-facing message.
/// The match is exhaustive, so adding a new `Exceptions` variant forces to handle it here.
fn describe(error: &Exceptions) -> &'static str {
    match error {
        Exceptions::EmptyList => "There are no tasks yet.",
        Exceptions::EmptyTitle => "The title cannot be empty.",
        Exceptions::InvalidTaskID => "No task found with that ID.",
        Exceptions::StateDidNotChange => "The task already has that state.",
    }
}

/// Prints a success message or the error carried by the result.
fn report(result: Result<Response, Response>, success_msg: &str) {
    match result {
        Ok(_) => println!("OK: {success_msg}"),
        Err(Response::Error(e)) => println!("Error: {}", describe(&e)),
        Err(other) => println!("Unexpected response: {other:?}"),
    }
}

fn main() {
    // The database must live outside the loop so tasks persist between iterations.
    let mut db = Database::new();

    println!("Welcome to the To-Do List app");

    loop {
        println!();
        println!("Please select an option:");
        println!("1. Add a task");
        println!("2. View tasks");
        println!("3. Update task");
        println!("4. Delete task");
        println!("5. Exit");

        let choice = read_line("> ");

        match choice.as_str() {
            "1" => {
                let title = read_line("Title: ");
                report(logic::add_task(&mut db, title), "Task added.");
            }

            "2" => {
                // view_tasks prints the tasks itself; we only handle the error case here.
                if let Err(Response::Error(e)) = logic::view_tasks(&mut db) {
                    println!("{}", describe(&e));
                }
            }

            "3" => {
                let Some(id) = read_id() else { continue };

                let title_input = read_line("New title (Enter to keep current): ");
                let new_title = if title_input.is_empty() { None } else { Some(title_input) };

                let state_input = read_line(
                    "New state (1=Incomplete, 2=InProgress, 3=Complete, Enter to keep current): ",
                );
                let new_state = if state_input.is_empty() {
                    None
                } else {
                    match parse_state(&state_input) {
                        Some(s) => Some(s),
                        None => {
                            println!("Invalid state, update cancelled.");
                            continue;
                        }
                    }
                };

                if new_title.is_none() && new_state.is_none() {
                    println!("Nothing to update.");
                    continue;
                }

                report(
                    logic::update_task(&mut db, id, new_title, new_state),
                    "Task updated.",
                );
            }

            "4" => {
                let Some(id) = read_id() else { continue };
                report(logic::remove_task(&mut db, id), "Task deleted.");
            }

            "5" => {
                println!("Exiting the program...");
                break;
            }

            _ => println!("Invalid choice, please try again."),
        }
    }
}