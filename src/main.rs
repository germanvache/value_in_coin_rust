enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    let coin = Coin::Dime;
    println!("The value of the coin is: {}", value_in_cents(coin));
    let another_coin = Coin::Quarter;
    println!("The value of the coin is: {}", value_in_cents(another_coin));
    let yet_another_coin = Coin::Penny;
    println!("The value of the coin is: {}", value_in_cents(yet_another_coin));
    let last_coin = Coin::Nickel;
    println!("The value of the coin is: {}", value_in_cents(last_coin));
}

