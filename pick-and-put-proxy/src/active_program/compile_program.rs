use std::collections::BTreeMap;

use super::ActiveProgramStep;
use crate::{
  CameraSide, PnpError,
  active_program::ActiveProgram,
  database::{
    Component, DatabaseEntryDb, NozzleDef, PickupParams, ProgramDef, ProgramDefComponent,
  },
  position::Position,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct CompileProgramArgs {
  pub program_id: uuid::Uuid,
  pub components: BTreeMap<uuid::Uuid, CompileProgramComponentIn>,
  pub nozzles: BTreeMap<u8, uuid::Uuid>,
  pub request_amount: usize,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "in")]
#[qubit::ts]
pub enum CompileProgramComponentIn {
  Feeder {
    feeder_id: u8,
    params_id: Option<uuid::Uuid>,
  },
  Tray {
    x: f32,
    y: f32,
    tray_id: uuid::Uuid,
  },
  Ignore,
}

impl CompileProgramComponentIn {
  fn pickup_from(&self, tray_mem: &mut TrayMemory) -> crate::pickplace::PickUpFrom {
    use crate::pickplace::PickUpFrom;
    match *self {
      CompileProgramComponentIn::Feeder {
        feeder_id,
        params_id,
      } => PickUpFrom::Feeder {
        feeder_id,
        params_id,
      },
      CompileProgramComponentIn::Tray { x, y, tray_id } => PickUpFrom::Tray {
        startX: x,
        startY: y,
        trayId: tray_id,
        slotNr: tray_mem.next(tray_id),
      },
      CompileProgramComponentIn::Ignore => {
        unreachable!("Ignore component should not be used for pickup")
      }
    }
  }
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
  occupied: BTreeMap<u8, ProgramDefComponent>,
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

  pub fn next_dry(&self, allowed: Option<&[uuid::Uuid]>) -> Option<u8> {
    for (index, nozzle) in &self.definitions {
      if self.occupied.contains_key(index) {
        continue;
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
    comp: ProgramDefComponent,
  ) -> crate::Result<u8> {
    let Some(nozzle_id) = self.next_dry(allowed) else {
      return Err(PnpError::MissingNozzle {
        allowed: allowed.map(|a| a.to_vec()),
      });
    };

    self.occupied.insert(nozzle_id, comp);
    Ok(nozzle_id)
  }

  pub fn placedown_nozzles(&mut self, steps: &mut Vec<ActiveProgramStep>, side: CameraSide) {
    for nozzle_id in self.occupied.keys() {
      steps.push(ActiveProgramStep::ScanNozzle {
        nozzle_id: *nozzle_id,
        capture_args: Default::default(),
        side,
      });
    }

    for (nozzle_id, placedown) in self.occupied.iter() {
      steps.push(ActiveProgramStep::PlaceDown {
        nozzle_id: *nozzle_id,
        pcb_x: placedown.x,
        pcb_y: placedown.y,
        rotation: placedown.rotation,
        z: None,
      });
    }

    self.occupied.clear();
  }
}

pub fn compile_program_steps(args: CompileProgramArgs) -> crate::Result<ActiveProgram> {
  let program = ProgramDef::db_get(&args.program_id)?;

  let mut tray_mem: TrayMemory = TrayMemory::new();
  let mut nozzle_mem = NozzleMemory::new(args.nozzles)?;

  let mut steps: Vec<ActiveProgramStep> = Vec::new();

  // The best scan camera where the head is closest to after last pickup.
  let mut best_scan_cam = CameraSide::Front;

  for p_component in program.components.iter() {
    let component = Component::db_get(&p_component.id)?;
    let feeder_params = if let Some(id) = component.feeder_params_id {
      Some(PickupParams::db_get(&id)?)
    } else {
      None
    };

    let found_in =
      args
        .components
        .get(&p_component.id)
        .ok_or(crate::PnpError::MissingComponent {
          component_id: p_component.id,
          program_id: args.program_id,
        })?;

    if matches!(found_in, CompileProgramComponentIn::Ignore) {
      continue; // Skip components that are marked as Ignore
    }

    let nozzles_allowed = feeder_params
      .as_ref()
      .and_then(|f| f.allowed_nozzle_ids.as_ref())
      .map(|f| &f[..]);

    // Check if this component can be picked up by any nozzle.
    if let Some(nozzles) = nozzles_allowed
      && !nozzle_mem.any_ok(nozzles)
    {
      return Err(crate::PnpError::NoAllowedNozzlesForComponent {
        program_id: args.program_id,
        component_id: p_component.id,
      });
    }

    if nozzle_mem.next_dry(nozzles_allowed).is_none() {
      nozzle_mem.placedown_nozzles(&mut steps, best_scan_cam);
    }

    steps.push(ActiveProgramStep::PickUp(crate::pickplace::Pickup {
      nozzle_id: nozzle_mem.next(nozzles_allowed, p_component.clone())?,
      from: found_in.pickup_from(&mut tray_mem),
    }));

    best_scan_cam = match found_in {
      CompileProgramComponentIn::Feeder { feeder_id, .. } if *feeder_id > 30 => CameraSide::Back,
      CompileProgramComponentIn::Feeder { .. } => CameraSide::Front,
      CompileProgramComponentIn::Tray { .. } => CameraSide::Back,
      _ => unreachable!("Ignore component should not be used for pickup"),
    };
  }

  Ok(ActiveProgram {
    program,
    finished: 0,
    total_requested: args.request_amount,
    next: super::ActiveProgramNext::Initialize,
    steps,

    run_continues: false,
    run_error: None,

    matrix_nozzles: BTreeMap::new(),
    matrix_pcb: None,
  })
}
