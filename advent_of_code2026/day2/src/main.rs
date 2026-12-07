use std::collections::HashMap;
use std::path::Path;
use std::{fs, io};

#[derive(Debug, PartialEq, Eq, Copy, Hash, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn from_char(c: char) -> Option<Waypoint> {
        match c {
            'r' => Some(Waypoint::Red),
            'o' => Some(Waypoint::Orange),
            'y' => Some(Waypoint::Yellow),
            'g' => Some(Waypoint::Green),
            'b' => Some(Waypoint::Blue),
            'v' => Some(Waypoint::Violet),
            _ => None,
        }
    }

    fn index(self) -> u32 {
        self as u32
    }
    fn steps_to(self, dest: Waypoint) -> u32 {
        let steps = (dest.index() + 6 - self.index()) % 6;
        if steps == 0 { 6 } else { steps }
    }
}

fn main() -> io::Result<()> {
    println!("Solving Advent of Code puzzle !");

    let file_path = Path::new("data/data.txt");
    let file_content = fs::read_to_string(file_path);
    let mut occourence_dictionary: HashMap<Waypoint, u32> = HashMap::new();

    let mut current_waypoint: Waypoint = Waypoint::Red;
    let mut total_steps_counter: u32 = 0;
    let mut lowest_encountered_index: u32 = 6;

    println!("The file content is: \n{file_content:?}");

    let content = match file_content {
        Ok(content) => content,
        Err(_) => panic!("cooked file"),
    };

    for character in content.chars() {
        if character.is_whitespace() {
            continue;
        }

        let destination = match Waypoint::from_char(character) {
            Some(waypoint) => waypoint,
            None => panic!("unknown character {character:?}"),
        };

        total_steps_counter += current_waypoint.steps_to(destination);
        *occourence_dictionary.entry(destination).or_insert(0) += 1;
        current_waypoint = destination;
    }

    println!("Total number of steps taken are: {total_steps_counter}");

    let mut longest_path_steps: u32 = 0;

    for key in occourence_dictionary.keys() {
        println!(
            "There are {:?} entries of {key:?}",
            occourence_dictionary[key]
        );

        longest_path_steps += occourence_dictionary[key] * 6;

        if *key != Waypoint::Red && key.index() < lowest_encountered_index {
            lowest_encountered_index = key.index();
        }
    }

    longest_path_steps -= 6 - lowest_encountered_index;
    println!("The longest path is {longest_path_steps}");
    Ok(())
}
