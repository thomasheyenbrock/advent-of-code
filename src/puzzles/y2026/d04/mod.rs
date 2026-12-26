use crate::puzzles::Solver;

pub fn get_solver() -> Solver {
    solver
}

const INPUT: &str = include_str!("input.txt");

#[derive(Clone, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Barcode {
    code: Vec<Option<Color>>,
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        let code = value
            .chars()
            .map(|c| match c {
                'r' => Some(Color::Red),
                'o' => Some(Color::Orange),
                'y' => Some(Color::Yellow),
                'g' => Some(Color::Green),
                'b' => Some(Color::Blue),
                'v' => Some(Color::Violet),
                '?' => None,
                _ => panic!("Unknown char {c}"),
            })
            .collect::<Vec<_>>();
        Self { code }
    }
}

impl Barcode {
    fn repeating_sequence(&self) -> Vec<Option<Color>> {
        for i in 1..self.code.len() {
            if let Some(code) = self.repeating_sequence_of_length(i) {
                return code;
            }
        }
        return self.code.clone();
    }

    fn repeating_sequence_of_length(&self, len: usize) -> Option<Vec<Option<Color>>> {
        let mut code = vec![];

        for i in 0..len {
            let mut candidate = &self.code[i];

            let mut j = i + len;
            while j < self.code.len() {
                let new_candidate = &self.code[j];
                match (candidate, new_candidate) {
                    (Some(a), Some(b)) if a != b => return None,
                    (None, Some(_)) => candidate = new_candidate,
                    _ => {}
                }

                j += len;
            }

            code.push(candidate.clone());
        }

        Some(code)
    }
}

fn solver() -> (String, String) {
    let barcodes = INPUT.lines().map(Barcode::from).collect::<Vec<_>>();

    let mut instructions_sum = 0;
    for barcode in barcodes.iter() {
        instructions_sum += barcode.repeating_sequence().len();
    }

    let long_barcode = Barcode::from(INPUT.lines().collect::<Vec<_>>().join("").as_str());
    let instructions = long_barcode.repeating_sequence().len();

    (instructions_sum.to_string(), instructions.to_string())
}
