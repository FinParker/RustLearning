use teaching_utils::types::{Course, CourseLevel, Student};

#[test]
fn test_student_enrollment() {
  let mut student = Student::new("Alice", 20);
  assert_eq!(student.courses.len(), 0);

  let course = Course {
    name: "Rust 101".to_string(),
    level: CourseLevel::Beginner,
    topics: vec!["Variables".to_string(), "Functions".to_string()],
  };

  student.enroll(course);
  assert_eq!(student.courses.len(), 1);
  assert_eq!(student.courses[0].name, "Rust 101");
}
