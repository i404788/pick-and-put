#[macro_export]
macro_rules! make_router {
  ($($name:ident),+$(,)?) => {
    pub fn router() -> ::qubit::Router<$crate::RouteCtx> {
      ::qubit::Router::new()
        $(.handler($name))+
    }
  };
}
