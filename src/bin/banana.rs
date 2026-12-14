#![allow(unused_variables)]
#![allow(dead_code)]

use wks::expand_home;
use wks::prelude::*;

const DATA_FILE: &str = "/home/axlefublr/.local/share/magazine/I";

fn main() -> Result<()> {
    let pwd = env::current_dir().unwrap();
    let data = parse_data();
    if let Some(destination) = data.get(&pwd.clone().into_string().unwrap()) {
        let destination = destination.trim_end_matches('/');
        println!("{destination}");
    } else {
        let basename = pwd
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let mut pwd = pwd;
        if !pwd.pop() {
            return Ok(());
        };
        if let Some(destination) = data.get(&format!("{}/", pwd.display())) {
            if destination.ends_with('/') {
                println!("{}{}", destination, basename);
            } else {
                println!("{destination}");
            }
        }
    };
    Ok(())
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
