// Primitive data types
// int, float, bool, char 

// Integer 
// Rust has signed (+ and -) and unsigned integers (only +) types of different sizes. 
// The signed integers are i8, i16, i32, i64, and i128. 
// The unsigned integers are u8, u16, u32, u64, and u128.
fn main() {
    let x: i32 = -42;
    let y: u64 = 100;
    println!("Signed integer: {}", x);
    println!("Unsigned integer: {}", y); 

// float 
// f32, f64
    let pi: f64 = 3.14;
    println!("Value of pi: {}", pi);

// boolean values: true, false
    let is_love_worth_it: bool = true;
    println!("Is love worth it? {}", is_love_worth_it);

// character type: char
    let letter: char = 'a';
    println!("first letter of the alphabet: {}", letter);
}
