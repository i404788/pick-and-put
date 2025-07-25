use crate::seq;

pub struct PacketBuilder<const S: usize>(usize, [u8; S]);

impl<const S: usize> PacketBuilder<S> {
  pub const fn new() -> Self {
    Self(0, [0; S])
  }

  pub fn push_seq(&mut self) -> &mut Self {
    self.push(seq());
    self
  }

  pub fn push(&mut self, byte: u8) -> &mut Self {
    debug_assert!(self.0 <= S, "PacketBuilder did not fill the buffer");

    self.1[self.0] = byte;
    self.0 += 1;
    self
  }

  pub fn extend(&mut self, bytes: &[u8]) -> &mut Self {
    debug_assert!(
      self.0 + bytes.len() <= S,
      "PacketBuilder did not fill the buffer. ({} <= {S})",
      self.0 + bytes.len()
    );

    for &byte in bytes {
      self.push(byte);
    }

    self
  }

  pub fn build(self) -> [u8; S] {
    debug_assert!(
      self.0 == S,
      "PacketBuilder did not fill the buffer {} != {S}",
      self.0
    );
    self.1
  }
}

impl<const S: usize> Default for PacketBuilder<S> {
  fn default() -> Self {
    Self::new()
  }
}
