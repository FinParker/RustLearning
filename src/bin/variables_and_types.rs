use teaching_utils::types::CourseLevel;
use teaching_utils::utils::{print_section, print_separator};

fn main() {
  print_separator("Variables and Types Example");

  // 1. 变量的可变性
  print_section("Mutability");
  let x = 5;
  println!("The value of x is: {}", x);
  // x = 6; // 这是一个错误，因为 x 不可变

  let mut y = 5;
  println!("The value of y is: {}", y);
  y = 6;
  println!("The value of y is now: {}", y);

  // 2. 基本数据类型
  print_section("Basic Data Types");
  let integer: i32 = 42;
  let float: f64 = 3.14;
  let boolean: bool = true;
  let character: char = 'R';

  println!("Integer: {}", integer);
  println!("Float: {}", float);
  println!("Boolean: {}", boolean);
  println!("Character: {}", character);

  // 3. 使用自定义类型
  print_section("Using Custom Types from Lib");
  let level = CourseLevel::Beginner;
  println!("Selected course level: {:?}", level);

  println!("\n这是一个简单的变量和类型演示。");
}
