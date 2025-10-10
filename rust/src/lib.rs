// ============================================
// FILE 1: src/lib.rs
// ============================================

use std::fs::File;
use std::io::Read;

/// Calculates the factorial of a number
/// WARNING: Multiple issues in this function!
pub fn factorial(n: u64) -> u64 {
    // Issue 1: No input validation - will overflow for large numbers
    // Issue 2: No handling of n = 0 case properly
    let mut result = 1;
    for i in 1..n {  // Issue 3: Off-by-one error! Should be 1..=n
        result = result * i;  // Issue 4: No overflow checking
    }
    result
}

/// Reads a file and returns its contents
/// WARNING: Poor error handling!
pub fn read_config_file(path: &str) -> String {
    // Issue 1: Uses unwrap() - will panic on errors
    let mut file = File::open(path).unwrap();
    
    let mut contents = String::new();
    // Issue 2: Another unwrap() - bad error handling
    file.read_to_string(&mut contents).unwrap();
    
    // Issue 3: No validation of file contents
    contents
}

pub fn divide(a: f64, b: f64) -> f64 {
    // Issue 1: No check for division by zero
    // Issue 2: No check for NaN or infinity
    a / b
}

/
pub struct User {
    pub username: String,
    pub password: String,  // Issue 1: Storing password as plain text!
    pub email: String,
    pub api_key: String,   // Issue 2: No encryption for API key
}

impl User {
    pub fn new(username: String, password: String, email: String, api_key: String) -> Self {
   
        User {
            username,
            password,
            email,
            api_key,
        }
    }
    
    // Issue: Prints sensitive data to stdout - security risk!
    pub fn debug_print(&self) {
        println!("User: {}, Password: {}, API Key: {}", 
                 self.username, self.password, self.api_key);
    }
}


pub fn process_numbers(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    
    // Issue 1: Inefficient - creates new vector each iteration
    for num in numbers {
        // Issue 2: Unnecessary cloning and allocation
        let mut temp = result.clone();
        temp.push(num * 2);
        result = temp;
    }
    
    // Issue 3: Could use map() and collect() for better performance
    result
}

pub fn unsafe_operation(ptr: *const i32) -> i32 {
    // Issue 1: Unsafe block without proper validation
    // Issue 2: No null pointer check
    unsafe {
        *ptr  // Issue 3: Dereferencing raw pointer without safety guarantees
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factorial() {
        // Issue: Incomplete test coverage
        assert_eq!(factorial(5), 120);  // This will fail due to off-by-one error!
        // Missing edge cases: 0, 1, large numbers
    }
    
    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0), 5.0);
        // Issue: Not testing division by zero case
    }
}

