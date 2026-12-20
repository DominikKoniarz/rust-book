mod back_of_house {
    pub enum Apetizer {
        Soup,
        Salad,
    }

    impl Apetizer {
        pub fn to_string(&self) -> &str {
            match self {
                self::Apetizer::Salad => "Salad",
                self::Apetizer::Soup => "Soup",
            }
        }
    }

    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("apple"),
            }
        }
    }
}

mod front_of_house;

use crate::front_of_house::hosting;
use std::collections::HashSet;

pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();

    // allowed thanks to "use"
    hosting::add_to_waitlist();

    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("other");

    let order1 = back_of_house::Apetizer::Salad;

    println!("First order: {}", order1.to_string());

    let mut set: HashSet<i32> = HashSet::new();
    set.insert(123);
}

// mod customer {
//     use crate::front_of_house::hosting;

//     pub fn eat_at_restaurant() {
//         // Absolute path
//         crate::front_of_house::hosting::add_to_waitlist();

//         // Relative path
//         front_of_house::hosting::add_to_waitlist();

//         // allowed thanks to "use"
//         hosting::add_to_waitlist();

//         let mut meal = back_of_house::Breakfast::summer("Rye");
//         meal.toast = String::from("other");

//         let order1 = back_of_house::Apetizer::Salad;
//     }
// }
