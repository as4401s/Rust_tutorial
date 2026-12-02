# Lesson 13: Text to token IDs

Language models read numbers, not words. This lesson splits a sentence into tokens, builds a vocabulary and turns text into token IDs, the first step of every language model.

## What you will learn

- Tokens, a vocabulary and an `<unk>` token for unknown words
- Counting tokens with a `HashMap` and sorting the result
- Encoding a new sentence into IDs

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-13-text-tokens
python3 lesson-13-text-tokens/tokens.py
```

## What you should see

Rust:

```text
14 tokens: ["rust", "is", "fast", "rust", "is", "safe", "python", "is", "friendly", "rust", "and", "python", "work", "together"]
vocabulary size: 10
  id 0: <unk>
  id 1: rust
  id 2: is
  id 3: fast
  id 4: safe
  id 5: python
  id 6: friendly
  id 7: and
  id 8: work
  id 9: together
most common: [("is", 3), ("rust", 3), ("python", 2)]
'Rust loves Python' -> [1, 0, 5]
```

The Python twin prints the same numbers; Python writes lists with single quotes where Rust uses double quotes.

[Back to all lessons](../README.md)
