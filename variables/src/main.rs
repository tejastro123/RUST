fn main(){
    // mutable variables
    let x = 5;
    println!("the value of x is: {x}");

    // constants declaration
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("the value of x is: {THREE_HOURS_IN_SECONDS}");

    // shadowing the variable
    let x = 5;
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }
    println!("The value of x is: {x}");

    let spaces = "   ";
    let spaces = spaces.len();
    // let mut spaces = "   ";
    // spaces = spaces.len();

    // integer types
    
}