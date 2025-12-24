use kicad_parser::{
  common::{BoundingBox, GetBoundingBox, Point},
  pcb_file::PcbFile,
};
use wasm_bindgen::prelude::*;

use crate::{computer_vision::AngledRect, kicad::pcb_file_components::KicadFileComponent};

use super::FiducialPoint;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[wasm_bindgen(getter_with_clone, inspectable)]
pub struct KicadPcbFile {
  pub name: String,

  #[serde(skip)]
  pcb_file: PcbFile,

  pcb_file_hash: u128,
}

#[wasm_bindgen]
impl KicadPcbFile {
  #[wasm_bindgen(constructor)]
  pub fn new(name: String, bytes: &[u8]) -> Result<Self, String> {
    let file_hash = xxhash_rust::xxh3::xxh3_128(bytes);

    let content = String::from_utf8_lossy(bytes);

    let pcb_file = kicad_parser::pcb_file::parse_pcb_file(&content)
      .map_err(|e| format!("Failed to parse PCB file: {e:?}"))?;

    Ok(Self {
      name,
      pcb_file,
      pcb_file_hash: file_hash,
    })
  }

  #[wasm_bindgen(js_name = "boardWidth", getter)]
  pub fn board_width(&self) -> f64 {
    let bounding = self.pcb_file.bounding_box();
    bounding.width()
  }

  #[wasm_bindgen(js_name = "boardHeight", getter)]
  pub fn board_height(&self) -> f64 {
    let bounding = self.pcb_file.bounding_box();
    bounding.height()
  }

  #[wasm_bindgen(js_name = "getComponents")]
  pub fn get_components(&self) -> Result<Vec<KicadFileComponent>, String> {
    // The pcb is never positioned on 0;0.
    // So we need to offset the components by the bounding boxes/cuts.
    // FIXME: this is not the correct bounding box (should be edge.cuts)
    let bounding = self.pcb_file.bounding_box();
    let offset_x = bounding.min_x;
    let offset_y = bounding.min_y;

    use kicad_parser::common::FootprintType;
    let mut out: Vec<KicadFileComponent> = Vec::new();
    let layer = kicad_parser::common::Layer("F.Cu".to_string());

    for footprint in self.pcb_file.footprints.iter() {
      let Some(attrs) = &footprint.attributes else {
        continue;
      };

      if attrs.footprint_type != FootprintType::Smd {
        continue;
      }

      if footprint.layer != *"F.Cu" {
        continue;
      }

      let mut component: KicadFileComponent = footprint.clone().try_into()?;

      if component.name.starts_with("MountingHole") {
        continue;
      }

      if component.name.starts_with("WirePad") {
        continue;
      }

      let anchor = footprint
        .position
        .clone()
        .expect("Footprint without position?");

      // NOTE: min_area seems to break for single pads?
      let mut pad_points = Vec::new();

      for pad in footprint.pads.iter() {
        if pad.layers.contains(&layer) {
          let pad_pos = anchor.transform_position(&pad.position);
          let rel_start = pad_pos.transform_angle(pad.size);

          // Derived from SVG pad rendering algo
          let mut base_point =
            Point::new(pad_pos.x - rel_start.x / 2., pad_pos.y - rel_start.y / 2.);
          pad_points.push(base_point);
          for mov in [(0., pad.size.1), (pad.size.0, 0.), (0., -pad.size.1)] {
            let relative_next_point = pad_pos.transform_angle(mov);
            base_point += Point::new(relative_next_point.x, relative_next_point.y);
            pad_points.push(base_point);
          }
        }
      }

      let (nx, ny) = if pad_points.is_empty() {
        // FIXME: it shouldn't be empty but it is for fid-inverted
        web_sys::console::log_1(
          &format_args!("WARN: {} has no pads", component.name)
            .to_string()
            .into(),
        );

        (anchor.x, anchor.y)
      } else {
        let bbox = BoundingBox::from_points(&pad_points);
        // let bounds = min_area_rect(&pad_points);
        bbox.center()
      };

      web_sys::console::log_1(
        &format_args!("pre {} {} {}", component.name, component.x, component.y)
          .to_string()
          .into(),
      );
      component.x = nx - offset_x;
      component.y = ny - offset_y;
      web_sys::console::log_1(
        &format_args!("post {} {} {}", component.name, component.x, component.y)
          .to_string()
          .into(),
      );

      out.push(component);
    }

    Ok(out)
  }

