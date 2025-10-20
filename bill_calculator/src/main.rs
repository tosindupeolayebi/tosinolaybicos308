use std::io;

fn discount_amount(original_bill:f64, discount_applied:f64) -> f64{
    original_bill * discount_applied
}

fn final_bill(original_bill:f64, discount_applied:f64) -> f64{
    let discount = discount_amount(original_bill, discount_applied);
    original_bill - discount
}

fn main() {
    let original_bill = loop{
    let mut bill = String::new();
    println!("Enter the Original bill");

    io::stdin().read_line(&mut bill).expect("Failed to read input");

    let _bill : f64 = match bill.trim().parse() {
        Ok(num) => break num, // valid number, exit loop
        Err(_) => {
            println!("Invalid input! Please enter a valid number.\n");
            continue;
        }
    };
  };
  
  
  if original_bill > 10000.00 {
    let discount_applied = 0.15;
    let final_amount = final_bill(original_bill, discount_applied);

    println!("Original bill: ₦{:.2} ", original_bill);
    println!("Discount Aplied: {:.0}%", discount_applied * 100.00);
    println!("Final Bill: ₦{:.2}", final_amount);
  } else if original_bill > 5000.00 {
    let discount_applied = 0.05;
    let final_amount = final_bill(original_bill, discount_applied);

    println!("Original bill: ₦{:.2} ", original_bill);
    println!("Discount Aplied: {:.0}%", discount_applied * 100.00);
    println!("Final Bill: ₦{:.2}", final_amount);
  }
}
