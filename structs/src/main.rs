use std::clone;

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let mut user1 = build_user(String::from("email@email.com"), String::from("username"));

    user1.email = String::from("other@email.com");

    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };

    let email = user2.email;

    println!("{email}");
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
