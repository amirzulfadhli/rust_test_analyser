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

        println!("\n======== Statistics ========\n");
        println!("Bytes read   : {}", byte);

        let number_of_characters = count_characters(&text);
        println!("Characters   : {}", number_of_characters);

        let token = tokenizer(&text);
        // println!("Tokens      : {:?}", token);

        let number_of_words = count_words(&token);
        println!("Total words  : {}", number_of_words);

        let unique_words = count_unique_words(&token);
        println!("Unique words : {}", unique_words);

        // longest word, most frequent word

        println!("\n====== Word frequency ======\n");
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

// unit testing
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // test count characters
    fn test_count_characters() {
        assert_eq!(count_characters("Hello!!"), 7);
    }
    #[test]
    // test empty characters
    fn test_empty_characters() {
        assert_eq!(count_characters(""), 0);
    }
    #[test]
    // test punctuation only
    fn test_punctuation_only() {
        assert_eq!(count_characters("!@#$%^&*"), 8);
    }
    #[test]
    // test tokenizer
    fn test_tokenizer() {
        let _text = "Hello"; //world! this is a test
        let _expected_tokens = vec!["hello".to_string()];
        assert_eq!(tokenizer(_text), _expected_tokens);
    }
    #[test]
    // test count words
    fn test_count_words() {
        let _token = vec!["hello".to_string()];
        assert_eq!(count_words(&_token), 1);
    }
    #[test]
    // test count unique words
    fn test_count_unique_words() {
        let _token = vec!["hello".to_string(), "world".to_string()];
        assert_eq!(count_unique_words(&_token), 2);
    }
    #[test]
    // test count word frequency
    fn test_count_word_frequency() {
        let _token = vec![
            "hello".to_string(),
            "world".to_string(),
            "hello".to_string(),
        ];
        let mut expected_frequency = HashMap::new();
        expected_frequency.insert("hello".to_string(), 2);
        expected_frequency.insert("world".to_string(), 1);
        assert_eq!(count_word_frequency(&_token), expected_frequency);
    }
}
