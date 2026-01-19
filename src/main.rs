fn main() {
    // string
    let s: &str = "Hello";

    // integer
    let x: u32 = 10;

    // float
    let y: f32 = 5.5;

    // boolean
    let z: bool = true;

    // character
    let a: char = 'R';

    // tuple
    let tup: (i32, f32, bool) = (10, 10.5, true);

    // array
    let arr: [u32; 5] = [1, 2, 3, 4, 5];

    println!("String: {}", s);
    println!("Integer: {}", x);
    println!("Float: {}", y);
    println!("Boolean: {}", z);
    println!("Character: {}", a);
    println!("First element of tuple: {}", tup.0);
    println!("First element of array: {}", arr[0]);
}
