use super::KicadPcbFile;
use kicad_parser::common::GetBoundingBox;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl KicadPcbFile {
  #[wasm_bindgen(js_name = "getSvg")]
  pub fn get_svg(&self, layer: &str) -> Vec<u8> {
    use svg::node::element::Group;
    use svg::node::element::Path;
    use svg::node::element::path::Data;
    use svg::{Document, Node};

    let pcb_file = self.get_pcb();
    let bounding = pcb_file.bounding_box();
    let mut doc = Document::new().set(
      "viewBox",
      (
        bounding.min_x as i32,
        bounding.min_y as i32,
        bounding.max_x as i32,
        bounding.max_y as i32,
      ),
    );

    let layer = kicad_parser::common::Layer(layer.to_string());
    for footprint in pcb_file.footprints.iter() {
      let anchor = footprint
        .position
        .clone()
        .expect("Footprint without position?");

      let mut group = Group::new();
      for pad in footprint.pads.iter() {
        if pad.layers.contains(&layer) {
          let mut pad_pos = anchor.transform_position(&pad.position);
          pad_pos.angle = pad_pos.angle.map(|v| -v);
          let rel_start = pad_pos.transform_angle(pad.size);
          let pad_bounds = Data::new()
            .move_to((pad_pos.x - rel_start.x / 2., pad_pos.y - rel_start.y / 2.))
            .line_by(pad_pos.transform_angle((0., pad.size.1)).as_tuple())
            .line_by(pad_pos.transform_angle((pad.size.0, 0.)).as_tuple())
            .line_by(pad_pos.transform_angle((0., -pad.size.1)).as_tuple())
            .close();

          let path = Path::new()
            .set("fill", "none")
            .set(
              "stroke",
              format!("oklch(0.3 0.7 {:.1}deg)", pad_pos.angle.unwrap_or(0.)),
            )
            .set("stroke-width", 0.1)
            .set("d", pad_bounds);

          group.append(path);
        }
      }

      if group.get_children().is_some_and(|v| !v.is_empty()) {
        doc.append(group);
      }
    }

    doc.to_string().into_bytes()
  }
}
