use std::io;

fn main() {
    println!("Enter n to compute the nth Fibonacci number:");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let n: u32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a valid positive integer.");
            return;
        }
    };

    println!("Using for loop:   F({}) = {}", n, fib_for(n));
    println!("Using while loop: F({}) = {}", n, fib_while(n));
    println!("Using loop:       F({}) = {}", n, fib_loop(n));

    match fib_checked(n) {
        Some(val) => println!("Checked (safe):   F({}) = {}", n, val),
        None => println!("Overflow! F({}) is too large to fit in a u128.", n),
    }
}

/// 1. Standard approach using a `for` loop and tuple destructuring
fn fib_for(n: u32) -> u128 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

/// 2. Approach using a `while` loop and a mutable counter
fn fib_while(n: u32) -> u128 {
    let (mut a, mut b) = (0, 1);
    let mut count = 0;

    while count < n {
        (a, b) = (b, a + b);
        count += 1;
    }
    a
}

/// 3. Approach using Rust's infinite `loop` with `break`
fn fib_loop(n: u32) -> u128 {
    let (mut a, mut b) = (0, 1);
    let mut count = 0;

    loop {
        if count >= n {
            break;
        }
        (a, b) = (b, a + b);
        count += 1;
    }
    a
}

/// 4. Bonus: Overflow-safe version returning `Option<u128>`
fn fib_checked(n: u32) -> Option<u128> {
    let (mut a, mut b) = (0_u128, 1_u128);
    for _ in 0..n {
        let next = a.checked_add(b)?;
        a = b;
        b = next;
    }
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_cases() {
        assert_eq!(fib_for(0), 0);
        assert_eq!(fib_for(1), 1);
        assert_eq!(fib_while(0), 0);
        assert_eq!(fib_while(1), 1);
        assert_eq!(fib_loop(0), 0);
        assert_eq!(fib_loop(1), 1);
    }

    #[test]
    fn test_known_values() {
        assert_eq!(fib_for(10), 55);
        assert_eq!(fib_while(10), 55);
        assert_eq!(fib_loop(10), 55);
        assert_eq!(fib_for(50), 12_586_269_025);
    }

    #[test]
    fn test_overflow_handling() {
        assert!(fib_checked(186).is_some());
        assert_eq!(fib_checked(187), None);
    }
}
