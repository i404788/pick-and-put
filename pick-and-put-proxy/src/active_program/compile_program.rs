use std::{collections::BTreeMap, fs};

use pick_and_put_lib::kicad::KicadPcbFile;

use super::ActiveProgramStep;
use crate::{
  CameraSide, PnpError,
  active_program::ActiveProgram,
  database::{CompDef, DatabaseEntryDb, NozzleDef, ProgramDef, ProgramDefComp},
  feeder::FeedersAttached,
  nozzle::NozzlesAttached,
  position::Position,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct CompileProgramArgs {
  pub program_id: uuid::Uuid,
  pub components: Vec<CompileComp>,
  pub nozzles: BTreeMap<u8, uuid::Uuid>,
  pub request_amount: usize,
  pub rotate_90: bool,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct CompileComp {
  pub comp_def_id: uuid::Uuid,
  pub value: Option<String>,

  #[serde(flatten)]
  found_in: CompileCompIn,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "in")]
#[qubit::ts]
pub enum CompileCompIn {
  Feeder { feeder_id: u8 },
  Tray { x: f32, y: f32, tray_id: uuid::Uuid },
  Ignore,
}

struct TrayMemory {
  nr_memory: BTreeMap<uuid::Uuid, u32>,
}

impl TrayMemory {
  pub fn new() -> Self {
    Self {
      nr_memory: BTreeMap::new(),
    }
  }

  pub fn next(&mut self, tray_id: uuid::Uuid) -> u32 {
    let nr = self.nr_memory.entry(tray_id).or_insert(0);
    *nr += 1;
    *nr - 1
  }
}

struct NozzleMemory {
  definitions: BTreeMap<u8, NozzleDef>,
  occupied: BTreeMap<u8, ProgramDefComp>,
}

impl NozzleMemory {
  pub fn new(map: BTreeMap<u8, uuid::Uuid>) -> crate::Result<Self> {
    let mut definitions: BTreeMap<u8, NozzleDef> = BTreeMap::new();

    for (id, nozzle_id) in map {
      let nozzle = NozzleDef::db_get(&nozzle_id)?;
      definitions.insert(id, nozzle);
    }

    Ok(Self {
      definitions,
      occupied: BTreeMap::new(),
    })
  }

  /// Returns true if any nozzle is okay following the requirements.
  pub fn any_ok(&self, allowed: &[uuid::Uuid]) -> bool {
    for nozzle in self.definitions.values() {
      if allowed.is_empty() || allowed.contains(&nozzle.id) {
        return true;
      }
    }

    false
  }

  pub fn next_dry(&self, allowed: Option<&[uuid::Uuid]>, from: &CompileCompIn) -> Option<u8> {
    for (index, nozzle) in &self.definitions {
      if self.occupied.contains_key(index) {
        continue;
      }

      // TODO: Actually optimize this...
      if let CompileCompIn::Feeder { feeder_id, .. } = from {
        use crate::head::{Align, is_head_xy_ok};

        let (x, y) = Position::Feeder(*feeder_id).into_xy().unwrap();
        if !is_head_xy_ok(x, y, &Align::Nozzle(*index)).unwrap() {
          continue;
        }
      }

      if allowed.is_none() || allowed.as_ref().map(|a| a.contains(&nozzle.id)).unwrap() {
        return Some(*index);
      }
    }

    None
  }

  pub fn next(
    &mut self,
    allowed: Option<&[uuid::Uuid]>,
    from: &CompileCompIn,
    comp: ProgramDefComp,
  ) -> crate::Result<u8> {
    let Some(nozzle_id) = self.next_dry(allowed, from) else {
      return Err(PnpError::MissingNozzle {
        allowed: allowed.map(|a| a.to_vec()),
      });
    };

    self.occupied.insert(nozzle_id, comp);
    Ok(nozzle_id)
  }

  pub fn placedown_nozzles(&mut self, steps: &mut Vec<ActiveProgramStep>, side: CameraSide) {
    steps.push(ActiveProgramStep::ScanNozzles {
      expected: self
        .occupied
        .iter()
        .map(|(id, comp)| (*id, comp.clone()))
        .collect(),
      capture_args: Default::default(),
      side,
    });

    for (nozzle_id, program_def_comp) in self.occupied.iter() {
      steps.push(ActiveProgramStep::PlaceDown {
        nozzle_id: *nozzle_id,
        pcb_x: program_def_comp.x,
        pcb_y: program_def_comp.y,
        rotation: program_def_comp.angle,
        comp_def_id: program_def_comp.id,
        z: None,
      });
    }

    self.occupied.clear();
  }
}

pub fn save_compile_args(args: CompileProgramArgs) -> crate::Result<()> {
  let mut feeders_attached = FeedersAttached::get();
  for comp in &args.components {
    if let CompileCompIn::Feeder { feeder_id } = comp.found_in {
      feeders_attached.insert(feeder_id, comp.comp_def_id, comp.value.clone());
    }
  }
  feeders_attached.save();

  let mut nozzles_attached = NozzlesAttached::get();
  for (id, nozzle_def_id) in &args.nozzles {
    nozzles_attached.insert(*id, *nozzle_def_id);
  }
  nozzles_attached.save();

  Ok(())
}

pub fn compile_program_steps(args: CompileProgramArgs) -> crate::Result<ActiveProgram> {
  let program = ProgramDef::db_get(&args.program_id)?;

  let mut tray_mem: TrayMemory = TrayMemory::new();
  let mut nozzle_mem = NozzleMemory::new(args.nozzles.clone())?;

  let mut steps: Vec<ActiveProgramStep> = Vec::new();

  // The best scan camera where the head is closest to after last pickup.
  let mut best_scan_cam = CameraSide::Front;

  for p_component in program.components.iter() {
    let component = CompDef::db_get(&p_component.id)?;
    let found_in = args
      .components
      .iter()
      .find(|c| c.comp_def_id == p_component.id && c.value == p_component.value)
      .map(|c| &c.found_in)
      .ok_or(crate::PnpError::MissingComponent {
        component_id: p_component.id,
        program_id: args.program_id,
      })?;

    if matches!(found_in, CompileCompIn::Ignore) {
      continue; // Skip components that are marked as Ignore
    }

    let nozzles_allowed = component.allowed_nozzle_ids.as_ref().map(|ids| &ids[..]);

    // Check if this component can be picked up by any nozzle.
    if let Some(nozzles) = nozzles_allowed
      && !nozzle_mem.any_ok(nozzles)
    {
      return Err(crate::PnpError::NoAllowedNozzlesForComponent {
        program_id: args.program_id,
        component_id: p_component.id,
      });
    }

    if nozzle_mem.next_dry(nozzles_allowed, found_in).is_none() {
      nozzle_mem.placedown_nozzles(&mut steps, best_scan_cam);
    }

    let nozzle_id = nozzle_mem.next(nozzles_allowed, found_in, p_component.clone())?;
    steps.push(match found_in {
      CompileCompIn::Feeder { feeder_id } => ActiveProgramStep::PickUpFeeder {
        feeder_id: *feeder_id,
        comp_def_id: p_component.id,
        nozzle_id,
      },

      CompileCompIn::Tray { .. } => todo!(),
      CompileCompIn::Ignore => unreachable!("Ignore component should not be used for pickup"),
    });

    best_scan_cam = match found_in {
      CompileCompIn::Feeder { feeder_id, .. } if *feeder_id > 30 => CameraSide::Back,
      CompileCompIn::Feeder { .. } => CameraSide::Front,
      CompileCompIn::Tray { .. } => CameraSide::Back,
      _ => unreachable!("Ignore component should not be used for pickup"),
    };
  }

  nozzle_mem.placedown_nozzles(&mut steps, best_scan_cam);

  let mut feeders_attached = FeedersAttached::get();
  for comp in &args.components {
    if let CompileCompIn::Feeder { feeder_id } = comp.found_in {
      feeders_attached.insert(feeder_id, comp.comp_def_id, comp.value.clone());
    }
  }
  feeders_attached.save();

  let mut nozzles_attached = NozzlesAttached::get();
  for (id, nozzle_def_id) in &args.nozzles {
    nozzles_attached.insert(*id, *nozzle_def_id);
  }
  nozzles_attached.save();

  let kicad_file = fs::read(&program.kicad_file_path)
    .map_err(|e| crate::PnpError::UnexpectedError(e.to_string()))?;

  let kicad_file = KicadPcbFile::new(program.name.clone(), &kicad_file)
    .map_err(crate::PnpError::UnexpectedError)?;

  Ok(ActiveProgram {
    program,
    finished: 0,
    total_requested: args.request_amount,
    next: super::ActiveProgramNext::Initialize,
    steps,
    kicad_file,

    run_continues: super::RunContinuesUntil::None,
    run_error: None,

    matrix_nozzles: BTreeMap::new(),
    matrix_pcb: None,
    rotate_90: args.rotate_90,
    speed_prec: 3.0,
  })
}
