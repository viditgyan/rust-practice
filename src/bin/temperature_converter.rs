use std::io;

fn main() {
    // 1. Mutable variables to store user input
    let mut temp_input = String::new();
    let mut unit_input = String::new();

    // Ask for the temperature
    println!("Enter the temperature value:");
    io::stdin()
        .read_line(&mut temp_input)
        .expect("Failed to read temperature");

    // Shadowing: convert the string into an immutable f64 floating-point number
    let temp: f64 = temp_input
        .trim()
        .parse()
        .expect("Please enter a valid number!");

    // Ask for the unit
    println!("Enter the unit (C for Celsius, F for Fahrenheit):");
    io::stdin()
        .read_line(&mut unit_input)
        .expect("Failed to read unit");

    // Clean up whitespace and make the unit uppercase (immutable)
    let unit = unit_input.trim().to_uppercase();

    // 2. Perform the conversion using basic arithmetic
    if unit == "C" {
        let converted = (temp * 9.0 / 5.0) + 32.0;
        println!("{:.2}°C is equal to {:.2}°F", temp, converted);
    } else if unit == "F" {
        let converted = (temp - 32.0) * 5.0 / 9.0;
        println!("{:.2}°F is equal to {:.2}°C", temp, converted);
    } else {
        println!("Invalid unit! Please run the program again and enter C or F.");
    }
}
