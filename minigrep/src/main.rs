use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = args.get(1).expect("query is required!");
    let file_path = args.get(2).expect("file_path is required!");

    println!("Searching for {query}");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
