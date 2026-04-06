use chrono::{Duration, Utc};
use 软工导论实验3::models::{book::Book, borrow_record::{BorrowRecord, DefaultFineCalculator}, user::{Student, Teacher, User}};

fn main() {
    // 测试 Student
    let student = Student {
        student_id: "S12345".to_string(),
        name: "张三".to_string(),
    };
    println!("学生: {} (ID: {}), 借阅限制: {}", student.name(), student.id(), student.borrow_limit());

    // 测试 Teacher
    let teacher = Teacher {
        teacher_id: "T67890".to_string(),
        name: "李四".to_string(),
    };
    println!("教师: {} (ID: {}), 借阅限制: {}", teacher.name(), teacher.id(), teacher.borrow_limit());

    // 测试 Book
    let mut book = Book::new(
        "9787111677796".to_string(),
        "Rust 程序设计语言".to_string(),
        "Steve Klabnik".to_string(),
        "机械工业出版社".to_string(),
    );
    println!("图书: {} (ISBN: {}), 可用: {}", book.title, book.isbn, book.available);

    // 测试借书
    let borrow_result = book.borrow();
    println!("借书结果: {}", borrow_result);
    println!("借书后可用: {}", book.available);

    // 测试还书
    book.return_book();
    println!("还书后可用: {}", book.available);

    // 测试 BorrowRecord
    let borrow_date = Utc::now().date();
    let due_date = borrow_date + Duration::days(30);
    let mut record = BorrowRecord::new(
        "BR001".to_string(),
        student.id().to_string(),
        book.isbn.clone(),
        borrow_date,
        due_date,
    );
    println!("借阅记录: ID={}, 用户ID={}, 图书ISBN={}", record.id, record.user_id, record.book_isbn);
    println!("是否逾期: {}", record.is_overdue());

    // 测试罚款计算
    let calculator = DefaultFineCalculator { daily_rate: 0.5 };
    let fine = record.calculate_fine(&calculator);
    println!("罚款金额: {:.2}", fine);

    // 测试还书
    record.return_book();
    println!("还书后: {:?}", record.return_date);
}
