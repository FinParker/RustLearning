use colored::*;

/// 打印分隔符，用于区分输出
pub fn print_separator(title: &str) {
  println!("\n{}", "=".repeat(50).blue());
  println!("{}", title.green().bold());
  println!("{}", "=".repeat(50).blue());
}

/// 打印一个小节标题
pub fn print_section(title: &str) {
  println!("\n>>> {}", title.yellow());
}
