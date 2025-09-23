use std::io;

fn main() {
    show_intro();

    let mut user_input_action = String::new();
    io::stdin()
        .read_line(&mut user_input_action)
        .expect("Failed to read the user input");

    let input = user_input_action.trim().parse().expect("Invalid input.");

    match input {
        1 => {
            println!("View todos");
        }
        2 => {
            println!("Add a todo");
        }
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

fn show_intro() {
    println!("\n\n====================== RUST TODO CLI ======================\n\n");
    println!("Press a number between 1 and 4");
    println!("1. View all todos");
    println!("2. Add a todo");
    println!("3. Edit a todo");
    println!("4. Exit program");
}
