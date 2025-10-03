use std::collections::HashMap;
use std::fs;
use std::time::Instant;
use rayon::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum LetterState {
    Green,
    Yellow,
    Gray,
}

type PatternKey = u16;

#[derive(Clone)]
struct WordInfo {
    chars: [char; 5],
    char_counts: [u8; 26],
    char_positions: [u32; 26],
}

impl WordInfo {
    fn new(word: &str) -> Self {
        let chars: Vec<char> = word.chars().collect();
        let mut char_array = [' '; 5];
        let mut char_counts = [0u8; 26];
        let mut char_positions = [0u32; 26];
        
        for (i, &ch) in chars.iter().enumerate() {
            char_array[i] = ch;
            let idx = (ch as u8 - b'A') as usize;
            if idx < 26 {
                char_counts[idx] += 1;
                char_positions[idx] |= 1 << i;
            }
        }
        
        WordInfo {
            chars: char_array,
            char_counts,
            char_positions,
        }
    }
    
    fn has_letter_at(&self, letter: char, pos: usize) -> bool {
        self.chars[pos] == letter
    }
    
    fn has_letter(&self, letter: char) -> bool {
        let idx = (letter as u8 - b'A') as usize;
        idx < 26 && self.char_counts[idx] > 0
    }
    
    fn letter_count(&self, letter: char) -> u8 {
        let idx = (letter as u8 - b'A') as usize;
        if idx < 26 { self.char_counts[idx] } else { 0 }
    }
}

struct WordIndex {
    words: Vec<WordInfo>,
    by_letter_at_pos: [[Vec<usize>; 26]; 5],
    by_letter_anywhere: [Vec<usize>; 26],
    without_letter: [Vec<usize>; 26],
}

impl WordIndex {
    fn new(word_strings: &[String]) -> Self {
        let words: Vec<WordInfo> = word_strings.iter().map(|w| WordInfo::new(w)).collect();
        
        let mut by_letter_at_pos: [[Vec<usize>; 26]; 5] = Default::default();
        let mut by_letter_anywhere: [Vec<usize>; 26] = Default::default();
        let mut without_letter: [Vec<usize>; 26] = Default::default();
        
        for (word_idx, word_info) in words.iter().enumerate() {
            for pos in 0..5 {
                let ch = word_info.chars[pos];
                let letter_idx = (ch as u8 - b'A') as usize;
                if letter_idx < 26 {
                    by_letter_at_pos[pos][letter_idx].push(word_idx);
                }
            }
            
            for letter_idx in 0..26 {
                if word_info.char_counts[letter_idx] > 0 {
                    by_letter_anywhere[letter_idx].push(word_idx);
                } else {
                    without_letter[letter_idx].push(word_idx);
                }
            }
        }
        
        WordIndex {
            words,
            by_letter_at_pos,
            by_letter_anywhere,
            without_letter,
        }
    }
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
    
    fn new_fast(guess_info: &WordInfo, answer_info: &WordInfo) -> Self {
        let mut states = [LetterState::Gray; 5];
        let mut answer_char_counts = answer_info.char_counts.clone();
        
        for i in 0..5 {
            if guess_info.chars[i] == answer_info.chars[i] {
                states[i] = LetterState::Green;
                let letter_idx = (guess_info.chars[i] as u8 - b'A') as usize;
                if letter_idx < 26 {
                    answer_char_counts[letter_idx] -= 1;
                }
            }
        }
        
        for i in 0..5 {
            if states[i] == LetterState::Gray {
                let letter_idx = (guess_info.chars[i] as u8 - b'A') as usize;
                if letter_idx < 26 && answer_char_counts[letter_idx] > 0 {
                    states[i] = LetterState::Yellow;
                    answer_char_counts[letter_idx] -= 1;
                }
            }
        }
        
        WordleResult { states }
    }
    
    fn new_ultra_fast(guess_info: &WordInfo, answer_info: &WordInfo) -> PatternKey {
        let mut key = 0u16;
        let mut answer_char_counts = answer_info.char_counts;
        
        for i in 0..5 {
            let guess_letter = guess_info.chars[i];
            if guess_letter == answer_info.chars[i] {
                key |= 2 << (i * 2);
                let letter_idx = (guess_letter as u8 - b'A') as usize;
                if letter_idx < 26 {
                    answer_char_counts[letter_idx] -= 1;
                }
            }
        }
        
        for i in 0..5 {
            if (key >> (i * 2)) & 3 == 0 {
                let guess_letter = guess_info.chars[i];
                let letter_idx = (guess_letter as u8 - b'A') as usize;
                if letter_idx < 26 && answer_char_counts[letter_idx] > 0 {
                    key |= 1 << (i * 2);
                    answer_char_counts[letter_idx] -= 1;
                }
            }
        }
        
        key
    }
    
