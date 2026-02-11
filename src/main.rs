use std::env;
use std::fs;
use std::fs::File;
use std::io::Read;

fn main() {
    // Captures all command-line arguments
    let args: Vec<String> = env::args().collect();
    // Try to check if we can perform
    // all the functions for one file
    if (args.len() == 2) {
        let arg = &args[1];
        // let error_msg = format!("Can't check existence of file {arg}");
        match fs::exists(&arg) {
            Ok(true) => {
                no_command(&args[1]);
                return;
            }
            Ok(false) => {}
            Err(e) => {
                println!("Error: {}", e);
                return;
            }
        }
    }
    let mut last_index_looped = 0;
    for i in 0..args.len() {
        let arg = &args[i];
        if (i == 0) {
            // Nothing ftm
        } else {
            last_index_looped = i;
            match arg.as_str() {
                "-h" | "--help" => {
                    display_help();
                    break;
                }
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
    if (args.len() > last_index_looped + 1) {
        print!("{}", &args[&last_index_looped + 1]);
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
        print!("{} ", bytes.len());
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
        print!("{} ", file_text.lines().count())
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
        print!("{} ", file_text.split_ascii_whitespace().count())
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
        print!("{} ", file_text.chars().count())
    }
}
// path
fn no_command(path: &String) {
    let fake_arg = "fake_arg".to_string();
    let fake_args: Vec<String> = vec![fake_arg.to_owned(), fake_arg.to_owned(), path.to_owned()];
    count_lines(&fake_args, 1);
    count_words(&fake_args, 1);
    count_bytes(&fake_args, 1);
    print!("{}", path);
}
// Utilities
fn read_file(path: &str) -> String {
    let mut data = String::new();
    let mut f = File::open(path).expect("Should be able to open `/etc/hosts`");
    f.read_to_string(&mut data)
        .expect("Should be able to read to string");
    return data;
}
