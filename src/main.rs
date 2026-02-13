use std::env;
use std::fs;
use std::fs::File;
use std::io;
use std::io::IsTerminal;
use std::io::{BufRead, Read};

fn main() {
    // Stdin Text Capture
    let mut buffer = String::new();
    let stdin = io::stdin();
    if !stdin.is_terminal() {
        stdin.is_terminal();
        io::stdin().read_to_string(&mut buffer).unwrap();
    }

    // Captures all command-line arguments
    let args: Vec<String> = env::args().collect();

    let args_number: usize = args.iter().count();

    // THERE'LL ALWAYS BE AN ARGUMENT, THE EXECUTABLE PATH
    match args_number {
        1 => return,
        2 => {
            // One argument for the executable
            // We have only two native comands for one argument
            // help and file_path which performs (count, lines, words) all of them at the same time
            // exception are count, lines, words, mchar when stdin has text like:
            // cat test.txt | wc_tool.exe -w -> performs count_words of the test.txt through stdin input

            let command = &args[1];

            match command.as_str() {
                "-h" | "--help" => {
                    display_help();
                }
                "-c" | "--count" => {
                    count_bytes(&buffer);
                }
                "-l" | "--lines" => {
                    count_lines(&buffer);
                }
                "-w" | "--words" => {
                    count_words(&buffer);
                }
                "-m" | "--mchars" => {
                    count_chars(&buffer);
                }
                _ => {
                    // Check if its a file path
                    if file_exists(command) {
                        let text = read_file(command);
                        count_lines(&text);
                        count_words(&text);
                        count_bytes(&text);
                        println!("{}", &command);
                    }
                }
            }
        }
        3 => {
            // Two arguments
            // We assume the first is for the comand and the second one is the path of the file
            let command = &args[1];
            let path = &args[2];

            if file_exists(&path) {
                let text = read_file(&path);
                match command.as_str() {
                    "-c" | "--count" => {
                        count_bytes(&text);
                        println!("{}", &path);
                    }
                    "-l" | "--lines" => {
                        count_lines(&text);
                        println!("{}", &path);
                    }
                    "-w" | "--words" => {
                        count_words(&text);
                        println!("{}", &path);
                    }
                    "-m" | "--mchars" => {
                        count_chars(&text);
                        println!("{}", &path);
                    }
                    _ => println!("{} is not a recognized argument", &command),
                }
            }
        }
        _ => println!("Too many arguments, see -help command"),
    }
}

// Commands

// -h --help
fn display_help() {
    let text = "
        Super simple cli program that mimics a wc tool from unix systems.

        Options:
          -h, --help       output information about builtin commands
          -c, --count      output number of bytes from a text file
          -l, --lines      output number of lines from a text file
          -w, --words      output number of words from a text file
          -m, --mchars     output number of characters from a text file
          e.i -command arg1";
    println!("{}", text);
}

// -c --count
// text

fn count_bytes(text: &str) {
    print!("{} ", text.as_bytes().len());
}
// -l --lines
// text

fn count_lines(text: &str) {
    print!("{} ", text.lines().count())
}

// -w --words
// path
fn count_words(text: &str) {
    print!("{} ", text.split_ascii_whitespace().count())
}

// -m --mchars
// path
fn count_chars(text: &str) {
    print!("{} ", text.chars().count())
}

// Utilities

fn read_file(path: &str) -> String {
    let mut data = String::new();
    let mut f = File::open(path).expect("Should be able to open `/etc/hosts`");
    f.read_to_string(&mut data)
        .expect("Should be able to read to string");
    return data;
}

fn file_exists(path: &str) -> bool {
    match fs::exists(path) {
        Ok(true) => {
            return true;
        }
        // Not a file
        Ok(false) => {
            println!("Command not recognized, use -help command.");
            return false;
        }
        // Error
        Err(e) => {
            println!("Error: {}", e);
            return false;
        }
    }
}
