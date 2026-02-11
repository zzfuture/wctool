use std::env;
use std::fs::File;
use std::io::Read;

fn main() {
    // Captures all command-line arguments
    let args: Vec<String> = env::args().collect();

    for i in 0..args.len() {
        if (i == 0) {
            // Nothing ftm
        } else {
            match args[i].as_str() {
                "-h" | "--help" => display_help(),
                "-c" | "--count" => {
                    count_bytes(&args, i);
                    break;
                }
                "-l" | "--lines" => {
                    count_lines(&args, i);
                    break;
                }
                "-w" | "--words" => {
                    count_words(&args, i);
                    break;
                }
                "-m" | "--mchars" => {
                    count_chars(&args, i);
                    break;
                }
                _ => println!("{} is not a recognized argument", args[i]),
            }
        }
    }
}

// Argument Functions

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
// path
fn count_bytes(args: &Vec<String>, arg_position: usize) {
    let arg = &args[arg_position];
    if (args.len() <= arg_position - 1) {
        println!("{} theres not path argument\ne.i: {} ./text.txt", arg, arg)
    } else if (args.len() > arg_position + 2) {
        println!("{} > {}", args.len(), arg_position + 1);
        println!("{} only takes one argument", arg)
    } else {
        let path = &args[arg_position + 1];
        let file_text = read_file(&path.as_str());
        let bytes = file_text.as_bytes();
        println!("{} {}", bytes.len(), &path);
    }
}
// -l --lines
// path
fn count_lines(args: &Vec<String>, arg_position: usize) {
    let arg = &args[arg_position];
    if (args.len() <= arg_position - 1) {
        println!("{} theres not path argument\ne.i: {} ./text.txt", arg, arg)
    } else if (args.len() > arg_position + 2) {
        println!("{} > {}", args.len(), arg_position + 1);
        println!("{} only takes one argument", arg)
    } else {
        let path = &args[arg_position + 1];
        let file_text = read_file(&path.as_str());
        println!("{} {}", file_text.lines().count(), &path)
    }
}

// -w --words
// path
fn count_words(args: &Vec<String>, arg_position: usize) {
    let arg = &args[arg_position];
    if (args.len() <= arg_position - 1) {
        println!("{} theres not path argument\ne.i: {} ./text.txt", arg, arg)
    } else if (args.len() > arg_position + 2) {
        println!("{} > {}", args.len(), arg_position + 1);
        println!("{} only takes one argument", arg)
    } else {
        let path = &args[arg_position + 1];
        let file_text = read_file(&path.as_str());
        println!("{} {}", file_text.split_ascii_whitespace().count(), &path)
    }
}

// -m --mchars
// path
fn count_chars(args: &Vec<String>, arg_position: usize) {
    let arg = &args[arg_position];
    if (args.len() <= arg_position - 1) {
        println!("{} theres not path argument\ne.i: {} ./text.txt", arg, arg)
    } else if (args.len() > arg_position + 2) {
        println!("{} > {}", args.len(), arg_position + 1);
        println!("{} only takes one argument", arg)
    } else {
        let path = &args[arg_position + 1];
        let file_text = read_file(&path.as_str());
        println!("{} {}", file_text.chars().count(), &path)
    }
}
// Utilities
fn read_file(path: &str) -> String {
    let mut data = String::new();
    let mut f = File::open(path).expect("Should be able to open `/etc/hosts`");
    f.read_to_string(&mut data)
        .expect("Should be able to read to string");
    return data;
}
