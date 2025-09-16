use std::collections::{BTreeMap, BTreeSet, HashSet};

use feox_db::Table;
use ulid::Ulid;

use crate::{
  active_run::ActiveRun,
  database::{CompDef, Feeder, NozzleDef, ProgramDef, ProgramDefComp},
  feeder::FeedersAttached,
  head::{is_head_xy_ok, offsets::nearest_frame_camera},
  nozzle::NozzlesAttached,
  position::Position,
  CameraSide, PnpError,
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
    #[ts(as = "String")]
    feeder_id: ulid::Ulid,
  },
  Ignore,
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
  pub fn from_attached() -> crate::Result<Self> {
    let mut definitions: BTreeMap<u8, NozzleDef> = BTreeMap::new();
    let table = Table::<NozzleDef>::new();

    for (nozzle_id, def_id) in NozzlesAttached::get().nozzles.iter() {
      let nozzle_def = table.get_one(*def_id)?.unarchived()?;
      definitions.insert(*nozzle_id, nozzle_def);
    }

    Ok(Self {
      definitions,
      occupied: BTreeMap::new(),
    })
  }

  pub fn clear(&mut self) {
    self.occupied.clear()
  }

  pub fn next_dry(&self, allowed: Option<&[Ulid]>, from: &CompileCompIn) -> Option<u8> {
    for (index, nozzle) in &self.definitions {
      if self.occupied.contains_key(index) {
        continue;
      }

      // TODO: this should only be a preliminary check (since it can change during the program), it should be verified while running
      if let CompileCompIn::Feeder { feeder_id, .. } = from {
        use crate::head::Align;

        let table = Table::<Feeder>::new();
        let feeder = table.get_one(*feeder_id).ok()?;
        let feeder = feeder.unarchived().ok()?;
        let feeder_pos = feeder.origin.position;

        if !is_head_xy_ok(feeder_pos.x, feeder_pos.y, &Align::Nozzle(*index)).unwrap() {
          continue;
        }
      }

      let Some(allowed) = allowed else {
        return Some(*index);
      };

      if allowed.is_empty() || allowed.contains(&nozzle.id) {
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
        allowed: allowed.map(|a| a.iter().map(|v| (*v).into()).collect()),
        value: comp.value,
      });
    };

    self.occupied.insert(nozzle_id, comp);
    Ok(nozzle_id)
  }

  pub fn placedown_nozzles(&mut self, steps: &mut Vec<ActiveProgramStep>) {
    steps.push(ActiveProgramStep::ScanNozzles {
      expected: self
        .occupied
        .iter()
        .map(|(id, comp)| (*id, comp.clone()))
        .collect(),
      capture_args: Default::default(),
    });

    for (nozzle_id, program_def_comp) in self.occupied.iter() {
      steps.push(ActiveRunStep::PlaceDown {
        nozzle_id: *nozzle_id,
        pcb_x: program_def_comp.x,
        pcb_y: program_def_comp.y,
        rotation: program_def_comp.angle.unwrap_or(0.),
        comp_def_id: program_def_comp.id,
      });
    }

    self.occupied.clear();
  }
}

pub fn save_compile_args(args: ActiveRunCompileArgs) -> crate::Result<()> {
  let table = Table::<Feeder>::new();

  for comp in &args.components {
    if let CompileCompIn::Feeder { feeder_id } = comp.found_in {
      let feeder = table.get_one(feeder_id)?;
      let mut feeder = feeder.unarchived()?;

      feeder.attached = Some((comp.comp_def_id, comp.value.clone().unwrap_or_default()));

      table.set_one(feeder_id, &feeder)?;
    }
  }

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
) -> crate::Result<Vec<ActiveRunStep>> {
  let mut tray_mem: TrayMemory = TrayMemory::new();
  let mut nozzle_mem = NozzleMemory::from_attached()?;

  let mut steps: Vec<ActiveRunStep> = Vec::new();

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
    output: &mut Vec<ActiveRunStep>,
  ) {
    if commitments.is_empty() {
      return Ok(());
    }

    // Pickup
    for commit in commitments.iter() {
      output.push(match commit.0 {
        CompileCompIn::Feeder { feeder_id } => ActiveRunStep::PickUpFeeder {
          feeder_id,
          comp_def_id: commit.2.id,
          nozzle_id: commit.1,
        },

        CompileCompIn::Ignore => unreachable!("Ignore component should not be used for pickup"),
      });
    }

    // Scan
    output.push(ActiveRunStep::ScanNozzles {
      expected: commitments
        .iter()
        .map(|(_, nozzle, prog)| (*nozzle, prog.clone()))
        .collect(),
      capture_args: Default::default(),
    });

    // Placedown
    for (feeder, nozzle_id, program_def_comp) in commitments.iter() {
      output.push(ActiveRunStep::PlaceDown {
        nozzle_id: *nozzle_id,
        pcb_x: program_def_comp.x,
        pcb_y: program_def_comp.y,
        rotation: program_def_comp.angle.unwrap_or(0.),
        comp_def_id: program_def_comp.id,
      });
    }

    Ok(())
  }

  let table = Table::<CompDef>::new();
  for (comp_id, feeder) in feeder_index.iter() {
    if matches!(feeder, CompileCompIn::Ignore) {
      continue; // Skip components that are marked as Ignore
    }

    let footprint = table.get_one(comp_id.0)?;
    let footprint = footprint.unarchived()?;

    for (_, placement) in prog_index.range((
      std::ops::Bound::Included(&(comp_id.0, comp_id.1.clone(), usize::MIN)),
      std::ops::Bound::Included(&(comp_id.0, comp_id.1.clone(), usize::MAX)),
    )) {
      let nozzles_allowed = footprint
        .allowed_nozzle_ids
        .as_ref()
        .map(|ids| ids.to_vec());
      let nozzles_allowed = nozzles_allowed.as_ref().map(|v| v.as_ref());

      // No space for this component on nozzles, flush steps to program
      if nozzle_mem.next_dry(nozzles_allowed, feeder).is_none() {
        flush_commitments(std::mem::take(&mut commitments), &mut steps)?;
        nozzle_mem.clear();
      }

      let nozzle_id = nozzle_mem.next(nozzles_allowed, feeder, (*placement).clone())?;
      commitments.push((feeder.clone(), nozzle_id, (*placement).clone()));
    }
  }

  flush_commitments(std::mem::take(&mut commitments), &mut steps)?;

  Ok(steps)
}

pub fn compile_program_steps(args: ActiveRunCompileArgs) -> crate::Result<ActiveRun> {
  let table = Table::<ProgramDef>::new();
  let program = table.get_one(args.program_id)?;
  let program = program.unarchived()?;

  let steps = gen_steps(&args, &program)?;

  let table = Table::<Feeder>::new();
  for comp in &args.components {
    if let CompileCompIn::Feeder { feeder_id } = comp.found_in {
      let feeder = table.get_one(feeder_id)?;
      let mut feeder = feeder.unarchived()?;

      feeder.attached = Some((comp.comp_def_id, comp.value.clone().unwrap_or_default()));

      table.set_one(feeder_id, &feeder)?;
    }
  }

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
    speed_prec: 1.0,
  })
}
