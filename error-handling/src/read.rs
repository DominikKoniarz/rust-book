use std::{fs, io};

// pub fn read_username_from_file() -> Result<String, io::Error> {
//     let username_file_result = File::open("hello.txt");

//     let mut username_file = match username_file_result {
//         Ok(file) => file,
//         Err(e) => return Err(e),
//     };

//     let mut username = String::new();

//     match username_file.read_to_string(&mut username) {
//         Ok(_) => Ok(username),
//         Err(e) => Err(e),
//     }
// }

// pub fn read_username_from_file() -> Result<String, io::Error> {
//     let mut username_file_result = File::open("hello.txt")?;
//     let mut username = String::new();
//     username_file_result.read_to_string(&mut username)?;
//     Ok(username)
// }

// pub fn read_username_from_file() -> Result<String, io::Error> {
//     let mut username = String::new();

//     File::open("hello.txt")?.read_to_string(&mut username)?;

//     Ok(username)
// }

pub fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}

pub fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
