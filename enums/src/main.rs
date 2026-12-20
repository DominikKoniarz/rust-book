enum IPAddrKind {
    V4(u8, u8, u8, u8),
    V6(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        println!("Calling message");
    }
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    let to_return: u8 = match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    };

    if let Coin::Quarter = coin {
        println!("Lucky quarter!");
    } else {
        println!("Not a lucky quarter!");
    }

    to_return
}

fn log_value(value: Option<String>) {
    if let Some(v) = &value {
        println!("printing Some's value: {}", v)
    }

    match value {
        Some(v) => println!("printing Some's value: {}", v),
        _ => (),
    }
}

fn main() {
    let four = IPAddrKind::V4(127, 0, 0, 1);
    let six = IPAddrKind::V6(String::from("::1"));

    if let IPAddrKind::V4(a, b, c, d) = four {
        println!("IPv4: {}.{}.{}.{}", a, b, c, d);
    }

    if let IPAddrKind::V6(a) = six {
        println!("IPv6: {}", a)
    }

    let message = Message::Write(String::from("Hello!"));
    message.call();

    let some_number = Some(5);
    let some_char = Some("a");

    if !some_char.is_none() {
        println!("some_char has some!");
    }

    let absent_number: Option<i32> = None;

    let numbers = [some_number, absent_number];

    for number in numbers {
        match number {
            Some(value) => {
                println!("It is i32: {}", value);
            }
            None => {
                println!("It's empty!")
            }
        }
    }

    let value = value_in_cents(Coin::Nickel);
    println!("Value of a coin: {:#?}", value)
}
