#[derive(Debug, Clone)]
pub struct Sudoku {
    board: [[u8; 9]; 9],
    rows: [u16; 9],
    cols: [u16; 9],
    boxes: [u16; 9],
    candidates: [[u16; 9]; 9],
}

impl Sudoku {
    const ALL_CANDIDATES: u16 = (1 << 9) - 1;

    pub fn new() -> Self {
        Sudoku {
            board: [[0; 9]; 9],
            rows: [0; 9],
            cols: [0; 9],
            boxes: [0; 9],
            candidates: [[Self::ALL_CANDIDATES; 9]; 9],
        }
    }

    pub fn from_grid(grid: [[u8; 9]; 9]) -> Self {
        let mut sudoku = Self::new();
        for row in 0..9 {
            for col in 0..9 {
                let value = grid[row][col];
                if value != 0 {
                    sudoku.set(row, col, value);
                }
            }
        }
        sudoku
    }

    pub fn get(&self, row: usize, col: usize) -> u8 {
        self.board[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: u8) {
        let mask = 1u16 << (value - 1);
        self.board[row][col] = value;
        self.rows[row] |= mask;
        self.cols[col] |= mask;
        self.boxes[Self::box_index(row, col)] |= mask;

        self.candidates[row][col] = 0;

        self.remove_candidate_from_peers(row, col, value);
    }

    pub fn clear(&mut self, row: usize, col: usize) {
        let value = self.board[row][col];
        if value == 0 {
            return;
        }

        let mask = 1u16 << (value - 1);
        self.board[row][col] = 0;
        self.rows[row] &= !mask;
        self.cols[col] &= !mask;
        self.boxes[Self::box_index(row, col)] &= !mask;

        self.recalculate_candidates(row, col);
    }

    pub fn is_valid_placement(&self, row: usize, col: usize, value: u8) -> bool {
        let mask = 1u16 << (value - 1);
        let box_idx = Self::box_index(row, col);
        (self.rows[row] & mask) == 0
            && (self.cols[col] & mask) == 0
            && (self.boxes[box_idx] & mask) == 0
    }

    pub fn get_candidates(&self, row: usize, col: usize) -> u16 {
        self.candidates[row][col]
    }

    pub fn has_candidate(&self, row: usize, col: usize, value: u8) -> bool {
        self.candidates[row][col] & (1 << (value - 1)) != 0
    }

    pub fn candidate_count(&self, row: usize, col: usize) -> u32 {
        self.candidates[row][col].count_ones()
    }

    pub fn remove_candidate(&mut self, row: usize, col: usize, value: u8) {
        self.candidates[row][col] &= !(1 << (value - 1));
    }

    pub fn is_solved(&self) -> bool {
        self.rows.iter().all(|&r| r == Self::ALL_CANDIDATES)
    }

    fn box_index(row: usize, col: usize) -> usize {
        (row / 3) * 3 + (col / 3)
    }

    fn remove_candidate_from_peers(&mut self, row: usize, col: usize, value: u8) {
        let mask = !(1u16 << (value - 1));

        for c in 0..9 {
            self.candidates[row][c] &= mask;
        }

        for r in 0..9 {
            self.candidates[r][col] &= mask;
        }

        let box_start_row = (row / 3) * 3;
        let box_start_col = (col / 3) * 3;
        for r in box_start_row..box_start_row + 3 {
            for c in box_start_col..box_start_col + 3 {
                self.candidates[r][c] &= mask;
            }
        }
    }

    fn recalculate_candidates(&mut self, row: usize, col: usize) {
        self.candidates[row][col] = self.calculate_candidates(row, col);

        for c in 0..9 {
            if self.board[row][c] == 0 {
                self.candidates[row][c] = self.calculate_candidates(row, c);
            }
        }

        for r in 0..9 {
            if self.board[r][col] == 0 {
                self.candidates[r][col] = self.calculate_candidates(r, col);
            }
        }

        let box_start_row = (row / 3) * 3;
        let box_start_col = (col / 3) * 3;
        for r in box_start_row..box_start_row + 3 {
            for c in box_start_col..box_start_col + 3 {
                if self.board[r][c] == 0 {
                    self.candidates[r][c] = self.calculate_candidates(r, c);
                }
            }
        }
    }

    fn calculate_candidates(&self, row: usize, col: usize) -> u16 {
        if self.board[row][col] != 0 {
            return 0;
        }
        let used = self.rows[row] | self.cols[col] | self.boxes[Self::box_index(row, col)];
        !used & Self::ALL_CANDIDATES
    }
}

impl std::fmt::Display for Sudoku {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..9 {
            if row % 3 == 0 && row != 0 {
                writeln!(f, "------+-------+------")?;
            }
            for col in 0..9 {
                if col % 3 == 0 && col != 0 {
                    write!(f, "| ")?;
                }
                let val = self.board[row][col];
                if val == 0 {
                    write!(f, ". ")?;
                } else {
                    write!(f, "{} ", val)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}


