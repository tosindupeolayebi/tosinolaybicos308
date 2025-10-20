use std::io;
  
// when mut is used, variables can be changed
// without mut, variables are immutable : error[E0384]: cannot assign twice to immutable variable `y


//  let x = 5;
//  let mut y = 10;
//  println!("x = {}, y = {}", x, y);
//  y = 15;
//  println!("Updated y = {}", y);
//}

//here rust goes line by line and skip the remaining conditions if they are true as long as the first one checked is true.

//let score = 95;
//if score >= 90 {
//    println!("Excellent");
//} else if score >= 70 {
//    println!("Good job!");
//} else if score <=40{
//  println!("Needs Remedial Practice!")
//}  else {
//    println!("Needs Improvement!");
//}

//not that .parse() converts a string to a number
// the code below allows us to convert an invalid number to a float number so the program can understand.
//  match input.trim().parse::<f64>() {
    // Ok(num) => break num,
    // Err(_) => println!("Invalid number! Please enter a valid numeric value.\n"),
  // }



