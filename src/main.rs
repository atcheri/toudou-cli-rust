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
            1 => view_todos(&tasks),
            2 => add_todo(&mut tasks),
            3 => {
                println!("Edit a todo");
            }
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
    println!("\n\n====================== RUST TODO CLI ======================\n\n");
    println!("Press a number between 1 and 4");
    println!("1. View all todos");
    println!("2. Add a todo");
    println!("3. Edit a todo");
    println!("4. Exit program");
}

fn view_todos(tasks: &Vec<Task>) {
    if tasks.len() == 0 {
        println!("No tasks. Please create one by selecting 1.");
        return;
    }

    for (index, task) in tasks.iter().enumerate() {
        println!(
            "
        Task {index}: [ {} ] {}
        ",
            if task.is_completed { "✅" } else { "" },
            task.task,
        );
    }
}

fn add_todo(tasks: &mut Vec<Task>) {
    println!(" > ");
    io::stdout().flush().expect("Failed to clear the shell");

    let mut task_input = String::new();
    io::stdin()
        .read_line(&mut task_input)
        .expect("Failed to read the task input");

    tasks.push(Task {
        task: task_input,
        is_completed: false,
    });
}
