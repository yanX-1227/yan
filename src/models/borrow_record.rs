use chrono::{Date, Utc};

pub struct BorrowRecord {
    pub id: String,
    pub user_id: String,
    pub book_isbn: String,
    pub borrow_date: Date<Utc>,
    pub due_date: Date<Utc>,
    pub return_date: Option<Date<Utc>>,
}

impl BorrowRecord {
    pub fn new(id: String, user_id: String, book_isbn: String, borrow_date: Date<Utc>, due_date: Date<Utc>) -> Self {
        Self {
            id,
            user_id,
            book_isbn,
            borrow_date,
            due_date,
            return_date: None,
        }
    }

    pub fn is_overdue(&self) -> bool {
        let today = Utc::now().date();
        if let Some(return_date) = &self.return_date {
            return_date > &self.due_date
        } else {
            today > self.due_date
        }
    }

    pub fn return_book(&mut self) {
        self.return_date = Some(Utc::now().date());
    }

    pub fn calculate_fine(&self, calculator: &dyn FineCalculator) -> f64 {
        if self.is_overdue() {
            let days_overdue = if let Some(return_date) = &self.return_date {
                return_date.signed_duration_since(self.due_date).num_days()
            } else {
                Utc::now().date().signed_duration_since(self.due_date).num_days()
            };
            calculator.calculate_fine(days_overdue)
        } else {
            0.0
        }
    }
}

pub trait FineCalculator {
    fn calculate_fine(&self, days_overdue: i64) -> f64;
}

pub struct DefaultFineCalculator {
    pub daily_rate: f64,
}

impl FineCalculator for DefaultFineCalculator {
    fn calculate_fine(&self, days_overdue: i64) -> f64 {
        self.daily_rate * days_overdue as f64
    }
}
