use std::io;


fn main() {
   let mut tasks : Vec<String> = Vec::new();
   loop {
    println!("\n=== To-Do List ===");
    println!("1. Add task");
    println!("2. List tasks");
    println!("3. Exit");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read input");
    let choice = choice.trim();

    match choice {
        "1" => {
            println!("Enter a task");
            let mut task = String::new();
            io::stdin().read_line(&mut task).expect("Failed to read task");
        }
        "2" => {
            println!("\nYour tasks:");
            for(i, task) in tasks.iter().enumerate() {
                println!("{}: {}", i+1, task);
            }
        }
        "3" => {
            println!("Goodbye!");
            break;
        }
        _=>println!("Invalid option, try again"),
    }

   }
}
