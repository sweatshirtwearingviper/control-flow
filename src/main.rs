fn main() {
    let number = 7;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    // An if statement must check a boolean condition
    // This does not compile
    //let number = 3;
    //if number {
    //    println!("This is a number")
    //}

    // This does
    let number = 3;
    if number != 0 {
        println!("number was something other than zero");
    }

    // Multiple conditions can be handled with if else
    // Note: This is not ideal for this application as 6
    // is divisible by 3 and 2
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3 or 2");
    }

    // if is an expression, so it can be used in a let statement
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {number}");

    // Blocks of code evaluate to the last expression in them
    // Because of this, each arm of if must be the same type
    // Does not compile
    // let number = if condition { 5 } else { "six" };
}
