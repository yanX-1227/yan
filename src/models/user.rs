pub trait User {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn borrow_limit(&self) -> u32;
}

pub struct Student {
    pub student_id: String,
    pub name: String,
}

impl User for Student {
    fn id(&self) -> &str { &self.student_id }
    fn name(&self) -> &str { &self.name }
    fn borrow_limit(&self) -> u32 { 5 }
}

pub struct Teacher {
    pub teacher_id: String,
    pub name: String,
}

impl User for Teacher {
    fn id(&self) -> &str { &self.teacher_id }
    fn name(&self) -> &str { &self.name }
    fn borrow_limit(&self) -> u32 { 10 }
}
