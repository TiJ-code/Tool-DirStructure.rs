mod schema;

use std::{fs, io};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Structure {
    dirs: Dirs,
}

#[derive(Debug, Deserialize)]
struct Dirs {
    #[serde(rename="@name")]
    name: String,
    #[serde(rename="dir")]
    directories: Vec<Directory>,
}

#[derive(Debug, Deserialize)]
struct Directory {
    #[serde(rename="@name")]
    name: String,
}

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

fn create_directories(root: &str, modules: &[String], dirs: &Dirs) {
    for module in modules {
        let base = resolve_path("!ROOT/!MODULES", root, module);

        fs::create_dir_all(&base).expect("Failed to create directory");

        println!("Created: {base}");

        for directory in &dirs.directories {
            let path = format!("{base}/{}", directory.name);

            fs::create_dir_all(&path).expect("Failed to create directory");

            println!("Created: {path}");
        }
    }
}

fn validate_path(pattern: &str) -> Result<(), String> {
    let root_position = pattern.find("!ROOT");
    let modules_position = pattern.find("!MODULES");

    let Some(root_position) = root_position else {
        return Err("Path must contain !ROOT".to_string());
    };

    let Some(modules_position) = modules_position else {
        return Err("Path must contain !MODULES".to_string());
    };

    if root_position > modules_position {
        return Err("!ROOT must come before !MODULES".to_string());
    }

    return Ok(());
}

fn main() {
    print!("\nReading XML configuration...");

    let xml = fs::read_to_string("template.xml")
        .expect("Failed to read template.xml");

    schema::validate(&xml).expect("Template validation failed");

    let structure: Structure = quick_xml::de::from_str(&xml)
        .expect("Failed to parse template.xml");

    validate_path(&structure.dirs.name).expect("Invalid path");

    println!(" Done.");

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

    println!("Base path: {}", structure.dirs.name);

    println!("\nCreating structure...");

    create_directories(&root, &modules, &structure.dirs);

    println!("Done.");
}
