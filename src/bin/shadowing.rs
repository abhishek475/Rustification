fn main() {
    //basic shadowing
    let weight = 1250;
    println!("{}", weight);
    let weight = 1300;
    println!("{}", weight);

    // shadowing + type change
    let weight = "1250";
    let weight: u32 = weight.parse().unwrap();
    println!("{}", weight);
}
