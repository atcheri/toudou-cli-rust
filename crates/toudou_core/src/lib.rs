use std::io::{self, Write};

#[derive(Debug, Clone)]
pub struct Task {
    pub task: String,
    pub is_completed: bool,
}

pub fn view_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks. Please create one by selecting 1.");
        return;
    }
    for (index, task) in tasks.iter().enumerate() {
        let i = index + 1;
        println!(
            "Task {}: [ {} ] {}\n",
            i,
            if task.is_completed { "✅" } else { "" },
            task.task,
        );
    }
}

pub fn add_task(tasks: &mut Vec<Task>) {
    println!("Add a new task");
    print!(" > ");
    io::stdout().flush().expect("Failed to clear the shell");

    let mut task_input = String::new();
    io::stdin()
        .read_line(&mut task_input)
        .expect("Failed to read the task input");

    tasks.push(Task {
        task: task_input.trim().to_string(),
        is_completed: false,
    });
}

pub fn edit_task(tasks: &mut Vec<Task>) {
    print!(" > ");
    io::stdout().flush().expect("Failed to clear the shell");

    let mut task_input = String::new();
    io::stdin()
        .read_line(&mut task_input)
        .expect("Failed to read the task input");

    match task_input.trim().parse::<usize>() {
        Ok(i) => {
            if i == 0 || i > tasks.len() {
                println!("task with id {} not found", i);
                return;
            }

            tasks[i - 1].is_completed = !tasks[i - 1].is_completed;
        }
        Err(error) => eprintln!("Error: could not edit the task"),
    }
}
