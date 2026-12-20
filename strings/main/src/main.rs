fn main() {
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

    let str = String::from("ひ");
    println!("{:?}", &str.len());
}
