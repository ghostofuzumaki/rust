fn main() {
    println!("Hello, world!");
    tell_height(180);
    human_id("Bala Girish",18,172.0);
}
fn tell_height(height: i32){
    println!("My height is : {} cm",height)
}
fn human_id(name: &str, age: u32, height: f32){
    println!("My name is {}, I am {} years old and my height is {}", name, age, height)
}