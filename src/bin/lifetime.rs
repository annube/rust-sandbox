struct Book<'a> {
    title: &'a str,
}

fn main() {
    let my_book: Book; // Define the struct variable

    {
        // 1. Create a local string inside this short-lived scope
        let _local_title = String::from("Rust Programming");

        // 2. Try to store a reference to it in the 'outer' struct
        my_book = Book { title: "Rust Programming" };

    } // <--- local_title is dropped (deallocated) here!

    // 3. Try to use the book's title after the data is gone
    println!("The book title is: {}", my_book.title);
}
