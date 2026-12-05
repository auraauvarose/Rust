fn main() {
    println!("Hello, world!");
    println!("Hello, aura!");
    println!("Hello, budi!");
}















#[test]
fn hellow_test() {
    println!("hellow test");
}

#[test] // membuat variable 
fn test_variable() {
    let name= "Aura Budi";
    println!("hai, {}", name);
}

#[test] // test mutable variable 
fn test_mutable_variable() {
    let mut name= "Aura Budi";
    println!("hai, {}", name);

    // memperbarui variable name
    name = "Mamak";
    println!("hai, {}", name);
}

#[test] // shadowing 
fn shadowing() {
    let name= "Aura Budi";
    println!("hai, {}", name);

    // saat mengambil variabel dibawah akan mengapdopsi variable baru, ini namanya shadowing
    let name = 10;
    println!("hai, {}", name);
}

#[test] // data type
fn explicit() { // explicit menyebutkan type data sepesifik
    let age: i32 = 20;
    println!("{}", age);
}