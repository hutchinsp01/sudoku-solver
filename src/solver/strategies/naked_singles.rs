use crate::solver::Strategy;
use crate::sudoku::Sudoku;

pub struct NakedSingles;

impl Strategy for NakedSingles {
    fn apply(&self, board: &mut Sudoku) -> bool {
        let mut progress = false;

        for row in 0..9 {
            for col in 0..9 {
                if board.get(row, col) != 0 {
                    continue;
                }

                let candidates = board.get_candidates(row, col);
                if candidates.count_ones() == 1 {
                    let value = (candidates.trailing_zeros() + 1) as u8;
                    board.set(row, col, value);
                    progress = true;
                }
            }
        }

        progress
    }
}
