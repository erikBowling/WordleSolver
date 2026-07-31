use regex::Regex;
use std::fmt;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct WordleRule {
    pub pos: usize,
    pub square: WordleSquare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WordleSquare {
    pub ch: char,
    pub is_correct: bool,
    pub is_in_word: bool,
}

pub struct WordleRow {
    pub row: Vec<WordleSquare>,
}

impl WordleSquare {
    fn new(c: char, correct: bool, in_word: bool) -> Self {
        let ch: char = c;
        let is_correct: bool = correct;
        let is_in_word: bool = in_word;

        Self {
            ch,
            is_correct,
            is_in_word,
        }
    }

    fn to_string(&self) -> String {
        let mut output: String = String::new();

        // If is correct
        if self.is_correct {
            output = self.ch.to_string();
            output.push('*');
        }

        if !self.is_correct && self.is_in_word {
            output = self.ch.to_string();
            output.push('^');
        }

        if !self.is_correct && !self.is_in_word {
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
                row.push(WordleSquare::new(letter, false, false));
                continue;
            }

            // In word
            let letter_and_symbol: Vec<char> = ch.chars().collect();
            let letter = letter_and_symbol.first().unwrap();
            let symbol = letter_and_symbol.last().unwrap();

            // In correct location
            if *symbol == '*' {
                row.push(WordleSquare::new(*letter, true, true))
            }

            // Not in correct location
            if *symbol == '^' {
                row.push(WordleSquare::new(*letter, false, true))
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
