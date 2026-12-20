use std::fmt::Display;

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn test(test: String) -> String {
    let xd = String::from("test");
    xd
}

// won't compile
// fn test<'a>() -> &'a str {
//     let test = String::from("test");
//     &test
// }

// won't compile
// fn test<'a>(a: &'a str) -> &'a str {
//     let test = String::from(a);
//     &test
// }

// won't compile
// fn test<'a>() -> &'a Vec<i32> {
//     let test = vec![1, 2, 3];
//     &test
// }

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}

fn main() {
    // let r;

    // {
    //     let x = 5;
    //     r = &x;
    // }

    // println!("r: {r}");

    let x = 5;

    let r = &x;

    println!("r: {r}");

    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");

    let string1 = String::from("long string is long");

    {
        let string2 = String::from("xyz");
        let result = longest(&string1, &string2);
        println!("The longest string is {result}");
    }

    // will fail
    // let string1 = String::from("long string is long");

    // let result;
    // {
    //     let string2 = String::from("xyz");
    //     result = longest(&string1, &string2);
    // }
    // println!("The longest string is {result}");

    let xd1 = String::from("test");
    let xd2 = test(xd1);
    println!("xd2: {xd2}");

    let some_kind_of_string = String::from("test . xd 123");
    let first_sentence = some_kind_of_string.split(".").next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
