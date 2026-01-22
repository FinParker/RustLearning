// https://doc.rust-lang.org/stable/book/ch20-05-macros.html?highlight=macro#macros
// https://lukaswirth.dev/tlborm/

// macro patterns are matched against Rust code structure rather than values.
// Within $() is $x:expr, which matches any Rust expression and gives the expression the name $x
#[macro_export]
macro_rules! vec_simple {
  ( $ ($x:expr), *) => {
    {
      let mut temp_vec = Vec::new();
      $(
        temp_vec.push($x);
      )*
      temp_vec
    }
  };
}
