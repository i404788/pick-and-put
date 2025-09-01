use pick_and_put_lib::kicad::kicad_parser::{self, common::GetBoundingBox};
use std::fmt::Debug;

/// PCB source file e.g. kicad_pcb, IPC-2581, gerber
pub trait PcbSource: Debug {
  fn outline_svg(&self, layer: &str) -> Vec<u8>;
}

impl PcbSource for kicad_parser::pcb_file::PcbFile {
  fn outline_svg(&self, layer: &str) -> Vec<u8> {
    use svg::node::element::Path;
    use svg::node::element::path::Data;
    use svg::{Document, Node};

    let bounding = self.bounding_box();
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
    for footprint in self.footprints.iter() {
      let anchor = footprint
        .position
        .clone()
        .expect("Footprint without position?");

      for pad in footprint.pads.iter() {
        let pad_pos = anchor.transform_position(&pad.position);

        if pad.layers.contains(&layer) {
          let rel_start = pad_pos.transform_angle(pad.size);
          let pad_bounds = Data::new()
            .move_to((pad_pos.x - rel_start.x / 2., pad_pos.y - rel_start.y / 2.))
            .line_by(pad_pos.transform_angle((0., pad.size.1)).as_tuple())
            .line_by(pad_pos.transform_angle((pad.size.0, 0.)).as_tuple())
            .line_by(pad_pos.transform_angle((0., -pad.size.1)).as_tuple())
            .close();

          let path = Path::new()
            .set("fill", "none")
            .set("stroke", "black")
            .set("stroke-width", 0.1)
            .set("d", pad_bounds);

          doc.append(path);
        }
      }
    }

    doc.to_string().into_bytes()
  }
}
