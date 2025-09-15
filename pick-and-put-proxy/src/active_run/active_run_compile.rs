use std::collections::{BTreeMap, BTreeSet, HashSet};

use feox_db::Table;
use ulid::Ulid;

use super::ActiveProgramStep;
use crate::{
  CameraSide, PnpError,
  active_run::ActiveRun,
  database::{CompDef, NozzleDef, ProgramDef, ProgramDefComp},
  feeder::FeedersAttached,
  head::is_head_xy_ok,
  nozzle::NozzlesAttached,
  position::Position,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ActiveRunCompileArgs {
  #[ts(as = "String")]
  pub program_id: ulid::Ulid,
  pub components: Vec<CompileComp>,
  #[ts(as = "BTreeMap<u8, String>")]
  pub nozzles: BTreeMap<u8, ulid::Ulid>,
  pub request_amount: usize,
  pub rotate_90: bool,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct CompileComp {
  #[ts(as = "String")]
  pub comp_def_id: ulid::Ulid,
  pub value: Option<String>,

  #[serde(flatten)]
  found_in: CompileCompIn,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "in")]
#[qubit::ts]
pub enum CompileCompIn {
  Feeder {
    feeder_id: u8,
  },
  Tray {
    x: f32,
    y: f32,
    #[ts(as = "String")]
    tray_id: ulid::Ulid,
  },
  Ignore,
}

impl CompileCompIn {
  pub fn rotation(&self) -> f32 {
    match self {
      Self::Feeder { feeder_id: 34..=66 } => 180.,
      _ => 0.,
    }
  }

  pub fn nearest_cam(&self) -> CameraSide {
    match self {
      CompileCompIn::Feeder { feeder_id, .. } if *feeder_id > 33 => CameraSide::Back,
      CompileCompIn::Feeder { .. } => CameraSide::Front,
      CompileCompIn::Tray { .. } => CameraSide::Back,
      _ => unreachable!("Ignore component should not be used for pickup"),
    }
  }
}

struct TrayMemory {
  nr_memory: BTreeMap<ulid::Ulid, u32>,
}

impl TrayMemory {
  pub fn new() -> Self {
    Self {
      nr_memory: BTreeMap::new(),
    }
  }

  pub fn next(&mut self, tray_id: ulid::Ulid) -> u32 {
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
  pub fn new(map: BTreeMap<u8, ulid::Ulid>) -> crate::Result<Self> {
    let mut definitions: BTreeMap<u8, NozzleDef> = BTreeMap::new();
    let table = Table::<NozzleDef>::new();

    for (id, nozzle_id) in map {
      let nozzle = table.get_one(nozzle_id)?;
      definitions.insert(id, nozzle.unarchived()?);
    }

    Ok(Self {
      definitions,
      occupied: BTreeMap::new(),
    })
  }

  pub fn clear(&mut self) {
    self.occupied.clear()
  }

  /// Returns true if any nozzle is okay following the requirements.
  pub fn any_ok(&self, allowed: &[ulid::Ulid]) -> bool {
    for nozzle in self.definitions.values() {
      if allowed.is_empty() || allowed.contains(&nozzle.id) {
        return true;
      }
    }

    false
  }

  pub fn next_dry(&self, allowed: Option<&[ulid::Ulid]>, from: &CompileCompIn) -> Option<u8> {
    for (index, nozzle) in &self.definitions {
      if self.occupied.contains_key(index) {
        continue;
      }

      // TODO: Actually optimize this...
      if let CompileCompIn::Feeder { feeder_id, .. } = from {
        use crate::head::Align;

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
    allowed: Option<&[ulid::Ulid]>,
    from: &CompileCompIn,
    comp: ProgramDefComp,
  ) -> crate::Result<u8> {
    let Some(nozzle_id) = self.next_dry(allowed, from) else {
      return Err(PnpError::MissingNozzle {
        allowed: allowed.map(|a| a.into_iter().map(|v| (*v).into()).collect()),
        value: comp.value,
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
        rotation: program_def_comp.angle.unwrap_or(0.),
        comp_def_id: program_def_comp.id.into(),
      });
    }

    self.occupied.clear();
  }
}

pub fn save_compile_args(args: ActiveRunCompileArgs) -> crate::Result<()> {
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

/// Partially optimized by clustering feeders
///
/// TODO: mix feeder usage optimisitcally
pub fn gen_steps(
  args: &ActiveRunCompileArgs,
  program: &ProgramDef,
) -> crate::Result<Vec<ActiveProgramStep>> {
  let mut tray_mem: TrayMemory = TrayMemory::new();
  let mut nozzle_mem = NozzleMemory::new(args.nozzles.clone())?;

  let mut steps: Vec<ActiveProgramStep> = Vec::new();

  // Sorted program index
  let prog_index = program
    .components
    .iter()
    .enumerate()
    .map(|(i, v)| ((v.id, v.value.clone(), i), v))
    .collect::<BTreeMap<_, _>>();

  // Sorted feeder index
  let feeder_index = args
    .components
    .iter()
    .map(|v| ((v.comp_def_id, v.value.clone()), v.found_in.clone()))
    .collect::<BTreeMap<(ulid::Ulid, Option<String>), CompileCompIn>>();

  // All information needed to generate steps
  type PnpCommitment = (CompileCompIn, u8, ProgramDefComp);
  let mut commitments = Vec::<PnpCommitment>::new();

  fn flush_commitments(
    commitments: Vec<(CompileCompIn, u8, ProgramDefComp)>,
    output: &mut Vec<ActiveProgramStep>,
  ) {
    if commitments.is_empty() {
      return;
    }

    let best_cam = commitments.last().unwrap().0.nearest_cam();

    // Pickup
    for commit in commitments.iter() {
      output.push(match commit.0 {
        CompileCompIn::Feeder { feeder_id } => ActiveProgramStep::PickUpFeeder {
          feeder_id,
          comp_def_id: commit.2.id.into(),
          nozzle_id: commit.1,
        },

        CompileCompIn::Tray { .. } => todo!(),
        CompileCompIn::Ignore => unreachable!("Ignore component should not be used for pickup"),
      });
    }

    // Scan
    output.push(ActiveProgramStep::ScanNozzles {
      expected: commitments
        .iter()
        .map(|(_, nozzle, prog)| (*nozzle, prog.clone()))
        .collect(),
      capture_args: Default::default(),
      side: best_cam,
    });

    // Placedown
    for (feeder, nozzle_id, program_def_comp) in commitments.iter() {
      output.push(ActiveProgramStep::PlaceDown {
        nozzle_id: *nozzle_id,
        pcb_x: program_def_comp.x,
        pcb_y: program_def_comp.y,
        rotation: program_def_comp.angle.unwrap_or(0.),
        comp_def_id: program_def_comp.id.into(),
      });
    }
  }

  let table = Table::<CompDef>::new();
  for (comp_id, feeder) in feeder_index.iter() {
    if matches!(feeder, CompileCompIn::Ignore) {
      continue; // Skip components that are marked as Ignore
    }

    let footprint = table.get_one(ulid::Ulid::from(comp_id.0))?;
    let footprint = footprint.unarchived()?;

    for (_, placement) in prog_index.range((
      std::ops::Bound::Included(&(comp_id.0.into(), comp_id.1.clone(), usize::MIN)),
      std::ops::Bound::Included(&(comp_id.0.into(), comp_id.1.clone(), usize::MAX)),
    )) {
      let nozzles_allowed = footprint
        .allowed_nozzle_ids
        .as_ref()
        .map(|ids| ids.into_iter().map(|v| Ulid::from(*v)).collect::<Vec<_>>());
      let nozzles_allowed = nozzles_allowed.as_ref().map(|v| v.as_ref());

      // No space for this component on nozzles, flush steps to program
      if nozzle_mem.next_dry(nozzles_allowed, feeder).is_none() {
        flush_commitments(std::mem::take(&mut commitments), &mut steps);
        nozzle_mem.clear();
      }

      let nozzle_id = nozzle_mem.next(nozzles_allowed, feeder, (*placement).clone())?;
      commitments.push((feeder.clone(), nozzle_id, (*placement).clone()));
    }
  }

  flush_commitments(std::mem::take(&mut commitments), &mut steps);

  Ok(steps)
}

pub fn compile_program_steps(args: ActiveRunCompileArgs) -> crate::Result<ActiveRun> {
  let table = Table::<ProgramDef>::new();
  let program = table.get_one(Ulid::from(args.program_id))?;
  let program = program.unarchived()?;

  let steps = gen_steps(&args, &program)?;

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

  Ok(ActiveRun {
    program,
    finished: 0,
    total_requested: args.request_amount,
    next: super::ActiveRunNext::Initialize,
    steps,

    run_error: None,

    matrix_nozzles: BTreeMap::new(),
    matrix_pcb: None,
    rotate_90: args.rotate_90,
    speed_prec: 3.0,
  })
}