    fn to_pattern_key(&self) -> PatternKey {
        let mut key = 0u16;
        for (i, &state) in self.states.iter().enumerate() {
            let bits = match state {
                LetterState::Gray => 0,
                LetterState::Yellow => 1,
                LetterState::Green => 2,
            };
            key |= bits << (i * 2);
        }
        key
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

fn analyze_word_fast(guess_idx: usize, index: &WordIndex) -> f64 {
    let mut pattern_counts = HashMap::new();
    let guess_info = &index.words[guess_idx];
    
    for (answer_idx, answer_info) in index.words.iter().enumerate() {
        if answer_idx != guess_idx {
            let pattern = WordleResult::new_fast(guess_info, answer_info);
            let key = pattern.to_pattern_key();
            *pattern_counts.entry(key).or_insert(0) += 1;
        }
    }
    
    let mut total_remaining = 0;
    for count in pattern_counts.values() {
        total_remaining += count * count;
    }
    
    total_remaining as f64 / (index.words.len() - 1) as f64
}

fn analyze_word_ultra_fast(guess_idx: usize, index: &WordIndex) -> f64 {
    let mut pattern_counts = [0u32; 1024];
    let guess_info = &index.words[guess_idx];
    
    for (answer_idx, answer_info) in index.words.iter().enumerate() {
        if answer_idx != guess_idx {
            let key = WordleResult::new_ultra_fast(guess_info, answer_info);
            pattern_counts[key as usize] += 1;
        }
    }
    
    let mut total_remaining = 0u64;
    for &count in pattern_counts.iter() {
        if count > 0 {
            total_remaining += (count as u64) * (count as u64);
        }
    }
    
    total_remaining as f64 / (index.words.len() - 1) as f64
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

fn find_best_single_word_fast(words: &[String]) -> (String, f64) {
    println!("Building word index...");
    let index = WordIndex::new(words);
    println!("Index built. Analyzing {} single words with parallel processing...", words.len());
    
    let results: Vec<(usize, f64)> = (0..index.words.len())
        .into_par_iter()
        .map(|i| (i, analyze_word_fast(i, &index)))
        .collect();
    
    let (best_idx, best_score) = results
        .into_iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap();
    
    (words[best_idx].clone(), best_score)
}

fn find_best_single_word_ultra_fast(words: &[String], top_n: Option<usize>) -> (String, f64) {
    println!("Building word index...");
    let index = WordIndex::new(words);
    println!("Index built. Analyzing {} single words with ultra-fast algorithm and parallel processing...", words.len());
    
    let mut results: Vec<(usize, f64)> = (0..index.words.len())
        .into_par_iter()
        .map(|i| (i, analyze_word_ultra_fast(i, &index)))
        .collect();
    
    // Sort results by score (best first)
    results.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    
    let (best_idx, best_score) = results[0];
    println!("Best word found: {} with score {:.2}", words[best_idx], best_score);
    
    // Print top N words if requested
    if let Some(n) = top_n {
        println!("\nTop {} single words:", n.min(results.len()));
        for (rank, (idx, score)) in results.iter().take(n).enumerate() {
            println!("{}. {} (score: {:.2})", rank + 1, words[*idx], score);
        }
    }
    
    (words[best_idx].clone(), best_score)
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

fn analyze_word_pair_ultra_fast(word1_idx: usize, word2_idx: usize, index: &WordIndex, current_best: &std::sync::atomic::AtomicU64) -> f64 {
    let mut scenario_counts = HashMap::new();
    let word1_info = &index.words[word1_idx];
    let word2_info = &index.words[word2_idx];
    let mut processed_answers = 0;
    let total_answers = index.words.len() - 2;
    
    for (answer_idx, answer_info) in index.words.iter().enumerate() {
        if answer_idx != word1_idx && answer_idx != word2_idx {
            let pattern1 = WordleResult::new_ultra_fast(word1_info, answer_info);
            
            // Quick check if word2 would be eliminated by pattern1
            let mut remaining_matches_word2 = true;
            
            // Quick check if word2 matches the pattern constraints
            for i in 0..5 {
                let pattern1_state = (pattern1 >> (i * 2)) & 3;
                match pattern1_state {
                    2 => { // Green - word2 must have same letter at same position
                        if word2_info.chars[i] != word1_info.chars[i] {
                            remaining_matches_word2 = false;
                            break;
                        }
                    }
                    1 => { // Yellow - word2 must not have this letter at this position
                        if word2_info.chars[i] == word1_info.chars[i] {
                            remaining_matches_word2 = false;
                            break;
                        }
                    }
                    0 => { // Gray - word2 must not have this letter at this position
                        if word2_info.chars[i] == word1_info.chars[i] {
                            remaining_matches_word2 = false;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            
            let combined_key = if remaining_matches_word2 {
                let pattern2 = WordleResult::new_ultra_fast(word2_info, answer_info);
                ((pattern1 as u32) << 10) | (pattern2 as u32)
            } else {
                (pattern1 as u32) << 10 | 1023 // Special "eliminated" marker
            };
            
            *scenario_counts.entry(combined_key).or_insert(0u32) += 1;
            processed_answers += 1;
            
            // Check every 1000 answers for early termination
            if processed_answers % 1000 == 0 {
                let partial_score: u64 = scenario_counts.values()
                    .map(|&count| (count as u64) * (count as u64))
                    .sum();
                
                // Conservative lower bound: assume remaining answers create singleton groups
                let remaining_answers = total_answers - processed_answers;
                let min_additional_score = remaining_answers as u64; // Each remaining adds ≥1
                let estimated_minimum_sum = partial_score + min_additional_score;
                
                let current_best_sum = current_best.load(std::sync::atomic::Ordering::Relaxed);
                if current_best_sum < u64::MAX && estimated_minimum_sum >= current_best_sum {
                    return f64::INFINITY; // Even best-case scenario can't beat current best
                }
            }
        }
    }
    
    let mut total_remaining = 0u64;
    for &count in scenario_counts.values() {
        total_remaining += (count as u64) * (count as u64);
    }
    
    let final_score = total_remaining as f64 / (index.words.len() - 2) as f64;
    
    // Update global best with raw sum-of-squares (for consistent comparison)
    current_best.fetch_min(total_remaining, std::sync::atomic::Ordering::Relaxed);
    
    final_score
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

fn find_best_word_pair_fast(words: &[String]) -> (String, String, f64) {
    let sample_size = std::cmp::min(500, words.len());
    let sample_words: Vec<String> = words.iter().take(sample_size).cloned().collect();
    
    println!("Using sample of {} words for pair analysis (full analysis would take too long)", sample_size);
    let total = sample_size * (sample_size - 1) / 2;
    
    let pairs: Vec<(usize, usize)> = (0..sample_size)
        .flat_map(|i| (i+1..sample_size).map(move |j| (i, j)))
        .collect();
    
    println!("Analyzing {} word pairs with parallel processing...", total);
    
    let results: Vec<((usize, usize), f64)> = pairs
        .into_par_iter()
        .map(|(i, j)| {
            let score = analyze_word_pair(&sample_words[i], &sample_words[j], &sample_words);
            ((i, j), score)
        })
        .collect();
    
    let ((best_i, best_j), best_score) = results
        .into_iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap();
    
    (sample_words[best_i].clone(), sample_words[best_j].clone(), best_score)
}

fn find_best_word_pair_ultra_fast(words: &[String]) -> (String, String, f64) {
    println!("Building word index...");
    let index = WordIndex::new(words);
    
    let sample_size = words.len(); // Smaller sample for reasonable speed
    let total = sample_size * (sample_size - 1) / 2;
    
    println!("Analyzing {} word pairs with ultra-fast algorithm (sample of {} words)...", total, sample_size);
    
    let pairs: Vec<(usize, usize)> = (0..sample_size)
        .flat_map(|i| (i+1..sample_size).map(move |j| (i, j)))
        .collect();
    
    use std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
    use std::sync::Arc;
    use std::sync::Mutex;
    let progress = Arc::new(AtomicUsize::new(0));
    let start_time = Instant::now();
    let last_progress_time = Arc::new(Mutex::new((0, start_time)));
    let current_best = Arc::new(AtomicU64::new(u64::MAX));
    let best_pair = Arc::new(Mutex::new((0, 0, f64::INFINITY))); // (i, j, score)
    
    let results: Vec<((usize, usize), f64)> = pairs
        .into_par_iter()
        .map(|(i, j)| {
            let score = analyze_word_pair_ultra_fast(i, j, &index, &current_best);
            
            // Update best pair if this score is better and finite
            if score.is_finite() {
                let mut best = best_pair.lock().unwrap();
                if score < best.2 {
                    *best = (i, j, score);
                }
            }
            
            let completed = progress.fetch_add(1, Ordering::Relaxed) + 1;
            if completed % 1000 == 0 || completed == total {
                let now = Instant::now();
                let mut last_data = last_progress_time.lock().unwrap();
                let (last_count, last_time) = *last_data;
                
                // Use recent speed for better estimation
                let recent_pairs = completed - last_count;
                let recent_elapsed = now.duration_since(last_time).as_secs_f64();
                let pairs_per_second = if recent_elapsed > 0.0 {
                    recent_pairs as f64 / recent_elapsed
                } else {
                    completed as f64 / start_time.elapsed().as_secs_f64()
                };
                
                *last_data = (completed, now);
                drop(last_data);
                
                let remaining_pairs = total - completed;
                let estimated_remaining_seconds = remaining_pairs as f64 / pairs_per_second;
                
                let system_now = std::time::SystemTime::now();
                let completion_time = system_now + std::time::Duration::from_secs_f64(estimated_remaining_seconds);
                let completion_datetime = completion_time.duration_since(std::time::UNIX_EPOCH)
                    .unwrap().as_secs();
                
                // Format as local time with date
                let completion_local = chrono::DateTime::from_timestamp(completion_datetime as i64, 0)
                    .unwrap().format("%Y-%m-%d %H:%M:%S");
                
                // Get current best pair
                let best = best_pair.lock().unwrap();
                let best_info = if best.2.is_finite() {
                    format!(" - Best: {} + {} ({:.2})", words[best.0], words[best.1], best.2)
                } else {
                    " - Best: (none yet)".to_string()
                };
                
                println!("Progress: {}/{} ({:.1}%) word pairs analyzed - Est. completion: {} ({:.1}s remaining, {:.1} pairs/s){}", 
                    completed, total, (completed as f64 / total as f64) * 100.0,
                    completion_local, estimated_remaining_seconds, pairs_per_second, best_info);
            }
            ((i, j), score)
        })
        .collect();
    
    let ((best_i, best_j), best_score) = results
        .into_iter()
        .filter(|(_, score)| score.is_finite()) // Filter out early-terminated pairs
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap();
    
    println!("Best word pair found: {} + {} with score {:.2}", words[best_i], words[best_j], best_score);
    (words[best_i].clone(), words[best_j].clone(), best_score)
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
    
    // Parse --top-n flag
    let top_n = args.iter()
        .position(|arg| arg == "--top")
        .and_then(|pos| args.get(pos + 1))
        .and_then(|n| n.parse().ok());
    
    println!("Loading Wordle word list...");
    let words = load_words();
    println!("Loaded {} words", words.len());
    
    for n in 1..=max_words {
        println!("\n{}", "=".repeat(50));
        println!("Analyzing best sequence of {} word(s)...", n);
        let start_time = Instant::now();
        
        if n == 1 {
            let (best_word, best_score) = if words.len() > 1000 {
                find_best_single_word_ultra_fast(&words, top_n)
            } else {
                find_best_single_word(&words)
            };
            let duration = start_time.elapsed();
            println!("Best single word: {} (average remaining: {:.2})", best_word, best_score);
            println!("Analysis completed in {:.2} seconds", duration.as_secs_f64());
        } else if n == 2 {
            let (word1, word2, pair_score) = if words.len() > 1000 {
                find_best_word_pair_ultra_fast(&words)
            } else {
                find_best_word_pair(&words)
            };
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
    println!("Usage: {} <max_sequence_length> [--top N]", args[0]);
    println!("  <max_sequence_length>: Maximum number of words to analyze (default: 2)");
    println!("  --top N: Show top N single words (only for single word analysis)");
    println!("Note: Sequences longer than 2 words use a sample for performance.");
}
