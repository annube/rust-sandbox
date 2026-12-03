
fn main() {
    let a = 13u8;
    let b = 7u32;
    let mut c = a as u32 + b;
    println!("{}", c);
    c=10;
    let t = true;
    println!("{} {}", t as u8, c != 0);
}
