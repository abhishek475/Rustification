fn main() {
    // if type is not mentioned in a number then it uses i32
    // by default all variables are immutable in rust
    let x = 35;

    // const type should be defined (u32 in this eg)
    // also the value should be defined
    // general convention is const should be full capital
    // cannot be shadowed or added mut

    const COUNT: u32 = 1000;

    // mut is added after let to make the variable mutable
    let mut y = 40;

    //representation
    let a: i32 = 98_500; //rust ignores the underscore used for better readability
    let b: i32 = 0xff; //hexadecimal
    let c: i32 = 0o77; //octal
    let d: f32 = 5.45; //floating point number
}
