use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

const KEY_SIZE: i16 = 100; // 0 to 99 = 100 digits

#[derive(Debug, PartialEq)]
enum Motion {
    L,
    R,
}

#[derive(Debug, PartialEq)]
struct Click {
    rotation: Motion,
    number: i16,
}

impl Click {
    fn calc_rotation(&self, num: &i16) -> i16 {
        let temp: i16 = *num;
        match self.rotation {
            Motion::L => temp - self.number,
            Motion::R => temp + self.number,
        }
    }

    fn parse(input: impl std::io::Read) -> Result<Vec<Click>, String> {
        let mut reader = BufReader::new(input);
        let mut line = String::new();
        let mut temp: Vec<Click> = Vec::new();

        while reader
            .read_line(&mut line)
            .expect("Error while reading a line")
            > 0
        {
            if line.trim().is_empty() {
                line.clear();
                continue;
            }

            temp.push(Click {
                rotation: match &line[0..1] {
                    "L" => Motion::L,
                    "R" => Motion::R,
                    _ => return Err("Unknown Motion!".to_string()),
                },
                number: line[1..].trim().parse::<i16>().expect("Invalid number!"),
            });
            line.clear();
        }
        Ok(temp)
    }
}

fn count_zero(clicks: &Vec<Click>) -> i16 {
    let mut counter: i16 = 50;
    let mut real_counter = 0;

    // const INPUT: &str = include_str!("../input.txt"); <-- I could use that, however I think that
    // would be too easy...
    for c in clicks {
        counter = c.calc_rotation(&counter).rem_euclid(KEY_SIZE);

        if counter == 0 {
            real_counter += 1;
        }
    }
    real_counter
}
fn main() {
    let file = File::open("input.txt").expect("Could not open the file!");
    let clicks: Vec<Click> = Click::parse(file).expect("Error while parsing!");

    let real_counter = count_zero(&clicks);
    println!("{real_counter}");
}

#[cfg(test)]
mod tests;
