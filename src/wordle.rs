use regex::Regex;
use std::{collections::HashSet, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SquareColor {
    Green,
    Yellow,
    Grey,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct WordleRule {
    pub pos: usize,
    pub square: WordleSquare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WordleSquare {
    pub ch: char,
    pub color: SquareColor,
}

pub struct WordleRow {
    pub row: Vec<WordleSquare>,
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
}

impl fmt::Display for WordleRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut row: String = String::new();
        for sq in &self.row {
            row.push_str(&sq.to_string());
            row.push(' ');
        }
        write!(f, "{}", row)
    }
}

impl WordleRule {
    pub fn new(pos: usize, square: WordleSquare) -> Self {
        Self { pos, square }
    }
}

pub struct WordleRuleList {
    pub rules: HashSet<WordleRule>,
}

impl WordleRuleList {
    pub fn new() -> Self {
        let rules: HashSet<WordleRule> = HashSet::new();
        Self { rules }
    }

    pub fn add_rule(&mut self, new_rule: WordleRule) {
        // If no rule currently exists for character
        if !self.rules.iter().any(|r| r.square.ch == new_rule.square.ch) {
            self.rules.insert(new_rule);
            return;
        }

        // Existing Green or Yellow Square
        if let Some(_) = self.rules.iter().find(|r| {
            let is_same_ch: bool = r.square.ch == new_rule.square.ch;
            let is_color_correct: bool =
                r.square.color == SquareColor::Green || r.square.color == SquareColor::Yellow;

            is_same_ch && is_color_correct
        }) {
            // Add rule if new rule is green or yellow
            if new_rule.square.color != SquareColor::Grey {
                self.rules.insert(new_rule);
            }
            // Do not add if grey
        }
    }
}
