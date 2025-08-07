use std::io;

fn main() {
    println!("Enter the first number:");
    let mut first_number = String::new();
    io::stdin().read_line(&mut first_number).expect("Failed to read line");
    let first_number: f64 = first_number.trim().parse().expect("Please type a number!");

    println!("Enter the operator (+, -, *, /):");
    let mut operator = String::new();
    io::stdin().read_line(&mut operator).expect("Failed to read line");
    let operator: char = operator.trim().chars().next().expect("Please type an operator!");

    println!("Enter the second number:");
    let mut second_number = String::new();
    io::stdin().read_line(&mut second_number).expect("Failed to read line");
    let second_number: f64 = second_number.trim().parse().expect("Please type a number!");

    let result = match operator {
        '+' => first_number + second_number,
        '-' => first_number - second_number,
        '*' => first_number * second_number,
        '/' => {
            if second_number == 0.0 {
                println!("Error: Division by zero!");
                return;
            }
            first_number / second_number
        }
        _ => {
            println!("Error: Invalid operator!");
            return;
        }
    };

    println!("Result: {}", result);
}
