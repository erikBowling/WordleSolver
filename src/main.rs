mod wordle;

use crate::wordle::{SquareColor, WordleRow, WordleRule, WordleRuleList};

use rand::RngExt;
use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

fn main() -> Result<(), Box<dyn Error>> {
    // Get words txt file path
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_cli_usage(&args[0]);
        return Err("Didn't supply filepath to 5 letter word text file".into());
    }
    let words_file_path = args[1].clone();
    let file = File::open(words_file_path)?;
    let reader = BufReader::new(file);
    let mut words: Vec<String> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        words.push(line.to_lowercase());
    }

    words = words
        .into_iter()
        .filter(|w| w.chars().all(char::is_alphabetic))
        .collect();

    let mut rule_list: WordleRuleList = WordleRuleList::new();

    print_menu();

    // Main loop
    loop {
        let input = get_user_input();
        if input == "exit" {
            println!("Goodbye!");
            break;
        }

        if input == "help" {
            print_help();
            continue;
        }

        if !WordleRow::validate(&input) {
            println!(
                "\"{}\" is not a valid input format. Type \"help\" for instructions.\n",
                input
            );
            continue;
        }

        let current_row: WordleRow = WordleRow::new_from_str(input);

        for (i, sq) in current_row.row.iter().enumerate() {
            let new_rule = WordleRule::new(i, *sq);
            rule_list.add_rule(new_rule);
        }

        // Filter all remaining words against every accumulated rule
        words.retain(|word| rule_list.rules.iter().all(|rule| filter_words(word, rule)));

        print_suggestions(&words);
    }

    Ok(())
}

fn get_user_input() -> String {
    print!("> ");
    let _ = std::io::stdout().flush();
    let mut raw_input = String::new();

    std::io::stdin()
        .read_line(&mut raw_input)
        .expect("Failed to read line");

    let cleaned_input: String = raw_input.trim().to_string();

    cleaned_input
}

fn filter_words(word: &str, rule: &WordleRule) -> bool {
    let word_chars: Vec<char> = word.chars().collect();
    let target_ch = rule.square.ch;

    // 1. Green tile: Letter MUST be at exact position
    if rule.square.color == SquareColor::Green {
        return word_chars.get(rule.pos) == Some(&target_ch);
    }

    // 2. Yellow tile: Letter MUST be in word, but NOT at this position
    if rule.square.color == SquareColor::Yellow {
        let is_at_pos = word_chars.get(rule.pos) == Some(&target_ch);
        let exists_elsewhere = word_chars.contains(&target_ch);
        return !is_at_pos && exists_elsewhere;
    }

    // 3. Gray tile: Letter should not appear (unless present elsewhere as yellow/green)
    if word_chars.contains(&target_ch) {
        return false;
    }

    true
}

fn print_cli_usage(exec_name: &str) {
    println!("\nUsage: {} <path-to-words.txt>", exec_name);
    println!("Please provide a path to a file containing 5-letter words.");
}

fn print_menu() {
    println!("\n========================================================");
    println!("                  WORDLE SOLVER                         ");
    println!("========================================================");
    println!(" Enter your guess output when prompted:");
    println!("   <char>* - Green square  (correct spot)");
    println!("   <char>^ - Yellow square (wrong spot)");
    println!("   <char>  - Gray square   (not in word)");
    println!();
    println!(" Commands:");
    println!("   \"help\"  - Show detailed instructions & examples");
    println!("   \"exit\"     - Quit");
    println!("========================================================\n");
}

fn print_help() {
    println!("\n--------------------- HOW TO ENTER ROWS ---------------------");
    println!(" Type your 5-letter word and append modifiers immediately");
    println!(" after each letter depending on its tile color:");
    println!("   *  = Green");
    println!("   ^  = Yellow");
    println!("  none = Gray");
    println!();
    println!(" Examples:");
    println!("   c r a* n e*   -> 'a' and 'e' are Green, 'c','r','n' are Gray");
    println!("   s* l^ a t e    -> 's' is Green, 'l' is Yellow, rest are Gray");
    println!("-------------------------------------------------------------\n");
}

fn print_suggestions(words: &Vec<String>) {
    let total_words = words.len();

    if total_words == 0 {
        println!("\nNo matching words remaining. Check if an earlier row was typed incorrectly.\n");
        return;
    }

    let count = total_words.min(5);

    let mut rng = rand::rng();
    let mut sampled_indices = HashSet::new();

    while sampled_indices.len() < count {
        let random_idx = rng.random_range(0..total_words);
        sampled_indices.insert(random_idx);
    }

    println!("\n--------------------------------------------------------");
    println!(" Remaining possibilities: {}", words.len());
    print!(" Sample suggestions:     ");
    for (i, &idx) in sampled_indices.iter().enumerate() {
        print!("{}", words[idx].to_uppercase());
        if i < count - 1 {
            print!(", ");
        }
    }
    println!("\n--------------------------------------------------------\n");
}
