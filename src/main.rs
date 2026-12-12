use std::os::unix::net::UnixDatagram;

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

#[test] // data type number
fn number() { 
    let a: i32 = 10;
    println!("{}", a);
    
    let b: f64 = 10.5; // type data float
    println!("{}", b);
}

#[test] // konversi type data number
fn number_konversion() { 
    let a: i8 = 10;
    println!("{}", a);
    
    let b: i16 = a as i16; // konversi type data dari i8 ke i16
    println!("{}", b);

    let c: i32 = a as i32;
    println!("{}", c);
}

#[test] // operator numerik
fn numeric_operator() { // pembagian, perkalian, penjumlahan, pengurangan
    let a = 10;
    let b = 10;
    let c = a * b;
    println!("{}", c);
}

#[test] // kode : augmented assignments
fn augmented_assignments() { 
    let mut a = 10;
    a *= 10;
    println!("{}", a);
    a -= 5;
    println!("{}", a);
}

#[test] // kode boolean 
fn boolean() { 
    let a = true;
    let b: bool = false;
    println!("{} and {}", a, b);
}

#[test] // comparison operators
fn comparison() { 
    let result: bool = 10 > 20; // false karena 10 tidak lebih besar dari 20
    println!("{}", result);
}

#[test] // comparison operators
fn boolean_operator() { 
    let absen = 75;
    let nilai_akhir = 800;

    let lulus = absen >= 75;
    let lulus_nilai_akhir = nilai_akhir >= 75;

    let lulus_final = lulus && lulus_nilai_akhir; // operator AND
    println!("lulus final: {}", lulus_final); 
}

#[test] // data type char
fn char_type() {
    let char1: char = 'a';
    let char2: char = 'b';
    println!("char1: {}, char2: {}", char1, char2);
} 

#[test] // tuple
fn tuple_type() {
    let data: (i32, f64, bool) = (10, 10.5, true);
    println!("{:?}", data);

    // cara mengambil data dari tuple
    let a = data.0;
    let b = data.1;
    let c = data.2;
    println!("a: {}, b: {}, c: {}", a, b, c);
}

