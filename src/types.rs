use serde::{Deserialize, Serialize};

/// 课程难度等级
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CourseLevel {
  Beginner,
  Intermediate,
  Advanced,
}

/// 表示一门课程
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
  pub name: String,
  pub level: CourseLevel,
  pub topics: Vec<String>,
}

/// 表示一个学生
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Student {
  pub name: String,
  pub age: u8,
  pub courses: Vec<Course>,
}

impl Student {
  pub fn new(name: &str, age: u8) -> Self {
    Self {
      name: name.to_string(),
      age,
      courses: Vec::new(),
    }
  }

  pub fn enroll(&mut self, course: Course) {
    self.courses.push(course);
  }
}
