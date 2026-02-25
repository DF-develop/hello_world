fn main() {
    println!("Hello, all world!");
    println!("I am learning Rust!");
    let item = "mango";
    let price = 2.5;
    let quantity = 10;
    println!("Item: {}, Price: ${}, Quantity: {}", item, price, quantity);
    // ask user name
    use std::io;
    println!("What is your name?");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read line");
    println!("Hello, {}!", name.trim());
}
