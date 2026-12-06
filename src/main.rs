use std::{env, fs, io};
use std::io::Write;
use std::path::{Path, PathBuf};
use serde::Deserialize;

mod schema;

const TEMPLATE: &str = "template.xml";

fn default_version() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
struct Structure {
    #[serde(rename = "@version", default = "default_version")]
    version: u32,
    dirs: Dirs,
    #[serde(default)]
    options: Option<Options>
}

#[derive(Debug, Deserialize)]
struct Options {
    #[serde(rename = "option", default)]
    options: Vec<TemplateOption>
}

#[derive(Debug, Deserialize)]
struct TemplateOption {
    #[serde(rename = "@key")]
    key: String,
    #[serde(rename = "@value")]
    value: String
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

fn read_input(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut input: String = String::new();
    io::stdin().read_line(&mut input)?;

    return Ok(input.trim().to_owned());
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

fn load_structure(template_path: &Path) -> Result<Structure, Box<dyn std::error::Error>> {
    let xml: String = fs::read_to_string(template_path)?;

    schema::validate(&xml).expect("Template validation failed");

    let structure: Structure = quick_xml::de::from_str(&xml)?;

    if !matches!(structure.version, 1 | 2) {
        return Err(format!("Unsupported config version: {}", structure.version).into());
    }

    validate_path(&structure.dirs.name).expect("Invalid path");

    return Ok(structure);
}

fn create_directories(
    root: &Path,
    modules: &[String],
    dirs: &Dirs,
    prefix_ordinal: bool,
    prefix_ordinal_start: usize,
    prefix_ordinal_format: &String
) -> Result<(), Box<dyn std::error::Error>> {
    for (index, module) in modules.iter().enumerate() {
        let module_name: String = if prefix_ordinal {
            format!("{}{module}", prefix_ordinal_format.replace("!ORD", (prefix_ordinal_start + index).to_string().as_str()))
        } else {
            module.clone()
        };

        let base: PathBuf = module_path(root, &module_name, dirs);

        fs::create_dir_all(&base)?;

        println!("Created: {}", base.display());

        for directory in &dirs.directories {
            let path: PathBuf = base.join(&directory.name);

            fs::create_dir_all(&path)?;

            println!("Created: {}", path.display());
        }

    }

    return Ok(());
}

fn module_path(root: &Path, module: &str, dirs: &Dirs) -> PathBuf {
    PathBuf::from(
        dirs.name
            .replace("!ROOT", &root.to_string_lossy())
            .replace("!MODULES", module),
    )
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();

    let template_path = match args.as_slice() {
        [] => PathBuf::from(TEMPLATE),
        [flag, path] if flag == "--template" => {
            PathBuf::from(path)
        }
        [flag] if flag == "--version" => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [flag] if flag == "--help" || flag == "-h" => {
            let executable_path = env::args().nth(0).unwrap();
            let executable_name = Path::new(&executable_path)
                .file_name()
                .unwrap()
                .to_string_lossy();

            println!("Dir-Structure v{}", env!("CARGO_PKG_VERSION"));
            println!("Usage: {} [OPTIONS]", executable_name);
            println!();
            println!("Generate a directory structure from an XML template.");
            println!();
            println!("Options:");
            println!("  --template <file.xml> Use FILE instead of template.xml");
            println!("  --version             Print the program version");
            println!("  -h, --help            Print this help message");
            return Ok(());
        }
        _ => {
            return Err(
                "Usage: dir-structure\n       dir-structure --template <file.xml>".into()
            );
        }
    };

    println!("Reading XML template...");

    let structure: Structure = load_structure(&template_path)?;

    let root_str: String = read_input("Root dir: ")?;
    let root: PathBuf = PathBuf::from(root_str);

    println!("\nModules (exit: #END):");

    let mut modules: Vec<String> = Vec::new();

    loop {
        let module = read_input("> ")?;

        if module == "#END" {
            break;
        }

        if !module.is_empty() {
            modules.push(module);
        }
    }

    println!("\nCreating structure...");

    let prefix_ordinal: bool = structure
        .options
        .as_ref()
        .and_then(|options| {
            options.options.iter().find(|option| option.key == "prefix.ordinal")
        })
        .is_some_and(|option| match option.value.as_str() {
            "true" => true,
            _ => false
        });

    let prefix_ordinal_start: usize = structure
        .options
        .as_ref()
        .and_then(|options| {
            options
                .options
                .iter()
                .find(|option| option.key == "prefix.ordinal.start")
        })
        .and_then(|option| option.value.as_str().parse::<usize>().ok())
        .unwrap_or(0);

    let prefix_ordinal_format: String = structure
        .options
        .as_ref()
        .and_then(|options| {
            options
                .options
                .iter()
                .find(|option| option.key == "prefix.ordinal.format")
        })
        .and_then(|option| Option::from(option.value.clone()))
        .unwrap_or(String::from("!ORD"));

    create_directories(&root, &modules, &structure.dirs, prefix_ordinal, prefix_ordinal_start, &prefix_ordinal_format)?;

    println!("\nDone!");

    return Ok(());
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
