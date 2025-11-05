use std::{
  collections::{BTreeMap, BTreeSet},
  usize,
};

use feox_db::Table;
use spart::{
  geometry::{EuclideanDistance, Point2D},
  kdtree::KdTree,
};
use ulid::Ulid;

use crate::{
  PnpError,
  active_run::{ActiveRun, ActiveRunStep},
  database::{CompDef, Feeder, NozzleDef, ProgramDef, ProgramDefComp},
  head::{NOZZLE_COUNT, OffsetsToHead, is_head_xy_ok},
  nozzle::NozzlesAttached,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ActiveRunCompileArgs {
  #[ts(as = "String")]
  pub program_id: ulid::Ulid,
  pub components: Vec<CompileComp>,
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

struct NozzleMemory {
  pub definitions: BTreeMap<u8, NozzleDef>,
  pub occupied: BTreeMap<u8, ProgramDefComp>,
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

  pub fn next_dry(
    &self,
    feeder_table: &Table<Feeder>,
    allowed: Option<&[Ulid]>,
    from: &CompileCompIn,
  ) -> Option<u8> {
    for (index, nozzle) in &self.definitions {
      if self.occupied.contains_key(index) {
        continue;
      }

      // TODO: this should only be a preliminary check (since it can change during the program), it should be verified while running
      if let CompileCompIn::Feeder { feeder_id, .. } = from {
        use crate::head::Align;

        let feeder = feeder_table.get_one(*feeder_id).ok()?;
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
    feeder_table: &Table<Feeder>,
    allowed: Option<&[ulid::Ulid]>,
    from: &CompileCompIn,
    comp: ProgramDefComp,
  ) -> crate::Result<u8> {
    let Some(nozzle_id) = self.next_dry(feeder_table, allowed, from) else {
      return Err(PnpError::MissingNozzle {
        allowed: allowed.map(|a| a.iter().map(|v| (*v).into()).collect()),
        value: comp.value,
      });
    };

    self.occupied.insert(nozzle_id, comp);
    Ok(nozzle_id)
  }
}

/// Partially optimized by clustering feeders
///
/// TODO: mix feeder usage optimisitcally
pub fn gen_steps(
  feeder_table: &Table<Feeder>,
  args: &ActiveRunCompileArgs,
  program: &ProgramDef,
) -> crate::Result<Vec<ActiveRunStep>> {
  let comp_def_table = Table::<CompDef>::new();
  let nozzle_mem = NozzleMemory::from_attached()?;

  /// A struct that holds the defintion (so we don't need to look it up contineusly)
  /// And the places yet to receive a step of placing this component...
  #[derive(Debug, Clone)]
  struct StepsJob {
    pub def: CompDef,
    pub value: Option<String>,
    pub found_in: CompileCompIn,
    // Yet to place in a step
    pub to_place: Vec<ProgramDefComp>,
  }

  impl PartialEq for StepsJob {
    fn eq(&self, other: &Self) -> bool {
      self.def.id == other.def.id && self.value == other.value
    }
  }

  impl StepsJob {
    pub fn pickup_step(&self, nozzle_id: u8) -> ActiveRunStep {
      let CompileCompIn::Feeder { feeder_id } = self.found_in else {
        unreachable!("Cannot generate pickup step from {:?}", self.found_in)
      };

      ActiveRunStep::PickUpFeeder {
        nozzle_id,
        feeder_id,
        comp_def_id: self.def.id,
      }
    }

    pub fn is_head_xy_ok(
      &self,
      nozzle_id: u8,
      feeder_table: &Table<Feeder>,
    ) -> crate::Result<bool> {
      let CompileCompIn::Feeder { feeder_id } = self.found_in else {
        unreachable!("Cannot validate step from {:?}", self.found_in)
      };

      // TODO: this should only be a preliminary check (since it can change during the program), it should be verified while running
      use crate::head::Align;
      let feeder_pos = feeder_table
        .get_one(feeder_id)?
        .unarchived()?
        .origin
        .position;

      is_head_xy_ok(feeder_pos.x, feeder_pos.y, &Align::Nozzle(nozzle_id))
    }
  }

  let mut kdtree: KdTree<Point2D<(Ulid, Option<String>)>> = KdTree::new();
  let mut steps_queue: BTreeMap<(Ulid, Option<String>), StepsJob> = BTreeMap::new();

  for component in args.components.iter() {
    // FIXME: if height > 8 or (height > 4 & distance to nearest component < 1mm) defer placement to end of program
    let position = match component.found_in {
      CompileCompIn::Ignore => continue,
      CompileCompIn::Feeder { feeder_id } => {
        let feeder = feeder_table.get_one(feeder_id)?.unarchived()?;
        feeder.origin.position
      }
    };

    let def = comp_def_table
      .get_one(component.comp_def_id)
      .unwrap()
      .unarchived()
      .unwrap();

    let data = StepsJob {
      def,
      value: component.value.clone(),
      found_in: component.found_in.clone(),
      to_place: Default::default(),
    };

    let key = (component.comp_def_id, component.value.clone());
    steps_queue.insert(key.clone(), data);

    let point = Point2D::new(position.x as f64, position.y as f64, Some(key));
    kdtree.insert(point).unwrap();
  }

  for to_place in program.components.iter() {
    let identifier = (to_place.id, to_place.value.clone());

    let Some(point) = steps_queue.get_mut(&identifier) else {
      // If the point does not exit, it has been ignored
      // See the for loop above
      continue;
    };

    point.to_place.push(to_place.clone());
  }

  let offsets = OffsetsToHead::load();
  let mut output_steps: Vec<ActiveRunStep> = Vec::new();

  while !steps_queue.is_empty() {
    log::debug!("Cycle {}", output_steps.len());

    if output_steps.len() > 1000 {
      log::warn!(
        "Exceeded maximum cycles for compilation, most likely an unsatisfiable condition triggered"
      );
      return Err(PnpError::UnexpectedError(
        "Exceeded maximum cycles for compilation, most likely an unsatisfiable condition triggered"
          .to_string(),
      ));
    }

    // Current (expected) position
    // At the beginning of each loop, we know we've placed down items.
    // Therefor, the current position is the PCB (see positions/mod.rs)
    let mut position = Point2D::new(532.0, 92.0, None);

    // These are the final steps that will be added to the compiled program
    let mut steps_pickup: Vec<ActiveRunStep> = Vec::with_capacity(NOZZLE_COUNT);
    let mut steps_placedown: Vec<ActiveRunStep> = Vec::with_capacity(NOZZLE_COUNT);
    let mut step_scan: BTreeMap<u8, ProgramDefComp> = BTreeMap::new();

    // let nozzle = nozzle_mem.next_dry(feeder_table, allowed, from);
    for (nozzle_id, nozzle_def) in nozzle_mem.definitions.iter() {
      let mut xy = position.clone();
      xy.x -= offsets.nozzles[*nozzle_id as usize - 1].x as f64;
      xy.y -= offsets.nozzles[*nozzle_id as usize - 1].y as f64;

      let mut knn_nearest = kdtree.knn_search::<EuclideanDistance>(&xy, 10);

      println!("nearest {knn_nearest:?}");
      while !knn_nearest.is_empty() {
        let closest = knn_nearest.remove(0);
        let job_key = closest.data.clone().unwrap();

        let job = steps_queue.get_mut(&job_key).expect("Item doesn't exist");
        // let Some(job) = steps_queue.get_mut(&job_key) else {
        //   // Because of a bug in kdtree.delete()
        //   // The deleted points still match.
        //   // We can assume that if the job is not found, we can safely ignore it.
        //   continue;
        // };

        if let Some(ref allowed) = job.def.allowed_nozzle_ids
          && !allowed.contains(&nozzle_def.id)
        {
          // This nozzle is not allowed to pick up the component
          // Try the next closest (max of 15)
          continue;
        }

        if !job.is_head_xy_ok(*nozzle_id, feeder_table)? {
          // This nozzle is not able to pick up the component
          // Try the next closest
          log::trace!(
            "Nozzle {} cannot reach candidate feeder for component {}",
            *nozzle_id,
            job.def.name
          );
          continue;
        }

        let Some(placedown_at) = job.to_place.pop() else {
          log::warn!("Removed job {job_key:?} because empty pop");
          // This job does not have any placement in the queue
          // Most likely a component feeder registered but not used in this program.

          // TODO: This does not actually work!
          // See issuee kdtree
          kdtree.delete(&closest);

          steps_queue.remove(&job_key);
          continue;
        };

        // Alright we've determined the closest component
        // Now lets build the actual steps that will run
        steps_pickup.push(job.pickup_step(*nozzle_id));

        steps_placedown.push(ActiveRunStep::PlaceDown {
          nozzle_id: *nozzle_id,
          pcb_x: placedown_at.x,
          pcb_y: placedown_at.y,
          rotation: placedown_at.angle.unwrap_or(0.0),
          comp_def_id: job.def.id,
        });

        step_scan.insert(*nozzle_id, placedown_at);

        // Next lets see if the job's queue is empty
        if job.to_place.is_empty() {
          log::debug!("Removed job {job_key:?} because empty queue");

          // We remove if from the kdtree lookup so it will never match again
          // TODO: This does not actually work!
          // See issuee kdtree
          kdtree.delete(&closest);

          // And we remove that job from the overall queue
          // TODO: Technically not needed as it's been removed from the kdtree
          steps_queue.remove(&job_key);
        }

        // Finally we should update where our location is
        position = closest;
        // We subtract the nozzle offsets so we know where the head is more accurately
        position.x += offsets.nozzles[*nozzle_id as usize - 1].x as f64;
        position.y += offsets.nozzles[*nozzle_id as usize - 1].y as f64;

        break;
      }
    }
    // All nozzles have been processed and are hopefully occupied.
    // Let's add the just created steps!

    output_steps.extend(steps_pickup);

    output_steps.push(ActiveRunStep::ScanNozzles {
      expected: step_scan,
      capture_args: crate::camera::CaptureArgs {
        flash_inner: Some(true),
        flash_middle: Some(true),
        flash_outer: Some(true),
        brightness_prec: Some(0.8),
        ..Default::default()
      },
    });

    output_steps.extend(steps_placedown);
  }

  // If steps_queue is empty, it will break this while loop
  Ok(output_steps)

  // // Sorted feeder index
  // let feeder_index = args
  //   .components
  //   .iter()
  //   .map(|v| ((v.comp_def_id, v.value.clone()), v.found_in.clone()))
  //   .collect::<BTreeMap<(ulid::Ulid, Option<String>), CompileCompIn>>();

  // // All information needed to generate steps
  // type PnpCommitment = (CompileCompIn, u8, ProgramDefComp);
  // let mut commitments = Vec::<PnpCommitment>::new();

  // fn flush_commitments(
  //   commitments: Vec<(CompileCompIn, u8, ProgramDefComp)>,
  //   output: &mut Vec<ActiveRunStep>,
  // ) {
  //   if commitments.is_empty() {
  //     return;
  //   }

  //   // Pickup
  //   for commit in commitments.iter() {
  //     output.push(match commit.0 {
  //       CompileCompIn::Feeder { feeder_id } => ActiveRunStep::PickUpFeeder {
  //         feeder_id,
  //         comp_def_id: commit.2.id,
  //         nozzle_id: commit.1,
  //       },

  //       CompileCompIn::Ignore => unreachable!("Ignore component should not be used for pickup"),
  //     });
  //   }

  //   // Scan
  //   output.push(ActiveRunStep::ScanNozzles {
  //     expected: commitments
  //       .iter()
  //       .map(|(_, nozzle, prog)| (*nozzle, prog.clone()))
  //       .collect(),
  //     capture_args: crate::camera::CaptureArgs {
  //       flash_inner: Some(true),
  //       flash_middle: Some(true),
  //       flash_outer: Some(true),
  //       brightness_prec: Some(0.8),
  //       ..Default::default()
  //     },
  //   });

  //   // Placedown
  //   for (_feeder, nozzle_id, program_def_comp) in commitments.iter() {
  //     output.push(ActiveRunStep::PlaceDown {
  //       nozzle_id: *nozzle_id,
  //       pcb_x: program_def_comp.x,
  //       pcb_y: program_def_comp.y,
  //       rotation: program_def_comp.angle.unwrap_or(0.),
  //       comp_def_id: program_def_comp.id,
  //     });
  //   }
  // }

  // for (comp_id, feeder) in feeder_index.iter() {
  //   if matches!(feeder, CompileCompIn::Ignore) {
  //     continue; // Skip components that are marked as Ignore
  //   }

  //   let footprint = comp_def_table.get_one(comp_id.0)?;
  //   let footprint = footprint.unarchived()?;

  //   for (_, placement) in prog_index.range((
  //     std::ops::Bound::Included(&(comp_id.0, comp_id.1.clone(), usize::MIN)),
  //     std::ops::Bound::Included(&(comp_id.0, comp_id.1.clone(), usize::MAX)),
  //   )) {
  //     let nozzles_allowed = footprint
  //       .allowed_nozzle_ids
  //       .as_ref()
  //       .map(|ids| ids.to_vec());
  //     let nozzles_allowed = nozzles_allowed.as_ref().map(|v| v.as_ref());

  //     // No space for this component on nozzles, flush steps to program
  //     if nozzle_mem
  //       .next_dry(feeder_table, nozzles_allowed, feeder)
  //       .is_none()
  //     {
  //       flush_commitments(std::mem::take(&mut commitments), &mut steps);
  //       nozzle_mem.clear();
  //     }

  //     let nozzle_id =
  //       nozzle_mem.next(feeder_table, nozzles_allowed, feeder, (*placement).clone())?;
  //     commitments.push((feeder.clone(), nozzle_id, (*placement).clone()));
  //   }
  // }

  // flush_commitments(std::mem::take(&mut commitments), &mut steps);

  // Ok(steps)
}

pub fn compile_program_steps(args: ActiveRunCompileArgs) -> crate::Result<ActiveRun> {
  let table = Table::<ProgramDef>::new();
  let program = table.get_one(args.program_id)?;
  let program = program.unarchived()?;

  let table = Table::<Feeder>::new();
  let steps = gen_steps(&table, &args, &program)?;

  for comp in &args.components {
    if let CompileCompIn::Feeder { feeder_id } = comp.found_in {
      let feeder = table.get_one(feeder_id)?;
      let mut feeder = feeder.unarchived()?;

      feeder.attached = Some((comp.comp_def_id, comp.value.clone().unwrap_or_default()));

      table.set_one(feeder_id, &feeder)?;
    }
  }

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
