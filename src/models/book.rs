pub struct Book {
    pub isbn: String,
    pub title: String,
    pub author: String,
    pub publisher: String,
    pub available: bool,
}

impl Book {
    pub fn new(isbn: String, title: String, author: String, publisher: String) -> Self {
        Self {
            isbn,
            title,
            author,
            publisher,
            available: true,
        }
    }

    pub fn borrow(&mut self) -> bool {
        if self.available {
            self.available = false;
            true
        } else {
            false
        }
    }

    pub fn return_book(&mut self) {
        self.available = true;
    }
}
