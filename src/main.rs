use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

const KEY_SIZE: i16 = 100; // 0 to 99 = 100 digits

struct Click {
    // true: L; false: R
    rotation: bool,
    number: i16,
}

impl Click {
    fn calc_rotation(c: &Click, num: &i16) -> i16 {
        let temp: i16 = *num;
        match c.rotation {
            true => temp - c.number,
            false => temp + c.number,
        }
    }

    fn parse(file: File) -> Result<Vec<Click>, String> {
        let mut reader = BufReader::new(file);
        let mut line = String::new();
        let mut temp: Vec<Click> = Vec::new();

        while reader
            .read_line(&mut line)
            .expect("Error while reading a line")
            > 0
        {
            temp.push(Click {
                rotation: if &line[0..1] == "L" { true } else { false }, // this can break!
                number: line[1..]
                    .trim()
                    .parse::<i16>()
                    .expect("Error while reading a line!"),
            });
            line.clear();
        }
        Ok(temp)
    }
}

fn main() {
    // const INPUT: &str = include_str!("../input.txt"); <-- I could use that, however I think that
    // would be too easy...
    let mut counter: i16 = 50;
    let mut real_counter = 0;

    let file = File::open("input.txt").expect("Could not open the file!");
    let clicks: Vec<Click> = Click::parse(file).expect("Error while parsing!");
    for c in clicks {
        counter = Click::calc_rotation(&c, &counter).rem_euclid(KEY_SIZE);

        if counter == 0 {
            real_counter += 1;
        }
    }
    println!("{real_counter}");
}
