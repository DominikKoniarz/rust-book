use rand::prelude::*;
use std::collections::HashMap;

fn random_numbers() -> Vec<u32> {
    let mut rng = rand::rng();

    let mut nums: Vec<u32> = (0..99).map(|_| rng.random_range(1..=100)).collect();

    nums.push(nums[0]);

    nums
}

enum Letter {
    Vowel,
    Consonant,
}

fn classify(c: &char) -> Letter {
    if !c.is_ascii_alphabetic() {
        panic!("Panicked");
    }

    match c.to_ascii_lowercase() {
        'a' | 'e' | 'i' | 'o' | 'u' => Letter::Vowel,
        _ => Letter::Consonant,
    }
}

fn main() {
    let mut nums = random_numbers();

    nums.sort();

    let len = nums.len();

    let median = if len % 2 == 0 {
        (nums[len / 2 - 1] as f64 + nums[len / 2] as f64) / 2.0
    } else {
        nums[len / 2] as f64
    };

    println!("Median: {}", median);

    let mut occurrences = HashMap::new();

    for num in nums {
        let entry = occurrences.entry(num).or_insert(0);
        *entry += 1;
    }

    let mut sorted_by_key: Vec<_> = occurrences.iter().collect();
    sorted_by_key.sort_by(|a, b| b.1.cmp(a.1));

    let (key, value) = sorted_by_key[0];

    println!("Key: {key} occured {value} times");

    // PIG LATING
    let words = [
        "apple",
        "banana",
        "cherry",
        "date",
        "elderberry",
        "fig",
        "grape",
        "honeydew",
        "kiwi",
        "lemon",
        "mango",
        "nectarine",
        "orange",
        "pear",
        "plum",
        "peach",
        "pineapple",
        "raspberry",
        "strawberry",
        "tangerine",
        "watermelon",
    ];

    let pig_latin = words.map(|word| {
        let mut chars = word.chars();
        let first_letter = chars.next().unwrap();

        let val = classify(&first_letter);

        let pig = if let Letter::Consonant = val {
            format!("{}-{}ay", chars.as_str(), first_letter)
        } else {
            format!("{}-hay", chars.as_str())
        };

        pig
    });

    for word in &pig_latin {
        println!("{word}");
    }

    // println!("{:?}", pig_latin);
}

// fn get_first_letter(str: &str) -> char {
//     if let Some(c) = str.chars().next() {
//         c
//     } else {
//         panic!()
//     }
// }
