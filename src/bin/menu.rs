use colored::*;
use std::io::{self, Write};
use std::process::Command;
use teaching_utils::utils::print_separator;

fn main() {
  loop {
    print_separator("Rust Teaching Project - Main Menu");
    println!("Please select an example to run:");
    println!("1. Hello World");
    println!("2. Variables and Types");
    println!("3. Traits and Generics");
    println!("0. Exit");
    print!("\nSelection: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
      .read_line(&mut input)
      .expect("Failed to read line");
    let input = input.trim();

    match input {
      "1" => run_example("hello_world"),
      "2" => run_example("variables_and_types"),
      "3" => run_example("traits"),
      "0" => {
        println!("Goodbye!");
        break;
      }
      _ => println!("{}", "Invalid selection, please try again.".red()),
    }
  }
}

fn run_example(name: &str) {
  println!("\nRunning example: {}...\n", name.cyan());

  let status = Command::new("cargo")
    .arg("run")
    .arg("--quiet") // 减少 cargo 自身的输出
    .arg("--bin")
    .arg(name)
    .status();

  match status {
    Ok(s) => {
      if !s.success() {
        println!("{}", "Example finished with error.".red());
      } else {
        println!("\n{}", "Example finished successfully.".green());
      }
    }
    Err(e) => {
      println!("{} {}", "Failed to run example:".red(), e);
    }
  }

  // 暂停一下让用户看结果
  println!("\nPress Enter to return to menu...");
  let mut _s = String::new();
  io::stdin().read_line(&mut _s).unwrap();
}
