use std::collections::HashMap;

fn main() {
    loop {
        let mut text = String::new();
        println!("\nEnter text or type 'exit' to quit:");

        let byte = std::io::stdin().read_line(&mut text).unwrap();

        if text.trim().eq_ignore_ascii_case("exit") {
            println!("Exiting program");
            break;
        }

        println!("\nStatistics");
        println!("Bytes read   : {}", byte);

        let number_of_characters = count_characters(&text);
        println!("Characters   : {}", number_of_characters);

        let token = tokenizer(&text);
        // println!("Tokens      : {:?}", token);

        let number_of_words = count_words(&token);
        println!("Total words  : {}", number_of_words);

        let unique_words = count_unique_words(&token);
        println!("Unique words : {}", unique_words);

        println!("\nWord frequency");
        let word_frequency = count_word_frequency(&token);
        for (word, count) in word_frequency.iter() {
            println!("{} : {}", word, count);
        }
    }
}

// individual function
// count characters
fn count_characters(text: &str) -> usize {
    text.trim().chars().count()
}

// tokenizer
fn tokenizer(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| c.is_ascii_punctuation()))
        .filter(|word| !word.is_empty())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

// count words
fn count_words(text: &[String]) -> usize {
    text.iter()
        .map(|s| s.trim())
        .filter(|word| !word.is_empty())
        .count()
}

// count unique words
fn count_unique_words(text: &[String]) -> usize {
    let mut unique_words = HashMap::new();

    for word in text {
        unique_words
            .entry(word.to_string()) //check entry
            .and_modify(|count| *count += 1) // increment count by 1
            .or_insert(1); // if doesnt exist remain 1
    }
    unique_words.len()
}

// count word frequency
fn count_word_frequency(text: &[String]) -> HashMap<String, usize> {
    let mut word_count = HashMap::new();

    for word in text {
        word_count
            .entry(word.to_string()) //check entry
            .and_modify(|count| *count += 1) // increment count by 1
            .or_insert(1); // if doesnt exist remain 1
    }
    word_count
}
