use std::collections::BTreeMap;

use super::ProgramStep;
use crate::{
  active_program::ActiveProgram,
  database::{AttachedNozzle, Component, DatabaseEntryDb, FeederParams, Program},
  pickplace::PlacedownTo,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(tag = "type")]
pub struct CompileProgramArgs {
  pub program_id: uuid::Uuid,
  pub components: BTreeMap<uuid::Uuid, CompileProgramComponentIn>,
  pub nozzles: BTreeMap<u8, uuid::Uuid>,
  pub request_amount: usize,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(tag = "in")]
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
}

impl CompileProgramComponentIn {
  pub fn pickup_from(&self, tray_mem: &mut TrayMemory) -> crate::pickplace::PickUpFrom {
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
  definitions: BTreeMap<u8, AttachedNozzle>,
  occupied: BTreeMap<u8, PlacedownTo>,
}

impl NozzleMemory {
  pub fn new(map: BTreeMap<u8, uuid::Uuid>) -> crate::Result<Self> {
    let mut definitions: BTreeMap<u8, AttachedNozzle> = BTreeMap::new();

    for (id, nozzle_id) in map {
      let nozzle = AttachedNozzle::db_get(&nozzle_id)?;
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
      if self.occupied.get(index).is_some() {
        continue;
      }

      if allowed.is_none() || allowed.as_ref().map(|a| a.contains(&nozzle.id)).unwrap() {
        return Some(*index);
      }
    }

    None
  }

  pub fn next(&mut self, allowed: Option<&[uuid::Uuid]>, placedown: PlacedownTo) -> u8 {
    let Some(nozzle_id) = self.next_dry(allowed) else {
      panic!("No available nozzles found. Check before you wreck!");
    };

    self.occupied.insert(nozzle_id, placedown);
    nozzle_id
  }

  pub fn placedown_nozzles(&mut self, steps: &mut Vec<ProgramStep>) {
    for nozzle_id in self.occupied.keys() {
      steps.push(ProgramStep::AlignNozzle(
        *nozzle_id,
        crate::camera::CaptureArgs::default(),
      ));
    }

    for (nozzle_id, placedown) in self.occupied.iter() {
      steps.push(ProgramStep::PlaceDown(crate::pickplace::PlaceDown {
        nozzle_id: *nozzle_id,
        to: placedown.clone(),
      }));
    }

    self.occupied.clear();
  }
}

pub fn compile_program_steps(args: CompileProgramArgs) -> crate::Result<ActiveProgram> {
  let program = Program::db_get(&args.program_id)?;

  let mut tray_mem: TrayMemory = TrayMemory::new();
  let mut nozzle_mem = NozzleMemory::new(args.nozzles)?;

  let mut steps: Vec<ProgramStep> = Vec::new();

  for p_component in program.components.iter() {
    let component = Component::db_get(&p_component.id)?;
    let feeder_params = if let Some(id) = component.feeder_param_id {
      Some(FeederParams::db_get(&id)?)
    } else {
      None
    };

    let nozzles_allowed = feeder_params
      .as_ref()
      .and_then(|f| f.allowed_nozzle_ids.as_ref())
      .map(|f| &f[..]);

    // Check if this component can be picked up by any nozzle.
    if let Some(nozzles) = nozzles_allowed {
      if !nozzle_mem.any_ok(nozzles) {
        return Err(crate::PnpError::NoAllowedNozzlesForComponent {
          program_id: args.program_id,
          component_id: p_component.id,
        });
      }
    }

    if nozzle_mem.next_dry(nozzles_allowed).is_none() {
      nozzle_mem.placedown_nozzles(&mut steps);
    }

    let pick_up = args
      .components
      .get(&p_component.id)
      .ok_or(crate::PnpError::MissingComponent {
        component_id: p_component.id,
        program_id: args.program_id,
      })?
      .pickup_from(&mut tray_mem);

    let place_down = PlacedownTo::Place {
      x: p_component.x,
      y: p_component.y,
      z: None,
      rotation: p_component.rotation,
    };

    steps.push(ProgramStep::PickUp(crate::pickplace::Pickup {
      nozzle_id: nozzle_mem.next(nozzles_allowed, place_down),
      from: pick_up,
    }));
  }

  Ok(ActiveProgram {
    program,
    finished: 0,
    total_requested: args.request_amount,
    step: super::ActiveProgramStep::Initialize,
    matrix: None,
    steps,
  })
}
