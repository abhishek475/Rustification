fn main() {
    let tup = ("Abhishek", 21);
    let (name, age) = tup;
    println!("Name:{}\nAge:{}", name, age);

    //dot notation(tuples)
    let Name = tup.0;
    let Age = tup.1;
    println!("Name:{}\nAge:{}", Name, Age);

    //An array in rust is fixed in size ,no appends,no popping
    //array declaration and accessing
    let arr = [1, 2, 3, 4, 5];
    println!("{}", arr.len());

    //declaring array and filling the array with a custom value
    //An array should always have values ,like in this we made an empty array so we filled the space with zero
    // The underscore '_' in [i32;_] is like telling rust to count instead of us entering the length of array
    let arr: [i32; _] = [1, 2, 3, 4, 5];
    let mut arr1: [i32; _] = [0; 8];

    //changing the value in an array
    arr1[1] = 5;
    println!("{:?}", arr1);
}
