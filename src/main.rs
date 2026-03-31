struct Book {
    title: String,
    author: String,
    checked_out: bool,
}

// Function to add a book (takes ownership)
fn add_book(library: &mut Vec<Book>, book: Book) {
    library.push(book);
}

// Function to list books (immutable borrow)
fn list_books(library: &Vec<Book>) {
    println!("\nLibrary Books:");
    for book in library {
        println!(
            "Title: {}, Author: {}, Checked Out: {}",
            book.title, book.author, book.checked_out
        );
    }
}

// Function to check out a book (mutable borrow)
fn checkout_book(library: &mut Vec<Book>, title: &str) {
    for book in library {
        if book.title == title {
            if book.checked_out {
                println!("'{}' is already checked out.", title);
            } else {
                book.checked_out = true;
                println!("You checked out '{}'.", title);
            }
            return;
        }
    }
    println!("Book '{}' not found.", title);
}

fn main() {
    // Create empty library
    let mut library: Vec<Book> = Vec::new();

    // Add books (ownership moved into function)
    add_book(
        &mut library,
        Book {
            title: String::from("The Hobbit"),
            author: String::from("J.R.R. Tolkien"),
            checked_out: false,
        },
    );

    add_book(
        &mut library,
        Book {
            title: String::from("1984"),
            author: String::from("George Orwell"),
            checked_out: false,
        },
    );

    add_book(
        &mut library,
        Book {
            title: String::from("Rust Book"),
            author: String::from("Steve Klabnik"),
            checked_out: false,
        },
    );

    // List books
    list_books(&library);

    // Check out a book
    checkout_book(&mut library, "1984");

    // List again to see change
    list_books(&library);
}

