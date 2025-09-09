mod channel_value;
mod clean_temp_images;
mod make_db_routes;
mod make_router;
mod packet_builder;
mod quick_conversions;
mod quick_crosshair;
mod route_args;
mod seq;
mod subscribable;

pub use channel_value::*;
pub use clean_temp_images::*;
pub use packet_builder::*;
pub use quick_conversions::*;
pub use quick_crosshair::*;
pub use seq::*;
pub use subscribable::*;

#[macro_export]
macro_rules! ensure {
  (ARG, $cond: expr, $($arg:tt)*) => {
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !($cond) {
      return Err($crate::PnpError::BadRequest(format!($($arg)*)));
    }
  };
  ($cond: expr, $($arg:tt)*) => {
    if !($cond) {
      return Err($crate::PnpError::UnexpectedError(format!($($arg)*)));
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
