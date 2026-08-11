use regex::Regex;
use std::{collections::HashSet, fmt};

#[derive(PartialEq, Eq, Hash, Copy, Clone)]
pub enum SquareColor {
    Green,
    Yellow,
    Grey,
}

// ######################################################################
// # WORDLE
// ######################################################################

pub struct Wordle {
    pub rows: Vec<WordleRow>,
    pub rules: HashSet<WordleRule>,
}

impl Wordle {
    pub fn new() -> Self {
        let rows: Vec<WordleRow> = Vec::new();
        let rules: HashSet<WordleRule> = HashSet::new();

        Self { rows, rules }
    }

    pub fn get_candidate_words(&self, words: &Vec<String>) -> Vec<String> {
        let candidate_words: Vec<String> = words
            .iter()
            .filter(|&word| self.rules.iter().all(|rule| self.word_filter(word, rule)))
            .cloned()
            .collect();

        candidate_words
    }

    fn word_filter(&self, word: &String, rule: &WordleRule) -> bool {
        let word_chars: Vec<char> = word.chars().collect();
        let target_ch = rule.square.ch;

        match rule.square.color {
            // 1. Green tile: Letter MUST be at exact position
            SquareColor::Green => {
                return word_chars.get(rule.pos) == Some(&target_ch);
            }
            // 2. Yellow tile: Letter MUST be in word, but NOT at this position
            SquareColor::Yellow => {
                let is_at_pos = word_chars.get(rule.pos) == Some(&target_ch);
                let exists_elsewhere = word_chars.contains(&target_ch);
                return !is_at_pos && exists_elsewhere;
            }
            // 3. Gray tile: Letter should not appear (unless present elsewhere as green)
            SquareColor::Grey => {
                if word_chars.contains(&target_ch) {
                    // Check if grey square after green square
                    let green_positions: Vec<usize> = self
                        .rules
                        .iter()
                        .filter(|r| {
                            r.square.color == SquareColor::Green && r.square.ch == target_ch
                        })
                        .map(|r| r.pos)
                        .collect();

                    // Default grey square behavior (no green squares with same letter)
                    if green_positions.len() == 0 {
                        return false;
                    };

                    // If found char in word and square isn't already green
                    // Fall through to true if only found green squares
                    for (i, c) in word_chars.iter().enumerate() {
                        if c == &target_ch && !green_positions.contains(&i) {
                            return false;
                        }
                    }
                }
            }
        }

        true
    }
}

impl fmt::Display for Wordle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut print_rows: String = String::new();
        for row in &self.rows {
            print_rows.push_str(&row.to_string());
            print_rows.push('\n');
        }
        write!(f, "{}", print_rows)
    }
}

// ######################################################################
// # WORDLE ROW
// ######################################################################

#[derive(Clone)]
pub struct WordleRow {
    pub row: Vec<WordleSquare>,
}

impl WordleRow {
    pub fn new_from_str(input: String) -> Self {
        let mut row: Vec<WordleSquare> = Vec::new();
        let input_vec: Vec<&str> = input.rsplit(' ').rev().collect();
        for ch in input_vec {
            // Not in the word
            if ch.len() == 1 {
                let letter = ch.chars().last().unwrap();
                row.push(WordleSquare::new(letter, SquareColor::Grey));
                continue;
            }

            // In word
            let letter_and_symbol: Vec<char> = ch.chars().collect();
            let letter = letter_and_symbol.first().unwrap();
            let symbol = letter_and_symbol.last().unwrap();

            // In correct location
            if *symbol == '*' {
                row.push(WordleSquare::new(*letter, SquareColor::Green))
            }

            // Not in correct location
            if *symbol == '^' {
                row.push(WordleSquare::new(*letter, SquareColor::Yellow))
            }
        }
        Self { row }
    }

    pub fn validate(input: &String) -> bool {
        let reg = Regex::new(r"^([a-zA-Z][\^*]? ){4}([a-zA-Z][\^*]?)$").unwrap();

        reg.is_match(input.as_str())
    }

    pub fn to_string(&self) -> String {
        let mut row: String = String::new();
        for sq in &self.row {
            row.push_str(&sq.to_string());
            row.push(' ');
        }

        row
    }
}

impl fmt::Display for WordleRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

// ######################################################################
// # WORDLE SQUARE
// ######################################################################

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct WordleSquare {
    pub ch: char,
    pub color: SquareColor,
}

impl WordleSquare {
    fn new(ch: char, color: SquareColor) -> Self {
        Self { ch, color }
    }

    fn to_string(&self) -> String {
        let mut output: String = String::new();

        if self.color == SquareColor::Green {
            output = self.ch.to_string();
            output.push('*');
        }

        if self.color == SquareColor::Yellow {
            output = self.ch.to_string();
            output.push('^');
        }

        if self.color == SquareColor::Grey {
            output = self.ch.to_string();
        }

        output
    }
}

impl fmt::Display for WordleSquare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", &self.to_string())
    }
}

// ######################################################################
// # WORDLE RULE
// ######################################################################

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct WordleRule {
    pub pos: usize,
    pub square: WordleSquare,
}

impl WordleRule {
    pub fn new(pos: usize, square: WordleSquare) -> Self {
        Self { pos, square }
    }
}
