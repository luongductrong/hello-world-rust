// MINI-PROJECT CAPSTONE
use serde::{Deserialize, Serialize};
use std::{env, fmt::Display, fs, path::Path};

const DEFAULT_FILE_NAME: &str = "data.json";

pub fn run() {
    let args: Vec<String> = env::args().collect();

    let Ok(mut task_manager) = TaskManager::load(DEFAULT_FILE_NAME) else {
        println!("Failed to load data");
        return;
    };

    // Just learned: map isn't only for Vec — Result and Option also have map
    match args.get(1).map(|s| s.as_str()) {
        Some("add") => add_task(&args, &mut task_manager),
        Some("remove") | Some("delete") => delete_task(&args, &mut task_manager),
        Some("done") => done_task(&args, &mut task_manager),
        Some("list") => list_tasks(&task_manager),
        _ => println!("Invalid command"),
    }

    let Ok(_) = task_manager.save() else {
        println!("Failed to save data");
        return;
    };

    // Initially I declared Vec<&str> which errored, asked for help, and changed it to &[String].
    // Could you explain that again?
    fn add_task(args: &[String], manager: &mut TaskManager) {
        let Some(title) = args.get(2) else {
            println!("Not enough information to create a new task");
            return;
        };
        if title.trim().is_empty() {
            println!("Not enough information to create a new task");
            return;
        }
        let Ok(_) = manager.add(title.clone()) else {
            println!("Failed to create task, list is full");
            return;
        };
        println!("Created successfully. Task: {title}");
    }
    fn delete_task(args: &[String], manager: &mut TaskManager) {
        let Some(text_id) = args.get(2) else {
            println!("Not enough information to delete task");
            return;
        };
        if text_id.trim().is_empty() {
            println!("Missing task ID");
            return;
        }
        let id: u32 = match text_id.parse() {
            Ok(id) => id,
            Err(_) => {
                println!("Invalid ID");
                return;
            }
        };
        let Ok(task_id) = manager.delete(id) else {
            println!("Delete failed: Task not found");
            return;
        };
        println!("Deleted successfully: Task #{task_id}");
    }
    fn done_task(args: &[String], manager: &mut TaskManager) {
        let Some(text_id) = args.get(2) else {
            println!("Not enough information to update task");
            return;
        };
        if text_id.trim().is_empty() {
            println!("Missing task ID");
            return;
        }
        let id: u32 = match text_id.parse() {
            Ok(id) => id,
            Err(_) => {
                println!("Invalid ID");
                return;
            }
        };
        let Ok(task) = manager.mark_done(id) else {
            println!("Update failed: Task was already completed or not found");
            return;
        };
        println!("Updated successfully:\n {task}");
    }
    fn list_tasks(manager: &TaskManager) {
        println!("{}", manager.list());
    }

    // A bit boilerplatey, but acceptable as a beginner
    // Haven't fully utilized AppError yet
}

enum AppError {
    TaskNotFound,
    ListTooLong,
    FileReader,
    JsonParser,
    NoChanges,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct TaskManager {
    items: Vec<Task>,
    file_path: String,
}

impl Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}. {} ({})",
            self.id,
            self.title,
            if self.done {
                "Completed"
            } else {
                "Pending"
            }
        )
    }
}

impl TaskManager {
    fn load(file_path: &str) -> Result<Self, AppError> {
        let file_exists = Path::new(file_path).exists();

        if file_exists {
            let content = fs::read_to_string(file_path).map_err(|_| AppError::FileReader)?;
            let tasks: Vec<Task> =
                serde_json::from_str(&content).map_err(|_| AppError::JsonParser)?;

            Ok(Self {
                items: tasks,
                file_path: file_path.to_string(),
            })
        } else {
            Ok(Self {
                items: Vec::new(),
                file_path: file_path.to_string(),
            })
        }
    }

    fn save(&self) -> Result<(), AppError> {
        let content =
            serde_json::to_string_pretty(&self.items).map_err(|_| AppError::JsonParser)?;

        fs::write(&self.file_path, content).map_err(|_| AppError::FileReader)?;

        Ok(())
    }

    fn add(&mut self, title: String) -> Result<(), AppError> {
        let mut current_max_id: u32 = 0;
        for item in &self.items {
            if item.id > current_max_id {
                current_max_id = item.id;
            }
        }
        // Current code does not reuse old IDs unless items are completely cleared
        // Not optimal, but acceptable for now
        if current_max_id > u32::MAX - 1 {
            return Err(AppError::ListTooLong);
        }

        let new_task = Task {
            id: current_max_id + 1,
            title,
            done: false,
        };

        self.items.push(new_task);

        Ok(())
    }

    fn list(&self) -> String {
        if self.items.is_empty() {
            return "No tasks found".to_string();
        }

        let header = "Task list:\n";
        let body = self
            .items
            .iter()
            .map(|item| format!("{}", item))
            .collect::<Vec<_>>()
            .join("\n");

        format!("{header}{body}")
    }

    fn mark_done(&mut self, task_id: u32) -> Result<Task, AppError> {
        // Don't need `let mut` to mutate task because `task` itself is already `&mut Task`
        // Only realized this after writing more code
        let task = self
            .items
            .iter_mut()
            .find(|item| item.id == task_id)
            .ok_or(AppError::TaskNotFound)?;

        if task.done {
            Err(AppError::NoChanges)
        } else {
            task.done = true;
            Ok(task.clone())
        }
    }

    fn delete(&mut self, task_id: u32) -> Result<u32, AppError> {
        let Some(index) = self.items.iter().position(|item| item.id == task_id) else {
            return Err(AppError::TaskNotFound);
        };

        self.items.remove(index);
        Ok(task_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut manager = TaskManager {
            items: Vec::new(),
            file_path: DEFAULT_FILE_NAME.to_string(),
        };

        assert!(matches!(manager.add("Task 01".to_string()), Ok(_)));
        assert!(manager.list().contains("1. Task 01"));
    }

    #[test]
    fn test_remove_task() {
        let mut manager = TaskManager {
            items: Vec::new(),
            file_path: DEFAULT_FILE_NAME.to_string(),
        };

        assert!(matches!(manager.add("Task 01".to_string()), Ok(_)));
        assert!(matches!(manager.delete(1), Ok(1)));
    }
}
