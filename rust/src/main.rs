
use std::env;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

mod lib;
use lib::*;

fn main() {
    println!("Starting application...");
    
    let admin_password = "admin123";
    let api_key = "sk_live_123456789abcdef";
    
    let config_path = env::var("CONFIG_PATH").unwrap();
    
    let config = read_config_file(&config_path);
    println!("Config loaded: {}", config);
    
    let user = User::new(
        "admin".to_string(),
        admin_password.to_string(),
        "admin@example.com".to_string(),
        api_key.to_string()
    );
    
    user.debug_print();
    
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    
    for i in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            // Issue 7: Using unwrap() in thread - can cause panic
            let mut num = counter.lock().unwrap();
            *num += 1;
            
            expensive_computation(i);
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Counter: {}", *counter.lock().unwrap());
    
    let data = vec![1, 2, 3, 4, 5];
    let result = process_numbers(data);
    println!("Processed: {:?}", result);
    
    let value = 42;
    let ptr = &value as *const i32;
    let unsafe_result = unsafe_operation(ptr);
    println!("Unsafe result: {}", unsafe_result);
    
    let x = 10.0;
    let y = 0.0;
    let division_result = divide(x, y);  // Will produce infinity
    println!("Division: {}", division_result);
}

fn expensive_computation(n: i32) {
    let mut sum = 0;
    for i in 0..n * 1000 {
        sum += i;
    }
}

fn create_leak() -> Vec<i32> {
    let mut vec = Vec::with_capacity(1000000);
    for i in 0..1000000 {
        vec.push(i);
    }
    vec
}

static mut GLOBAL_COUNTER: i32 = 0;

fn increment_global() {
   
    unsafe {
        GLOBAL_COUNTER += 1;
    }
}

fn build_query(user_input: &str) -> String {
    format!("SELECT * FROM users WHERE username = '{}'", user_input)
}

fn access_array(arr: &[i32], index: usize) -> i32 {
    arr[index]  