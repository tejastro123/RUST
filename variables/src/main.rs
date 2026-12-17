use std::io;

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

  let _spaces = "   ";
  let _spaces = _spaces.len();
  // let mut spaces = "   ";
  // spaces = spaces.len();

  // integer types
  let guess: u32 = "42".parse().expect("Not a number!");
  println!("The value of x is: {guess}");

  // floating point types
  let x = 2.0; // f64
  println!("{x}");
  let y: f32 = 3.0; // f32
  println!("{y}");

  // numeric operations
  let a = 5.0; 
  let b = 3.0;
  // addition
  let sum = a + b;
  // subtraction
  let difference = a - b;
  // multiplication
  let product = a*b;
  // division
  let quotient = a/b;
  let truncated = -5 / 3; // Results in -1
  // remainder
  let remainder = a % b;
  println!("sum: {sum}");
  println!("difference: {difference}");
  println!("product: {product}");
  println!("quotient: {quotient}");
  println!("truncated: {truncated}");
  println!("remainder: {remainder}");

  // boolean types
  let t = true;
  let f: bool = false; // with explicit type annotation
  println!("{t}");
  println!("{f}");

  // character types
  let c = 'z';
  let z: char = 'ℤ'; // with explicit type annotation
  let cat = '😻';
  println!("{c}, {z}, {cat}");

  // tuple types
  // let tup: (i32, f64, u8) = (500, 6.4, 1);
  let tup = (500, 6.4, 1);
  let (x, y, z) = tup;
  println!("The value of x is: {x}");
  println!("The value of y is: {y}");
  println!("The value of z is: {z}");

  let x1 = tup.0;    
  let y1 = tup.1;
  let z1 = tup.2;
  println!("{x1}, {y1}, {z1}");

  // array type
  // let a: [i32; 5] = [1, 2, 3, 4, 5];
  let a = [1, 2, 3, 4, 5];
  let _s = [3; 5];
  let first = a[0];
  let second = a[1];
  println!("first: {first}, second: {second}");

  println!("Please enter an array index.");
  let mut index = String::new();

  io::stdin()
      .read_line(&mut index)
      .expect("Failed to read line");

  let index: usize = index
      .trim()
      .parse()
      .expect("Index entered was not a number");

  let element = a[index];
  println!("The value of the element at index {index} is: {element}");


  
}