  #[wasm_bindgen(js_name = "findBestFiducials")]
  pub fn find_best_fiducials(&self, invert_primary: bool) -> Result<Vec<FiducialPoint>, String> {
    let mut all = self
      .get_components()?
      .iter()
      .filter(|c| c.fiducial)
      .map(|c| FiducialPoint {
        name: Some(c.name.clone()),
        x: c.x,
        y: c.y,
        inverted: invert_primary,
      })
      .collect::<Vec<_>>();

    if all.len() < 3 {
      let pre_backup_len = all.len();
      all.extend(self.get_backup_fiducials()?);
      if all.len() < 3 {
        return Err(format!(
          "Not enough fiducials found, {pre_backup_len} true fiducials, {} backup fiducials:\n {all:?}",
          all.len()
        ));
      }
    }

    if all.len() <= 4 {
      return Ok(all);
    }

    let offset_x = self.board_width() / 2.0;
    let offset_y = self.board_height() / 2.0;

    all.sort_by(|a, b| {
      let a_dist = (a.x - offset_x) + (a.y - offset_y);
      let b_dist = (b.x - offset_x) + (b.y - offset_y);
      a_dist
        .abs()
        .partial_cmp(&b_dist.abs())
        .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Initialize corners to the first point
    let mut topleft = &all[0];
    let mut topright = &all[0];
    let mut bottomleft = &all[0];
    let mut bottomright = &all[0];

    for pt in &all[1..] {
      if pt.x <= topleft.x && pt.y <= topleft.y {
        topleft = pt;
      }
      if pt.x >= topright.x && pt.y <= topright.y {
        topright = pt;
      }
      if pt.x <= bottomleft.x && pt.y >= bottomleft.y {
        bottomleft = pt;
      }
      if pt.x >= bottomright.x && pt.y >= bottomright.y {
        bottomright = pt;
      }
    }

    Ok(vec![
      topleft.clone(),
      topright.clone(),
      bottomleft.clone(),
      bottomright.clone(),
    ])
  }

  #[wasm_bindgen(js_name = "getHash")]
  pub fn as_hash(&self) -> String {
    format!("{:16X}", self.pcb_file_hash)
  }

  #[wasm_bindgen(js_name = "getBackupFiducials")]
  pub fn get_backup_fiducials(&self) -> Result<Vec<FiducialPoint>, String> {
    // The pcb is never positioned on 0;0.
    // So we need to offset the components by the bounding boxes/cuts.
    let bounding = self.pcb_file.bounding_box();
    let offset_x = bounding.min_x;
    let offset_y = bounding.min_y;

    use kicad_parser::common::*;
    let mut out: Vec<FiducialPoint> = Vec::new();

    let aux_fiducial_layer = &Layer("Eco1.User".to_string());

    for footprint in self.pcb_file.footprints.iter() {
      // let Some(attrs) = &footprint.attributes else {
      //   continue;
      // };
      // if attrs.footprint_type == FootprintType::Smd {
      //   continue;
      // }

      let Some(ref fp_pos) = footprint.position else {
        continue;
      };

      for pad in &footprint.pads {
        if pad.layers.contains(aux_fiducial_layer) {
          // User specified this pad is explicitly a fiducial
          let name = footprint
            .properties
            .get("Reference")
            .or_else(|| footprint.properties.get("reference"))
            .or_else(|| footprint.properties.get("Reference"))
            .or_else(|| footprint.properties.get("value"))
            .or_else(|| footprint.properties.get("Value"))
            .or(footprint.library_link.as_ref())
            .cloned();

          let pad_pos = fp_pos.transform_position(&pad.position);
          out.push(FiducialPoint {
            name,
            x: (pad_pos.x - offset_x),
            y: (pad_pos.y - offset_y),
            inverted: matches!(
              pad.pad_type,
              PadType::ThroughHole | PadType::NonPlatedThroughHole
            ),
          });

          break;
        } else {
          // A large enough hole is also a goal

          if pad.pad_type != PadType::ThroughHole && pad.pad_type != PadType::NonPlatedThroughHole {
            continue;
          }

          if pad.shape != PadShape::Circle {
            continue;
          }

          if pad.size.0 < 2. || pad.size.1 < 2. {
            continue;
          }

          let name = footprint
            .properties
            .get("Reference")
            .or_else(|| footprint.properties.get("reference"))
            .or_else(|| footprint.properties.get("Reference"))
            .or_else(|| footprint.properties.get("value"))
            .or_else(|| footprint.properties.get("Value"))
            .or(footprint.library_link.as_ref())
            .cloned();

          let pad_pos = fp_pos.transform_position(&pad.position);
          out.push(FiducialPoint {
            name,
            x: (pad_pos.x - offset_x),
            y: (pad_pos.y - offset_y),
            inverted: true,
          });

          break;
        }
      }
    }

    Ok(out)
  }
}

impl KicadPcbFile {
  pub fn get_pcb(&self) -> &PcbFile {
    &self.pcb_file
  }
}
