use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct NozzlesAlign {
  /// Whick nozzles to skip when scanning and aligning.
  pub skip_nozzle_ids: Option<Vec<u8>>,
  /// Rotation to add when aligning.
  /// Per nozzle_id -> Rotation degrees
  pub rotations: BTreeMap<u8, f32>,
}

/// Result of aligning and scanning the component on a nozzle.
/// Shows wether a `component` is present/found.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(
  tag = "found",
  rename_all = "camelCase",
  rename_all_fields = "camelCase"
)]
pub enum AlignedNozzle {
  Empty,
  Unknown,
  Component { offset_x: f32, offset_y: f32 },
}

pub fn nozzles_align(args: &NozzlesAlign) -> crate::Result<BTreeMap<u8, AlignedNozzle>> {
  let to_skip = args.skip_nozzle_ids.as_deref().unwrap_or(&[]);
  let mut out: BTreeMap<u8, AlignedNozzle> = BTreeMap::new();
  for nzid in 1..=8 {
    if to_skip.contains(&nzid) {
      out.insert(nzid, AlignedNozzle::Unknown);
      continue;
    }
  }

  Ok(out)
}
