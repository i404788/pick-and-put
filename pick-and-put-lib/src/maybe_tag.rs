use std::{
  fmt::{Debug, Display},
  ops::Deref,
};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[cfg_attr(
  feature = "wasm",
  derive(tsify::Tsify),
  tsify(into_wasm_abi, from_wasm_abi)
)]
pub enum MaybeTag<T> {
  Tagged { tag: u32, inner: T },
  Untagged { inner: T },
}

impl<T> MaybeTag<T> {
  pub fn tagged(tag: u32, inner: T) -> Self {
    MaybeTag::Tagged { tag, inner }
  }

  pub fn untagged(inner: T) -> Self {
    MaybeTag::Untagged { inner }
  }

  pub fn new_same_as<K>(req: &MaybeTag<K>, inner: T) -> Self {
    match req {
      MaybeTag::Tagged { tag, .. } => MaybeTag::Tagged { tag: *tag, inner },
      MaybeTag::Untagged { .. } => MaybeTag::Untagged { inner },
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
  pub fn tag(&self) -> Option<u32> {
    match self {
      MaybeTag::Tagged { tag, .. } => Some(*tag),
      MaybeTag::Untagged { .. } => None,
    }
  }

  pub fn inner(&self) -> &T {
    match self {
      MaybeTag::Tagged { inner, .. } => inner,
      MaybeTag::Untagged { inner } => inner,
    }
  }

  pub fn into_inner(self) -> T {
    match self {
      MaybeTag::Tagged { inner, .. } => inner,
      MaybeTag::Untagged { inner } => inner,
    }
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
