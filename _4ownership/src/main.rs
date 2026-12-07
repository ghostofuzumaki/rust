// 1- Each value in rust has a variable that's its owner.
// 2- There can be only one owner at a time.
// 3- When owner goes out of the scope, the value gets dropped .

// Example: Each value in rust has a variable that's its owner.
// fn main() {
//     let s1 = String::from("RUST");
//     let len = calculate_length(&s1);
//     println!("The length of the {} is {}.", s1, len)
// }
// fn calculate_length(s: &String) -> usize{
//     s.len()
// }
// 2. there can be only one owner at a time.
// fn main(){
//     let s1 = String::from("RUST");
//     let s2 = s1; // Now s2 is the new owner
//     // println!("{}",s1); // this will give error since s1 no longer owns the string
//     println!("{}",s2);
// }

// 3. When the owner goes out of the scope, the value will be dropped :)
// fn main(){
//     let s1 = String::from("RUST");
//     let len = calculate_length(&s1);
//     println!("Length of '{}' is {}.",s1,len);
    
// }
// fn printlost(s: &String){
//     println!("{}",&s1);
// }
// fn calculate_length(s: &String) -> usize{
//     s.len()
// }
fn main(){
    println!("Hello niggas");
}