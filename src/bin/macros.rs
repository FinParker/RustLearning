#![allow(dead_code)]
#![allow(unused_imports)]
use teaching_utils::HelloMacro;
use teaching_utils::vec_simple;

struct Pancakes;

impl HelloMacro for Pancakes {
  fn hello_macro() {
    println!("Hello, Macro! My name is Pancakes!");
  }
}

#[derive(HelloMacro)]
struct Pies;
// https://doc.rust-lang.org/stable/book/ch20-05-macros.html?highlight=macro#macros
fn main() {
  let v: Vec<u32> = vec_simple![1, 2, 3];
  for i in v {
    println!("{}", i);
  }

  Pancakes::hello_macro();
  Pies::hello_macro();
}
