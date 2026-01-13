pub mod strategies;

use crate::sudoku::Sudoku;

pub trait Strategy {
    fn apply(&self, board: &mut Sudoku) -> bool;
}

pub struct Solver {
    strategies: Vec<Box<dyn Strategy>>,
}

impl Solver {
    pub fn new() -> Self {
        Solver { strategies: vec![] }
    }

    pub fn with_strategy(mut self, strategy: impl Strategy + 'static) -> Self {
        self.strategies.push(Box::new(strategy));
        self
    }

    pub fn solve(&self, board: &mut Sudoku) -> bool {
        loop {
            let mut progress = false;

            for strategy in &self.strategies {
                if strategy.apply(board) {
                    progress = true;
                }
            }

            if board.is_solved() {
                return true;
            }

            if !progress {
                // Could implement back-tracking here, but it feels like cheating.
                return false;
            }
        }
    }
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}
