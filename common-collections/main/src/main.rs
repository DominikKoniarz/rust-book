use std::collections::HashMap;

enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn print_map(map: &HashMap<String, i32>) {
    println!("\nPrinting a map:");

    for (key, value) in map {
        println!("{key}: {value}");
    }
}

fn main() {
    let mut v: Vec<i32> = Vec::new();
    let _v = vec![1, 2, 3];

    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    v.push(6);

    let third = &v[2];
    println!("The third element is {third}");

    let third = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is not third element"),
    }

    let v = vec![100, 32, 57];
    for i in &v {
        println!("Value is: {i}");
    }

    let mut v = v;
    for i in &mut v {
        *i += 50;
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    for r in &row {
        match r {
            SpreadsheetCell::Float(a) => {
                println!("It is an f64: {a}")
            }
            SpreadsheetCell::Int(b) => println!("It is an int32: {b}"),
            SpreadsheetCell::Text(c) => println!("It is a String: {c}"),
        }
    }

    let test: Vec<i32>;

    {
        let v = vec![1, 2, 3, 4];

        test = v;

        // won't compile
        // v.push(1);
    }

    if let Some(i) = test.get(1) {
        println!("{i}");
    }

    // STRINGS

    let mut s = String::from("Hello");

    // let result = s.to_string();

    println!("s value: {s}");

    s.push_str(" World");

    println!("s value: {s}");

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let _s3 = s1 + &s2;

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    // s1 ownership is moved here
    let _s = s1 + "-" + &s2 + "-" + &s3;

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    println!("s is: {s}");

    let str = String::from("Зд");

    for c in str.chars() {
        println!("{c}");
    }

    for b in str.bytes() {
        println!("{b}");
        println!("{:x?}", b);
    }

    let str = String::from("Dominik Koniarz");

    if str.contains("Dom") {
        println!("String contains \"Dom\"");
    }

    let str = str.replace("Dominik", "Konrad");

    println!("{str}");

    // HashMap

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    // scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    // let score = scores.get(&team_name);
    let score = scores.get(&team_name).copied().unwrap_or(0);

    println!("Blue team score is {:?}", score);

    print_map(&scores);

    scores.entry(String::from("Yellow")).or_insert(55);

    print_map(&scores);

    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");

    // https://doc.rust-lang.org/book/ch08-03-hash-maps.html#summary
}
