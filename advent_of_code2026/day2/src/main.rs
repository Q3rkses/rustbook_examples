use std::collections::HashMap;
use std::path::Path;
use std::{fs, io};

#[derive(Debug, PartialEq, Eq, Hash)]
enum Waypoint {
    Red = 1,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn cycle_forward(&mut self, destination_waypoint: &Waypoint) -> u32 {
        let current_waypoint: &mut Waypoint = self;
        let mut current_counter: u32 = 0;

        while current_waypoint != destination_waypoint || current_counter == 0 {
            match *current_waypoint {
                Waypoint::Red => {
                    *current_waypoint = Waypoint::Orange;
                    println!(" to {current_waypoint:?}");
                }

                Waypoint::Orange => {
                    println!("Traversed from {current_waypoint:?}");
                    *current_waypoint = Waypoint::Yellow;
                    println!("to {current_waypoint:?}");
                }

                Waypoint::Yellow => {
                    println!("Traversed from {current_waypoint:?}");
                    *current_waypoint = Waypoint::Green;
                    println!("to {current_waypoint:?}");
                }

                Waypoint::Green => {
                    println!("Traversed from {current_waypoint:?}");
                    *current_waypoint = Waypoint::Blue;
                    println!("to {current_waypoint:?}");
                }

                Waypoint::Blue => {
                    println!("Traversed from {current_waypoint:?}");
                    *current_waypoint = Waypoint::Violet;
                    println!("to {current_waypoint:?}");
                }

                Waypoint::Violet => {
                    println!("Traversed from {current_waypoint:?}");
                    *current_waypoint = Waypoint::Red;
                    println!("to {current_waypoint:?}");
                }
            }
            current_counter += 1;
        }
        current_counter
    }
}

fn main() -> io::Result<()> {
    println!("Solving Advent of Code puzzle !");

    let file_path = Path::new("data/data.txt");
    let file_content = fs::read_to_string(file_path);
    let mut occourence_dictionary: HashMap<Waypoint, u32> = HashMap::new();

    println!("The file content is: \n{file_content:?}");

    let content = match file_content {
        Ok(content) => content,
        Err(_) => panic!("cooked file"),
    };

    let mut current_waypoint: Waypoint = Waypoint::Red;
    let mut total_steps_counter: u32 = 0;

    for character in content.chars() {
        match character {
            'r' => {
                let destination_waypoint: Waypoint = Waypoint::Red;
                *occourence_dictionary.entry(Waypoint::Red).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }
            'o' => {
                let destination_waypoint: Waypoint = Waypoint::Orange;
                *occourence_dictionary.entry(Waypoint::Orange).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }
            'y' => {
                let destination_waypoint: Waypoint = Waypoint::Yellow;
                *occourence_dictionary.entry(Waypoint::Yellow).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }
            'g' => {
                let destination_waypoint: Waypoint = Waypoint::Green;
                *occourence_dictionary.entry(Waypoint::Green).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }
            'b' => {
                let destination_waypoint: Waypoint = Waypoint::Blue;
                *occourence_dictionary.entry(Waypoint::Blue).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }
            'v' => {
                let destination_waypoint: Waypoint = Waypoint::Violet;
                *occourence_dictionary.entry(Waypoint::Violet).or_insert(0) += 1;
                total_steps_counter += current_waypoint.cycle_forward(&destination_waypoint);
            }

            '\n' => (),

            _ => panic!("Unknown Character Encountered"),
        };
    }

    println!("Total number of steps taken are: {total_steps_counter}");

    let mut longest_path_steps: u32 = 0;

    for key in occourence_dictionary.keys() {
        println!(
            "There are {:?} entries of {key:?}",
            occourence_dictionary[key]
        );

        longest_path_steps += occourence_dictionary[key] * 6
    }

    longest_path_steps = longest_path_steps - 5;
    println!("The longest path is {longest_path_steps}");
    Ok(())
}
