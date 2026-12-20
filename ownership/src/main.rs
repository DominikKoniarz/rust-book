fn takes_ownership(_some_string: String) {
    // println!("{}", some_string);
}

fn takes_and_gives_back(some_string: String) -> String {
    some_string
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// Will not compile
// fn dangle() -> &String {
//     let s = String::from("hello");

//     &s
// }

fn no_dangle() -> String {
    let s = String::from("hello");

    s
}

fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn _first_word_rewritten(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    return &s[..];
}

fn main() {
    let _s = "hello";

    let mut s = String::from("hello");

    s.push_str(", world!");

    println!("{}", s);

    let x = 5;
    let _y = x;

    let s1 = String::from("hello");
    let s2 = s1;

    // won't work because s1 is moved to s2
    // println!("{}", s1);

    println!("{}", s2);

    let a1 = [1, 2, 3];
    let a2 = a1;

    println!("{:?}", a1);
    println!("{:?}", a2);

    // let mut s = String::from("hello");
    // s = String::from("ahoy");
    // println!("{s}, world!")

    let s = String::from("hello");

    takes_ownership(s);

    // won't work because s is moved to takes_ownership
    // println!("{}", s);

    let mut s2 = String::from("world");

    s2 = takes_and_gives_back(s2);

    println!("{}", s2);

    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("{len}");

    let mut s = String::from("hello");
    change(&mut s);
    println!("{s}");

    let mut s2 = String::from("hello");

    let r2 = &mut s2;
    change(r2);
    println!("{r2}");

    // let reference_to_nothing = dangle();
    let reference = no_dangle();

    println!("{reference}");

    let mut s = String::from("hello world");

    let l = first_word(&s);

    s.clear();

    println!("{s} {l}");

    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];

    println!("{hello} {world}");

    // PRODUCES COMPILER ERROR DUE TO THE USE OF STRING SLICE
    // let mut s = String::from("hello world");

    // let word = first_word_rewritten(&s);

    // s.clear();

    // println!("the first word is: {word}");

    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3];

    assert_eq!(slice, &[2, 3])
}
