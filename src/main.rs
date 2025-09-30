use std::collections::HashMap;
use std::fs;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
enum LetterState {
    Green,
    Yellow,
    Gray,
}

#[derive(Debug, Clone)]
struct WordleResult {
    states: [LetterState; 5],
}

impl WordleResult {
    fn new(guess: &str, answer: &str) -> Self {
        let guess_chars: Vec<char> = guess.chars().collect();
        let answer_chars: Vec<char> = answer.chars().collect();
        let mut states = [LetterState::Gray; 5];
        let mut answer_char_counts = HashMap::new();
        
        for ch in answer_chars.iter() {
            *answer_char_counts.entry(*ch).or_insert(0) += 1;
        }
        
        for i in 0..5 {
            if guess_chars[i] == answer_chars[i] {
                states[i] = LetterState::Green;
                *answer_char_counts.get_mut(&guess_chars[i]).unwrap() -= 1;
            }
        }
        
        for i in 0..5 {
            if states[i] == LetterState::Gray {
                if let Some(count) = answer_char_counts.get_mut(&guess_chars[i]) {
                    if *count > 0 {
                        states[i] = LetterState::Yellow;
                        *count -= 1;
                    }
                }
            }
        }
        
        WordleResult { states }
    }
}

fn matches_pattern(word: &str, guess: &str, pattern: &WordleResult) -> bool {
    let word_chars: Vec<char> = word.chars().collect();
    let guess_chars: Vec<char> = guess.chars().collect();
    let mut word_char_counts = HashMap::new();
    
    for ch in word_chars.iter() {
        *word_char_counts.entry(*ch).or_insert(0) += 1;
    }
    
    for i in 0..5 {
        match pattern.states[i] {
            LetterState::Green => {
                if word_chars[i] != guess_chars[i] {
                    return false;
                }
                *word_char_counts.get_mut(&guess_chars[i]).unwrap() -= 1;
            }
            LetterState::Gray => {
                if word_chars[i] == guess_chars[i] {
                    return false;
                }
            }
            LetterState::Yellow => {
                if word_chars[i] == guess_chars[i] {
                    return false;
                }
            }
        }
    }
    
    for i in 0..5 {
        if pattern.states[i] == LetterState::Yellow {
            if let Some(count) = word_char_counts.get_mut(&guess_chars[i]) {
                if *count > 0 {
                    *count -= 1;
                } else {
                    return false;
                }
            } else {
                return false;
            }
        } else if pattern.states[i] == LetterState::Gray {
            if word_char_counts.get(&guess_chars[i]).unwrap_or(&0) > &0 {
                return false;
            }
        }
    }
    
    true
}

fn load_words() -> Vec<String> {
    let content = fs::read_to_string("src/wordle_words.txt")
        .expect("Failed to read word list");
    content.lines().map(|s| s.to_uppercase()).collect()
}

fn filter_words(words: &[String], guess: &str, answer: &str) -> Vec<String> {
    let pattern = WordleResult::new(guess, answer);
    words.iter()
        .filter(|word| *word != guess && matches_pattern(word, guess, &pattern))
        .cloned()
        .collect()
}

fn analyze_word(word: &str, words: &[String]) -> f64 {
    let mut total_remaining = 0;
    let mut pattern_counts = HashMap::new();
    
    for answer in words {
        if answer != word {
            let pattern = WordleResult::new(word, answer);
            let key = format!("{:?}", pattern.states);
            *pattern_counts.entry(key).or_insert(0) += 1;
        }
    }
    
    for count in pattern_counts.values() {
        total_remaining += count * count;
    }
    
    total_remaining as f64 / (words.len() - 1) as f64
}

fn find_best_single_word(words: &[String]) -> (String, f64) {
    let mut best_word = String::new();
    let mut best_score = f64::INFINITY;
    
    println!("Analyzing {} single words...", words.len());
    let mut count = 0;
    
    for word in words {
        let score = analyze_word(word, words);
        if score < best_score {
            best_score = score;
            best_word = word.clone();
            println!("New best: {} (score: {:.2})", best_word, best_score);
        }
        count += 1;
        if count % 500 == 0 {
            println!("Progress: {}/{} ({:.1}%) - Current best: {} ({:.2})", 
                count, words.len(), (count as f64 / words.len() as f64) * 100.0, best_word, best_score);
        }
    }
    
    (best_word, best_score)
}

fn analyze_word_pair(word1: &str, word2: &str, words: &[String]) -> f64 {
    let mut total_remaining = 0;
    let mut scenario_counts = HashMap::new();
    
    for answer in words {
        if answer != word1 && answer != word2 {
            let pattern1 = WordleResult::new(word1, answer);
            let remaining_after_first = filter_words(words, word1, answer);
            
            if remaining_after_first.contains(&word2.to_string()) {
                let pattern2 = WordleResult::new(word2, answer);
                let key = format!("{:?}_{:?}", pattern1.states, pattern2.states);
                *scenario_counts.entry(key).or_insert(0) += 1;
            } else {
                let key = format!("{:?}_eliminated", pattern1.states);
                *scenario_counts.entry(key).or_insert(0) += 1;
            }
        }
    }
    
    for count in scenario_counts.values() {
        total_remaining += count * count;
    }
    
    total_remaining as f64 / (words.len() - 2) as f64
}

