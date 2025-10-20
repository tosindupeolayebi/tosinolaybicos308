use std::io;
  
fn celsius_to_fahrenheit(temp_celsius: f64) -> f64 {
    (temp_celsius * 9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celsius(temp_fahrenheit: f64) -> f64 {
    (temp_fahrenheit - 32.0) * 5.0 / 9.0
}


fn main() {
    let mut convert = String::new();

    loop {
        println!("Enter F to convert to Celsius (F) or C to Fahrenheit (C):");

        convert.clear();
        io::stdin()
            .read_line(&mut convert)
            .expect("Failed to read line");

        let convert = convert.trim().to_uppercase();

        if convert == "F" {
            let mut fahrenheit = String::new();
            println!("Enter your temperature in Fahrenheit:");
            io::stdin().read_line(&mut fahrenheit).expect("Failed to read line");

            let temp_fahrenheit: f64 = fahrenheit.trim().parse().expect("Please enter a valid number");
            let temp_celsius = fahrenheit_to_celsius(temp_fahrenheit);

            println!("Temperature: {:.2}°F", temp_fahrenheit);
            println!("Converted: {:.2}°C", temp_celsius);
            break;
        } else if convert == "C" {
            let mut celsius = String::new();
            println!("Enter your temperature in Celsius:");
            io::stdin().read_line(&mut celsius).expect("Failed to read line");

            let temp_celsius: f64 = celsius.trim().parse().expect("Please enter a valid number");
            let temp_fahrenheit = celsius_to_fahrenheit(temp_celsius);

            println!("Temperature: {:.2}°C", temp_celsius);
            println!("Converted: {:.2}°F", temp_fahrenheit);
            break;
        } else {
            println!("Invalid input! Please enter only F or C.\n");
        }
    }
}
