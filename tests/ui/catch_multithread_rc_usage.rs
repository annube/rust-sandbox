use std::rc::Rc;
use std::thread;

fn main() {
    let rc_data = Rc::new(5);
    
    // Versuchsweise an einen Thread übergeben:
    thread::spawn(move || {
        println!("{}", rc_data);
    });
}
