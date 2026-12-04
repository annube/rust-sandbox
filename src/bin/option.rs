use std::process::ExitCode;

pub enum MyOption<T> {
    None,
    Some(T),
}

fn mod_x(x: &mut i32) {
    *x= -7;
}

fn mod_x2(x: & mut &mut i32) {
    **x=-6;
}

fn main() -> std::process::ExitCode {
    println!("Running: option");


    let mut x: i32 = 3;

    println!("x = {}", x);

    mod_x(&mut x);
    
    println!("mod_x(x); x = {}", x);

    mod_x2(& mut &mut x);
    
    println!("mod_x2(x); x = {}", x);

    
    ExitCode::SUCCESS

        
}
