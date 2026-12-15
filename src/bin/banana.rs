#![allow(unused_variables)]
#![allow(dead_code)]

use wks::expand_home;
use wks::prelude::*;

const DATA_FILE: &str = "/home/axlefublr/.local/share/magazine/I";

fn main() -> Result<()> {
    let pwd = env::var("PWD").unwrap();
    let data = parse_data();
    if let Some(target) = resolve_dir_rec(&data, pwd.clone(), pwd) {
        println!("{target}")
    }
    Ok(())
}

fn resolve_dir_rec(data: &HashMap<String, String>, true_origin: String, origin: String) -> Option<String> {
    let target = resolve_dir(data, origin)?;
    if target == true_origin {
        None
    } else if PathBuf::from(&target).exists() {
        Some(target)
    } else {
        Some(resolve_dir_rec(data, true_origin, target)?)
    }
}

fn resolve_dir(data: &HashMap<String, String>, origin: String) -> Option<String> {
    if let Some(destination) = data.get(&origin) {
        let destination = destination.trim_end_matches('/');
        Some(destination.to_owned())
    } else {
        let pwd = PathBuf::from(&origin);
        let basename = pwd
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let mut pwd = pwd;
        if !pwd.pop() {
            return None;
        }
        if let Some(destination) = data.get(&format!("{}/", pwd.display())) {
            if destination.ends_with('/') {
                Some(format!("{}{}", destination, basename))
            } else {
                Some(destination.to_owned())
            }
        } else {
            None
        }
    }
}

fn parse_data() -> HashMap<String, String> {
    let data = fs::read_to_string(DATA_FILE).unwrap();
    let mut map = HashMap::new();
    for line in data.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        let segments: Vec<&str> = trimmed.split('→').collect();
        let seglen = segments.len();
        if seglen < 2 {
            continue;
        }
        map.insert(
            expand_home(segments[seglen - 1].trim()),
            expand_home(segments[0].trim()),
        );
        let mut previous_segment: Option<String> = None;
        for item in segments {
            let item = expand_home(item.trim());
            if let Some(previous_segment) = previous_segment.take() {
                map.insert(previous_segment, item.clone());
            }
            previous_segment = Some(item);
        }
    }
    map
}
