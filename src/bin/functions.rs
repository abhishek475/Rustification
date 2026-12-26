//without parameters
fn my_function() {
    println!("This is a Function!");
}

//with parameters
fn sum_function(x: i32, y: i32) {
    let result = x + y;
    println!("Sum is:{}", result);
}

//with parameters and return values
fn sum_function1(x: i32, y: i32) -> i32 {
    let result = x + y;
    return result;
}

// rust conventional way to return a value instead of using the keyword return
// remove the semi colon from the end to return that value(dont use return keyword)

/*
   The reason just (result) works because in rust blocks '{}' give a value back while in
   other languages like c '{}' doesnt return anything
*/
fn sum_function2(x: i32, y: i32) -> i32 {
    let result = x + y;
    result
}

fn main() {
    my_function();
    sum_function(23, 32);
    println!("{}", sum_function1(45, 55));
    println!("{}", sum_function2(100, 200));
}
