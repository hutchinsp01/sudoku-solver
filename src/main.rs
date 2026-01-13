use sudoku_solver::sudoku::Sudoku;
use sudoku_solver::solver::{Solver, strategies::NakedSingles};

fn main() {
    // Complete sudoku with one missing digit (bottom-right corner)
    let grid = [
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],

        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],

        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
    ];

    let mut board = Sudoku::from_grid(grid);
    println!("{}", board);

    let solver = Solver::new()
        .with_strategy(NakedSingles);

    if solver.solve(&mut board) {
        println!("\nSolved!");
        println!("{}", board);
    } else {
        println!("\nFailed to solve");
    }
}
