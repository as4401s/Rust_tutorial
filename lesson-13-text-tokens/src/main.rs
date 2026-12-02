// Lesson 13: Text to token IDs
//
// What it does: turns text into numbers the way a language model pipeline starts: split the text into tokens,
// give every new token an ID, and encode a new sentence as a list of IDs. Unknown words get ID 0.
// What it needs: Rust (rustup). The Python twin (tokens.py) needs only Python 3.
// How to run:    cargo run -p lesson-13-text-tokens
// What to expect: the vocabulary, the most common tokens and the IDs of one new sentence.
// Note: real language models use subword tokens (for example byte-pair encoding). The Hugging Face tokenizers library
// does that in Rust; this lesson shows the same first idea with whole words.

use std::collections::HashMap;

/// Lowercases the text, removes punctuation and splits it into word tokens.
fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split_whitespace()
        .map(|word| word.chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .filter(|word| !word.is_empty())
        .collect()
}

/// Builds the vocabulary: ID 0 is kept for unknown words, then every new word gets the next free ID.
fn build_vocabulary(tokens: &[String]) -> (Vec<String>, HashMap<String, usize>) {
    let mut id_to_token = vec!["<unk>".to_string()];
    let mut token_to_id = HashMap::new();
    token_to_id.insert("<unk>".to_string(), 0);
    for token in tokens {
        if !token_to_id.contains_key(token) {
            token_to_id.insert(token.clone(), id_to_token.len());
            id_to_token.push(token.clone());
        }
    }
    (id_to_token, token_to_id)
}

/// Turns a sentence into a list of IDs; a word that is not in the vocabulary becomes 0.
fn encode(sentence: &str, token_to_id: &HashMap<String, usize>) -> Vec<usize> {
    tokenize(sentence)
        .iter()
        .map(|token| *token_to_id.get(token).unwrap_or(&0))
        .collect()
}

fn main() {
    let corpus = "Rust is fast. Rust is safe. Python is friendly. Rust and Python work together.";
    let tokens = tokenize(corpus);
    println!("{} tokens: {:?}", tokens.len(), tokens);

    let (id_to_token, token_to_id) = build_vocabulary(&tokens);
    println!("vocabulary size: {}", id_to_token.len());
    for (id, token) in id_to_token.iter().enumerate() {
        println!("  id {id}: {token}");
    }

    // Count how often every token appears and show the top three.
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for token in &tokens {
        *counts.entry(token.as_str()).or_insert(0) += 1;
    }
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("most common: {:?}", &ranked[..3]);

    let sentence = "Rust loves Python";
    println!("'{sentence}' -> {:?}", encode(sentence, &token_to_id));
}
