#[macro_export]
macro_rules! make_router {
  ($($name:ident),+$(,)?) => {
    pub fn router() -> ::qubit::Router<()> {
      ::qubit::Router::new()
        $(.handler($name))+
    }
  };
}
