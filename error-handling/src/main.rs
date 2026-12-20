use std::{
    error::Error,
    fs::{File, OpenOptions},
    io::{ErrorKind, Write},
    time::{SystemTime, UNIX_EPOCH},
};

mod read;

// fn main() {
//     // let v = vec![1, 2, 3];
//     // // panics
//     // v[99];

//     let greeting_file_result = File::open("hello.txt");

//     let mut greeting_file = match greeting_file_result {
//         Ok(file) => file,
//         Err(error) => match error.kind() {
//             ErrorKind::NotFound => match File::create("hello.txt") {
//                 Ok(f) => f,
//                 Err(err) => panic!("Problem creating a file: {err:?}"),
//             },
//             _ => {
//                 panic!("Problem opening a file: {error:?}")
//             }
//         },
//     };

//     let mut greeting_file = OpenOptions::new()
//         .append(true)
//         .create(true)
//         .open("hello.txt")
//         .unwrap();

//     let now = SystemTime::now()
//         .duration_since(UNIX_EPOCH)
//         .expect("system clock before Unix epoch");

//     greeting_file
//         .write_fmt(format_args!("Writing: {}\n", now.as_millis()))
//         .unwrap();

//     read::read_username_from_file().unwrap();
// }

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;

    Ok(())
}
