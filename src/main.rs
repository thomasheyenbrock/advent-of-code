mod cli;
mod puzzles;

fn main() {
    let puzzles = cli::parse_args();

    for puzzle in puzzles {
        puzzle.solve();
    }
}
