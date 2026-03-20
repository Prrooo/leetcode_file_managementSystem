use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::Path;

const FILE: &str = ".project_manager.json";
const CONFIG_FILE: &str = "user_config.toml";

#[derive(Deserialize, Debug)]
struct Config {
    ignore: Ignore,
}

#[derive(Serialize, Deserialize, Debug)]
struct Ignore {
    files: Vec<String>,
}

fn load_config() -> HashSet<String> {
    let content = fs::read_to_string(CONFIG_FILE).unwrap();
    let ignore_file: Config = toml::from_str(&content).unwrap();
    ignore_file.ignore.files.into_iter().collect()
}

fn init_config() {
    let content = r#"
    [ignore]
    files = [".env", ".gitignore", "target", "node_modules",".gitignore",".git"]
    "#;
    fs::write(CONFIG_FILE, content).unwrap();
    println!("created Config file...");
}

fn writeinto_file(
    project_dir: &Path,
    ignore_file: &HashSet<String>,
    file_map: &mut HashMap<String, String>,
) {
    for entry in fs::read_dir(project_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        if ignore_file.contains(name) {
            continue;
        }
        if entry.path().is_dir() {
            writeinto_file(&entry.path(), ignore_file, file_map);
        } else {
            let path = entry.path();
            let full_path = path.display().to_string();
            let curr_date = chrono::Local::now().date_naive();
            if name.contains("easy") {
                file_map.insert(full_path, format!("{},{}", "1", curr_date));
            } else if name.contains("mid") || name.contains("medium") {
                file_map.insert(full_path, format!("{},{}", "2", curr_date));
            } else if name.contains("hard") {
                file_map.insert(full_path, format!("{},{}", "3", curr_date));
            } else {
                file_map.insert(full_path, format!("{},{}", "0", curr_date));
            }
        }
    }
}

fn initialize_project(project_dir: &str) {
    // function to initialize a project in the given directory
    let root_path = Path::new(project_dir);
    let full_path = root_path.join(FILE);
    println!("Creating file at: {:?}", full_path);

    // check if the directory exists
    if full_path.exists() {
        println!("Project already initialized at: {:?}", full_path);
        return;
    }

    // create config_file if don't exists
    if !Path::new(CONFIG_FILE).exists() {
        init_config();
    }

    // load config_file in ignore_file
    let ignore_file = load_config();

    // store all file path and priority in file_map
    let mut file_map: HashMap<String, String> = HashMap::new();
    writeinto_file(root_path, &ignore_file, &mut file_map);

    // write data in .project_manager.json file
    let json_data = serde_json::to_string_pretty(&file_map).unwrap();
    fs::write(full_path, json_data).unwrap();
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let first_arg: Option<&String> = args.get(0);
    match first_arg {
        Some(arg) if arg.to_lowercase() == "init" => {
            let project_dir = args.get(1).map(|s| s.as_str()).unwrap_or(".");
            println!("Initializing... {}", project_dir);
            initialize_project(project_dir);
        }
        Some(arg) => println!("command not recognized: {}", arg),
        None => println!("No arguments provided."),
    }
}
