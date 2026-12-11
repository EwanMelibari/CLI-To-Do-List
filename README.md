# Rust To-Do List

A command-line to-do list application written in Rust. It lets you add, view, update and delete tasks through an interactive menu, with explicit error handling for every operation.

## Features

- Add a task (empty titles are rejected)
- View all tasks with their ID, title and state
- Update a task's title, its state, or both
- Delete a task by ID
- Three task states: `Incomplete`, `InProgress`, `Complete`
- Clear error handling: empty list, empty title, invalid task ID, unchanged state

> **Note:** tasks are stored in memory only and are lost when the program exits.

## Project Structure

```
src/
├── main.rs       # CLI layer: menu, user input, output messages
├── logic.rs      # Business logic: validation and response/error handling
└── database.rs   # Data layer: Task, TaskState and the in-memory Database
```

The code is split into three layers so each has a single responsibility:

| Layer | File | Responsibility |
|-------|------|----------------|
| CLI | `main.rs` | Reads input, calls the logic layer, prints results |
| Logic | `logic.rs` | Validates input and decides which response or error to return |
| Data | `database.rs` | Stores tasks and performs add / update / delete operations |

## Design

### Use case
![Use case](Rust%20To%20do%20list%20usecase.drawio.png)

### High-level architecture
![Architecture](Rust%20to%20do%20list%20Architecture.drawio.png)

### Detailed designs

#### Get all tasks
![Get all tasks](To-Do%20List%20Add%20GetAll%20error%20handling.png)

#### Add task
![Add task](To-Do%20List%20Add%20task%20error%20handling.drawio.png)

#### Update task
![Update task](To-Do%20List%20Update%20task%20error%20handling.png)

#### Delete task
![Delete task](To-Do%20List%20Delete%20task%20error%20handling.drawio.png)

## Requirements

- [Rust toolchain](https://rustup.rs/) (`rustc` and `cargo`)

## How to Run

```bash
git clone https://github.com/EwanMelibari/CLI-To-Do-List.git
cd CLI-To-Do-List
cargo run
```

## Usage

When the program starts, it shows a menu:

```
Please select an option:
1. Add a task
2. View tasks
3. Update task
4. Delete task
5. Exit
```

- **Add:** enter a title.
- **View:** prints every task as `ID: <id>, Title: <title>, State: <state>`.
- **Update:** enter the task ID, then a new title and/or a new state (`1` = Incomplete, `2` = InProgress, `3` = Complete). Press Enter to keep the current value.
- **Delete:** enter the task ID.

## Error Handling

| Error | When it happens |
|-------|-----------------|
| `EmptyList` | Viewing tasks when none exist |
| `EmptyTitle` | Adding or updating a task with an empty title |
| `InvalidTaskID` | Updating or deleting an ID that does not exist |
| `StateDidNotChange` | Updating a task to the state it already has |

## Possible Improvements

- Persist tasks to a file (e.g. JSON with `serde`)
