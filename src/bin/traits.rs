use colored::*;
use teaching_utils::traits::Printable;
use teaching_utils::types::Student;
use teaching_utils::utils::{print_section, print_separator};

// 一个没有 Derive Debug 的结构体，用来演示手动实现 Trait
struct Teacher {
  name: String,
  subject: String,
}

// 为 Teacher 手动实现 Printable trait
impl Printable for Teacher {
  fn format_info(&self) -> String {
    format!(
      "Teacher {} teaches {}",
      self.name.green(),
      self.subject.yellow()
    )
  }
}

// 一个泛型函数，接受任何实现了 Printable 的类型
fn print_item_info<T: Printable>(item: &T) {
  println!("Info: {}", item.format_info());
}

fn main() {
  print_separator("Traits and Generics Example");

  // 1. 基本使用：自动实现 (Blanket Implementation)
  // 我们的库中为所有实现了 Debug 的类型自动实现了 Printable
  print_section("1. Blanket Implementation (via Debug)");

  let number = 100;
  println!("Integer: {}", number.format_info());

  let student = Student::new("Bob", 19);
  println!("Student struct (derived Debug): {}", student.format_info());

  // 2. 基本使用：手动实现
  print_section("2. Manual Implementation");

  let teacher = Teacher {
    name: "Mr. Smith".to_string(),
    subject: "Physics".to_string(),
  };
  // 即使 Teacher 没有实现 Debug，我们手动实现了 Printable 也可以调用
  println!("{}", teacher.format_info());

  // 3. Trait作为参数 (泛型约束)
  print_section("3. Trait as Function Parameter");
  print_item_info(&number);
  print_item_info(&student);
  print_item_info(&teacher);

  println!("\n在这个例子中: ");
  println!("- i32 和 Student 使用了库中定义的通用实现 (impl<T: Debug> Printable for T)");
  println!("- Teacher 使用了我们自定义的手动实现");
}
