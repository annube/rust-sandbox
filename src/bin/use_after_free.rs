fn main() {
    let mut numbers = vec![1, 2, 3];

    /*
    { can be ommited since borrow checker sees first is not used
      after println
    1. Borrow an element immutably
    */
        let first = & numbers[0]; 
    // 3. Try to use the borrow
        println!("The first element is: {}", first);
    // }
    
    // 2. Try to modify the container
    numbers.push(4); 
}
