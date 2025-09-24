use std::io::{self, Write};
use toudou_core::{Task, add_task, edit_task, view_tasks};

fn main() {
    let mut tasks: Vec<Task> = Vec::new();

    loop {
        show_intro();
        let mut user_input_action = String::new();
        io::stdin()
            .read_line(&mut user_input_action)
            .expect("Failed to read the user input");

        let input: u32 = match user_input_action.trim().parse() {
            Ok(i) => i,
            Err(_) => {
                println!("Invalid input. Please enter a number between 1 and 4.");
                continue;
            }
        };
        match input {
            1 => view_tasks(&tasks),
            2 => add_task(&mut tasks),
            3 => edit_task(&mut tasks),
            4 => break,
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
