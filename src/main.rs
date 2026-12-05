use std::{fs, io};

fn read_input() -> String {
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Failed to read input");

    return input.trim().to_string();
}

fn resolve_path(pattern: &str, root: &str, module: &str) -> String {
    return pattern
        .replace("!ROOT", root)
        .replace("!MODULES", module);

}

fn create_directories(root: &str, modules: &[String]) {
    for module in modules {
        let base = resolve_path("!ROOT/!MODULES", root, module);

        fs::create_dir_all(&base).expect("Failed to create directory");

        println!("Created: {base}");
    }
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

    create_directories(&root, &modules);

    println!("Done.");
}
