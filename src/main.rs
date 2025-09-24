use std::io::{self, Write};

#[derive(Debug)]
struct Task {
    task: String,
    is_completed: bool,
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();

    loop {
        show_intro();
        let mut user_input_action = String::new();
        io::stdin()
            .read_line(&mut user_input_action)
            .expect("Failed to read the user input");

        let input = user_input_action.trim().parse().expect("Invalid input.");
        match input {
            1 => view_tasks(&tasks),
            2 => add_task(&mut tasks),
            3 => edit_task(&mut tasks),
            4 => {
                println!("Exit program");
            }
            _ => {
                println!("Invalid input. Please enter a number between 1 and 4.")
            }
        };
    }
}

fn show_intro() {
    println!("\n\n====================== RUST TASK CLI ======================\n\n");
    println!("Press a number between 1 and 4");
    println!("1. View all tasks");
    println!("2. Add a task");
    println!("3. Mark a task as completed, or uncompleted");
    println!("4. Exit program");
}

fn view_tasks(tasks: &Vec<Task>) {
    if tasks.len() == 0 {
        println!("No tasks. Please create one by selecting 1.");
        return;
    }

    for (index, task) in tasks.iter().enumerate() {
        let i = index + 1;
        println!(
            "
        Task {i}: [ {} ] {}
        ",
            if task.is_completed { "✅" } else { "" },
            task.task,
        );
    }
}

fn add_task(tasks: &mut Vec<Task>) {
    println!(" > ");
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

fn edit_task(tasks: &mut Vec<Task>) {
    println!(" > ");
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
