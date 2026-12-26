fn main() {
    // if else else if
    let num1 = 5;

    if num1 > 5 {
        println!("Greater than 5");
    } else if num1 == 5 {
        println!("Equals 5");
    } else {
        println!("Less than 5");
    }

    //while loop
    let mut num2 = 5;

    while num2 > 0 {
        println!("{}", num2);
        num2 -= 1;
    }

    //rust specific loop keyword
    let mut num3 = 5;

    loop {
        if num3 <= 0 {
            break;
        }
        println!("{}", num3);
        num3 -= 1;
    }

    //for loop (rust specific)
    let mut arr = [1,2,3,4,5];

    //read only we use iter()
    for element in arr.iter() {
        println!("values is:{}",element);
    }

    //for write we use iter_mut()
    for element in arr.iter_mut() {
        *element += 1;
    }

    //range in for loop
    // prints the value from 1 to 4, includes 1 but excludes 5
    for number in 1..5 {
        println!("{}",number);
    }
    
}
