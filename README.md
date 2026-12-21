# Rust Text Analyser

A simple command line text analyser using rust. It read text from the user and voila!!! it shows the basic statistics about the text you entered.

## Features

- Count bytes read
- Count characters
- Count total words
- Count unique words
- Display word frequency
- Remove ASCII punctuation (! , . @ # $ % ^ " ')
- Convert letters to lowercase

## Demo

![Rust Text Analyser Demo](assets/demo.gif)

## How to run

Clone the repo:

``` PowerShell
git clone https://github.com/amirzulfadhli/rust_test_analyser.git
cd rust_test_analyser
```

Run the application in any terminal you have:

```PowerShell
cargo run
```

Enter any text to test it!! :)

### Example 

```text
Enter text:
Hello HELLO hello !!!

Statistics
Bytes read   : 23
Characters   : 21
Total words  : 3
Unique words : 1

Word frequency
hello : 3
```

## Current limitation that I found

- Only supports single line input
- It only remove surrounding punctuation
- Word frequency data are not sorted
- Bytes read includes the input line ending 

## What I learned

I started this project to learn rust and understand how program or machine learning text processing works. While developing this project, I leanred rust function, ownership and borrowing, iterators, map, filter, HashMap, tokenization and text normalization. I believe that the program can be compact more and be done better.

## AI Disclosure

No AI usage is used for exact code generation of the program. I only used it as a tool to learned Rust faster and efficienlty. AI may be involved in future developement as the program becomes more complicated than current implementation

**Build for Hach Club**