# Sudoku Solver

A Sudoku solver written in Rust using a strategy-based approach.

## Features

- Strategy pattern for solving techniques
- Currently implemented strategies:
  - Naked Singles

## Usage

```rust
use sudoku_solver::sudoku::Sudoku;
use sudoku_solver::solver::{Solver, strategies::NakedSingles};

let grid = [
    [5, 3, 0, 0, 7, 0, 0, 0, 0],
    [6, 0, 0, 1, 9, 5, 0, 0, 0],
    // ... rest of grid
];

let mut board = Sudoku::from_grid(grid);

let solver = Solver::new()
    .with_strategy(NakedSingles);

if solver.solve(&mut board) {
    println!("Solved!");
    println!("{}", board);
}
```

## Building

```bash
cargo build
```

## Running

```bash
cargo run
```

## License

MIT
