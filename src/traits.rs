pub trait Printable {
  fn format_info(&self) -> String;
}

impl<T: std::fmt::Debug> Printable for T {
  fn format_info(&self) -> String {
    format!("{:?}", self)
  }
}

pub trait HelloMacro {
  fn hello_macro();
}
