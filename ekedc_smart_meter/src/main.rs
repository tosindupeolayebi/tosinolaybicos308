use std::io;

fn total_bill(electricity_used:f64, fee_per_unit:f64) -> f64 {
    electricity_used * fee_per_unit  
}

fn main() {
    
    let electricity_used = loop{

        let mut power = String::new();
        println!("Enter the number of units use this month in kWh");
        io::stdin().read_line(&mut power).expect("Failed to read input");

        let _power : f64 = match power.trim().parse() {
            Ok(num) => break num,
            Err(_) =>{
                println!("Please enter a valid number");
                continue;
            }
        };
    };
    
    
    if electricity_used > 200.00 {
        let fee_per_unit = 30.00;
        let total = total_bill(electricity_used,fee_per_unit);
        println!("Your total bill for the {:.2}kwh is ₦{:.2}", electricity_used, total);
    } else if electricity_used > 100.00 {
        let fee_per_unit = 25.00;
        let total = total_bill(electricity_used,fee_per_unit);
        println!("Your total bill for the {:.2}kwh is ₦{:.2}", electricity_used, total);
    } else {
        let fee_per_unit = 20.00;
        let total = total_bill(electricity_used,fee_per_unit);
        println!("Your total bill for the {:.2}kwh is ₦{:.2}", electricity_used, total);
    }
}
