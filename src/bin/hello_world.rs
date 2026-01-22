use colored::*;
use teaching_utils::utils::print_separator;

fn main() {
  print_separator("Hello World Example");

  println!("Hello, world!");
  println!("{} {}", "Hello,".red(), "World!".blue().bold());

  println!("\n这是你的第一个 Rust 程序。");
}
