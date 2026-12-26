use std::collections::HashSet;

use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

struct Microwave {
    buttons: Vec<Button>,
}

impl From<&str> for Microwave {
    fn from(value: &str) -> Self {
        Self {
            buttons: value
                .trim()
                .split(" ")
                .map(Button::from)
                .collect::<Vec<_>>(),
        }
    }
}

impl Microwave {
    fn presses(&self, start: u64, n: usize) -> HashSet<u64> {
        let mut result = HashSet::new();

        if n == 0 {
            result.insert(start);
        } else {
            for button in self.buttons.iter() {
                result.extend(self.presses(button.press(start), n - 1));
            }
        }

        result
    }
}

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        if &value[0..1] != "[" || &value[value.len() - 1..value.len()] != "]" {
            panic!("Unknown button {value}")
        }
        let inner = &value[1..value.len() - 1];

        if inner == "oct" {
            return Self::Octal;
        } else if inner == "bksp" {
            return Self::Backspace;
        } else if let Ok(n) = inner.parse::<u64>() {
            return Self::Append(n);
        } else if &inner[0..1] == "*" {
            if let Ok(n) = inner[1..].parse::<u64>() {
                return Self::Multiply(n);
            }
        } else if &inner[0..1] == "/" {
            if let Ok(n) = inner[1..].parse::<u64>() {
                return Self::Divide(n);
            }
        }

        let mut iter = inner.split("->");
        let from = iter.next().and_then(|n| n.parse::<u64>().ok());
        let to = iter.next().and_then(|n| n.parse::<u64>().ok());
        match (from, to) {
            (Some(from), Some(to)) => return Self::Replace(from, to),
            _ => {}
        }

        panic!("Unknown button {value}")
    }
}

impl Button {
    fn press(&self, n: u64) -> u64 {
        let result = match self {
            Button::Append(m) => n * 10 + m,
            Button::Multiply(m) => n * m,
            Button::Divide(m) => n / m,
            Button::Replace(from, to) => n
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<u64>()
                .unwrap(),
            Button::Octal => format!("{n:o}").parse::<u64>().unwrap(),
            Button::Backspace => n / 10,
        };
        if result >= 10000 { n } else { result }
    }
}

fn solver() -> (String, String) {
    let microwave = Microwave::from(INPUT);

    let three_presses = microwave.presses(0, 3);

    let mut all_nums = HashSet::from([0]);
    loop {
        let mut new_nums = HashSet::new();

        for start in all_nums.iter() {
            new_nums.extend(microwave.presses(*start, 1));
        }

        new_nums = new_nums
            .difference(&all_nums)
            .map(ToOwned::to_owned)
            .collect::<HashSet<_>>();
        if new_nums.is_empty() {
            break;
        }

        all_nums.extend(new_nums);
    }

    (
        three_presses.iter().sum::<u64>().to_string(),
        all_nums.iter().sum::<u64>().to_string(),
    )
}
