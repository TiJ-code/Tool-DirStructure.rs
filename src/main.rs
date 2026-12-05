use std::io;

fn read_input() -> String {
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Failed to read input");

    return input.trim().to_string();
}

fn main() {
    println!("Root dir:");
    let root = read_input();

    println!("\nModules (exit: #END):");

    let mut modules = Vec::new();

    loop {
        let module = read_input();

        if module == "#END" {
            break;
        }

        modules.push(module);
    }

    println!("\nCreating structure...");
    println!("Root: {root}");
    println!("Modules:");

    for module in &modules {
        println!("- {module}");
    }
}
