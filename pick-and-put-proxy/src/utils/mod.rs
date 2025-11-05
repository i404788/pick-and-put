mod channel_value;
mod make_db_routes;
mod make_router;
mod quick_crosshair;
mod route_args;

pub use channel_value::*;
pub use quick_crosshair::*;

#[macro_export]
macro_rules! abort {
  (ARG, $($arg:tt)*) => {
    return Err($crate::PnpError::BadRequest(format!($($arg)*)))
  };
  ($($arg:tt)*) => {
    return Err($crate::PnpError::UnexpectedError(format!($($arg)*)))
  };
}

#[macro_export]
macro_rules! ensure {
  (ARG, $cond: expr, $($arg:tt)*) => {
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !($cond) {
      crate::abort!(ARG, $($arg)*)
    }
  };
  ($cond: expr, $($arg:tt)*) => {
    if !($cond) {
      crate::abort!($($arg)*)
    }
  };
}

#[macro_export]
macro_rules! time {
  ($name: literal, $cond: block) => {{
    let start = std::time::Instant::now();
    let result = $cond;
    let duration = start.elapsed();
    debug!("{} took: {}ms", $name, duration.as_millis());
    result
  }};
}
