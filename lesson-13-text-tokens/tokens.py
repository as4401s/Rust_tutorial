"""Lesson 13 (Python twin): text to token IDs in plain Python.

What it does: the same steps as main.rs: tokenize, build a vocabulary with ID 0 for unknown words, encode a sentence.
What it needs: Python 3 only.
How to run:    python3 tokens.py
What to expect: the same vocabulary, counts and IDs as the Rust program.
"""
from collections import Counter


def tokenize(text):
    """Lowercase, remove punctuation, split into word tokens."""
    words = ("".join(c for c in w if c.isalnum()) for w in text.lower().split())
    return [w for w in words if w]


def build_vocabulary(tokens):
    """ID 0 is <unk>; every new word gets the next free ID."""
    id_to_token = ["<unk>"]
    token_to_id = {"<unk>": 0}
    for token in tokens:
        if token not in token_to_id:
            token_to_id[token] = len(id_to_token)
            id_to_token.append(token)
    return id_to_token, token_to_id


def encode(sentence, token_to_id):
    """Turn a sentence into IDs; unknown words become 0."""
    return [token_to_id.get(t, 0) for t in tokenize(sentence)]


def main():
    corpus = "Rust is fast. Rust is safe. Python is friendly. Rust and Python work together."
    tokens = tokenize(corpus)
    print(f"{len(tokens)} tokens: {tokens}")
    id_to_token, token_to_id = build_vocabulary(tokens)
    print("vocabulary size:", len(id_to_token))
    for i, token in enumerate(id_to_token):
        print(f"  id {i}: {token}")
    ranked = sorted(Counter(tokens).items(), key=lambda kv: (-kv[1], kv[0]))
    print("most common:", ranked[:3])
    sentence = "Rust loves Python"
    print(f"'{sentence}' ->", encode(sentence, token_to_id))


if __name__ == "__main__":
    main()