fn find_best_word_pair(words: &[String]) -> (String, String, f64) {
    let mut best_pair = (String::new(), String::new());
    let mut best_score = f64::INFINITY;
    
    let total = words.len() * (words.len() - 1) / 2;
    println!("Analyzing {} word pairs...", total);
    let mut count = 0;
    
    for (i, word1) in words.iter().enumerate() {
        if i % 100 == 0 {
            println!("Processing word {} of {} ({})", i + 1, words.len(), word1);
        }
        for word2 in words.iter().skip(i + 1) {
            let score = analyze_word_pair(word1, word2, words);
            if score < best_score {
                best_score = score;
                best_pair = (word1.clone(), word2.clone());
                println!("New best pair: {} + {} (score: {:.2})", word1, word2, best_score);
            }
            count += 1;
            if count % 10000 == 0 {
                println!("Progress: {}/{} ({:.1}%) - Current best: {} + {} ({:.2})", 
                    count, total, (count as f64 / total as f64) * 100.0, 
                    best_pair.0, best_pair.1, best_score);
            }
        }
    }
    
    (best_pair.0, best_pair.1, best_score)
}

fn analyze_word_sequence(sequence: &[String], words: &[String]) -> f64 {
    let mut total_remaining = 0;
    let mut scenario_counts = HashMap::new();
    
    for answer in words {
        if !sequence.contains(answer) {
            let mut remaining_words = words.to_vec();
            let mut key_parts = Vec::new();
            
            for guess in sequence {
                if remaining_words.contains(guess) {
                    let pattern = WordleResult::new(guess, answer);
                    remaining_words = filter_words(&remaining_words, guess, answer);
                    key_parts.push(format!("{:?}", pattern.states));
                } else {
                    key_parts.push("eliminated".to_string());
                }
            }
            
            let key = key_parts.join("_");
            *scenario_counts.entry(key).or_insert(0) += 1;
        }
    }
    
    for count in scenario_counts.values() {
        total_remaining += count * count;
    }
    
    total_remaining as f64 / (words.len() - sequence.len()) as f64
}

fn find_best_word_sequence(words: &[String], sequence_length: usize) -> (Vec<String>, f64) {
    if sequence_length == 1 {
        let (word, score) = find_best_single_word(words);
        return (vec![word], score);
    }
    
    let mut best_sequence = vec![String::new(); sequence_length];
    let mut best_score = f64::INFINITY;
    
    fn recursive_search(
        words: &[String],
        current_sequence: &mut Vec<String>,
        target_length: usize,
        best_sequence: &mut Vec<String>,
        best_score: &mut f64,
    ) {
        if current_sequence.len() == target_length {
            let score = analyze_word_sequence(current_sequence, words);
            if score < *best_score {
                *best_score = score;
                best_sequence.clone_from(current_sequence);
            }
            return;
        }
        
        if target_length > 2 && current_sequence.len() > target_length - 2 {
            return;
        }
        
        for word in words {
            if !current_sequence.contains(word) {
                current_sequence.push(word.clone());
                recursive_search(words, current_sequence, target_length, best_sequence, best_score);
                current_sequence.pop();
            }
        }
    }
    
    let mut current_sequence = Vec::new();
    recursive_search(words, &mut current_sequence, sequence_length, &mut best_sequence, &mut best_score);
    
    (best_sequence, best_score)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_words = if args.len() > 1 {
        args[1].parse().unwrap_or(2)
    } else {
        2
    };
    
    println!("Loading Wordle word list...");
    let words = load_words();
    println!("Loaded {} words", words.len());
    
    for n in 1..=max_words {
        println!("\n{}", "=".repeat(50));
        println!("Analyzing best sequence of {} word(s)...", n);
        let start_time = Instant::now();
        
        if n == 1 {
            let (best_word, best_score) = find_best_single_word(&words);
            let duration = start_time.elapsed();
            println!("Best single word: {} (average remaining: {:.2})", best_word, best_score);
            println!("Analysis completed in {:.2} seconds", duration.as_secs_f64());
        } else if n == 2 {
            let (word1, word2, pair_score) = find_best_word_pair(&words);
            let duration = start_time.elapsed();
            println!("Best word pair: {} + {} (average remaining: {:.2})", word1, word2, pair_score);
            println!("Analysis completed in {:.2} seconds", duration.as_secs_f64());
        } else {
            println!("Warning: Analysis for {} words will be very slow and memory intensive!", n);
            println!("This is not recommended for sequences longer than 2 words with the full word list.");
            
            let sample_size = std::cmp::min(100, words.len());
            let sample_words: Vec<String> = words.iter().take(sample_size).cloned().collect();
            println!("Using sample of {} words for analysis...", sample_size);
            
            let (sequence, score) = find_best_word_sequence(&sample_words, n);
            let duration = start_time.elapsed();
            print!("Best {}-word sequence (sample): ", n);
            for (i, word) in sequence.iter().enumerate() {
                if i > 0 { print!(" + "); }
                print!("{}", word);
            }
            println!(" (average remaining: {:.2})", score);
            println!("Analysis completed in {:.2} seconds", duration.as_secs_f64());
        }
    }
    
    println!("\n{}", "=".repeat(50));
    println!("Analysis complete!");
    println!("Usage: {} <max_sequence_length>", args[0]);
    println!("Note: Sequences longer than 2 words use a sample for performance.");
}
