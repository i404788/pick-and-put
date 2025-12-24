use kicad_parser::common::Footprint;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(getter_with_clone, inspectable)]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct KicadFileComponent {
  pub footprint_id: String,
  pub name: String,

  pub value: Option<String>,
  pub reference: Option<String>,

  pub fiducial: bool,
  pub description: Option<String>,

  pub ignore: bool,

  pub x: f64,
  pub y: f64,
  pub angle: f64,
}

impl TryFrom<Footprint> for KicadFileComponent {
  type Error = String;

  fn try_from(fp: Footprint) -> Result<Self, Self::Error> {
    let footprint_id = fp
      .library_link
      .clone()
      .ok_or("Footprint `library_link` is missing")?;

    let value = fp
      .properties
      .get("Value")
      .or_else(|| fp.properties.get("value"))
      .cloned();

    let refr = fp
      .properties
      .get("Reference")
      .or_else(|| fp.properties.get("reference"))
      .cloned();

    let fiducial = refr.as_ref().map(|r| r.starts_with("FID")).unwrap_or(false)
      || refr.as_ref().map(|r| r.starts_with("TP")).unwrap_or(false)
      || value.as_ref().is_some_and(|v| v.starts_with("Fiducial"));

    let name = footprint_id
      .split(":")
      .nth(1)
      .unwrap_or(&footprint_id)
      .to_string();

    Ok(Self {
      name,
      value,
      fiducial,
      reference: refr,

      description: fp.description,
      footprint_id,
      ignore: fp.attributes.map(|f| f.do_not_populate).unwrap_or(false),

      x: fp.position.as_ref().map(|f| f.x).unwrap_or(0.),
      y: fp.position.as_ref().map(|f| f.y).unwrap_or(0.),
      angle: fp.position.as_ref().and_then(|r| r.angle).unwrap_or(0.),
    })
  }
}
