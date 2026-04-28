//Simple terminal calculator
//Currently supports addition only

use std::io;
fn main() {
    //three 8-byte floats serving as operands and a result
    let n1: f64;
    let n2: f64;
    let result: f64;

    //two temporary strings for read_line output
    let mut temp = String::new();
    let mut temp2 = String::new();
    //TODO Learn why Rust doesn't allow reusing of the same temp string in both read_line cases

    //First operand input:
    println!("Please input the first number:");
    io::stdin().read_line(&mut temp).expect("Invalid number");
    
    //Conversion of string to int:
    //trim() is used to get rid of whitespaces
    //.parse::<type>() is used to parse the string to an 8-byte float
    //No idea what .unwrap() does yet
    n1 = temp.trim().parse::<f64>().unwrap();
    
    //Second operand input:
    println!("Please input the second number:");
    io::stdin().read_line(&mut temp2).expect("Invalid number");
    n2 = temp2.trim().parse::<f64>().unwrap();
    //NOTE
    //.parse() also supports negative numbers

    //n1+=n2;
    //It is impossible to assign the result to n1, because it's not mutable
    //and cannot be reassigned once initialized. Instead, we write the result to a new variable:
    result = n1+n2;
    

    //Rust converts float to string automatically
    println!("The result is {result}")

}
