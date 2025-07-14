#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use std::{
  fmt::{Debug, Display},
  ops::Deref,
};

#[derive(serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct MaybeTag<T> {
  pub tag: Option<u32>,
  pub inner: T,
}

impl<T> MaybeTag<T> {
  pub fn tagged(tag: u32, inner: T) -> Self {
    MaybeTag {
      tag: Some(tag),
      inner,
    }
  }

  pub fn untagged(inner: T) -> Self {
    MaybeTag { tag: None, inner }
  }

  pub fn new_same_as<K>(req: &MaybeTag<K>, inner: T) -> Self {
    Self {
      tag: req.tag,
      inner,
    }
  }

  #[inline(always)]
  pub fn is_tagged_with(&self, tag: u32) -> bool {
    self.tag() == Some(tag)
  }

  #[inline(always)]
  pub fn is_untagged(&self) -> bool {
    self.tag().is_none()
  }

  #[inline(always)]
  pub fn tag(&self) -> Option<u32> {
    self.tag
  }

  #[inline(always)]
  pub fn inner(&self) -> &T {
    &self.inner
  }

  #[inline(always)]
  pub fn into_inner(self) -> T {
    self.inner
  }
}

impl<T> Deref for MaybeTag<T> {
  type Target = T;

  fn deref(&self) -> &Self::Target {
    self.inner()
  }
}

impl<T> Debug for MaybeTag<T>
where
  T: Debug,
{
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      MaybeTag::Tagged { tag, inner } => {
        f.write_fmt(format_args!("{tag}#"))?;
        inner.fmt(f)
      }

      MaybeTag::Untagged { inner } => {
        f.write_fmt(format_args!("x#"))?;
        inner.fmt(f)
      }
    }
  }
}

impl<T> Display for MaybeTag<T>
where
  T: Display,
{
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      MaybeTag::Tagged { tag, inner } => {
        f.write_fmt(format_args!("{tag}#"))?;
        inner.fmt(f)
      }

      MaybeTag::Untagged { inner } => {
        f.write_fmt(format_args!("x#"))?;
        inner.fmt(f)
      }
    }
  }
}
