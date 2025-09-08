use std::{
    ops::RangeInclusive,
    sync::{Arc, RwLock},
};

use bevy::{
    color::LinearRgba,
    ecs::{component::Component, entity::Entity},
    math::{Quat, Vec3},
    render::camera::PerspectiveProjection,
};

use super::traits::*;

#[derive(Component)]
pub struct IKAlignTo {
    pub target: GlobalAnchor,
    pub epoch: usize,
}

#[derive(Component)]
pub struct PickObject {
    pub transform: GlobalAnchor,
}

impl Locatable for PickObject {
    fn position(&self) -> &GlobalAnchor {
        &self.transform
    }
}

#[derive(Component)]
pub struct BevyPnpHead {
    pub transform: GlobalAnchor,
    pub xy_range: (RangeInclusive<f32>, RangeInclusive<f32>),

    pub cameras: Vec<Entity>,
    pub nozzles: Vec<Entity>,
}

impl Locatable for BevyPnpHead {
    fn position(&self) -> &GlobalAnchor {
        &self.transform
    }
}

impl BevyPnpHead {
    pub fn move_to(&mut self, x: f32, y: f32) {
        let mut tf = self.transform.write();
        tf.local_transform.position.x = x;
        tf.local_transform.position.y = y;
    }
}

impl Head for BevyPnpHead {
    type CameraId = Entity;
    type NozzleId = Entity;

    fn xy_range(&self) -> (RangeInclusive<f32>, RangeInclusive<f32>) {
        self.xy_range.clone()
    }

    async fn home(&self) -> Result<()> {
        todo!()
    }

    async fn move_xy(&self, position: (f32, f32)) -> Result<()> {
        todo!()
    }

    fn get_cameras(&self) -> &[Entity] {
        &self.cameras
    }

    fn get_nozzles(&self) -> &[Entity] {
        &self.nozzles
    }
}

impl BevyPnpHead {
    pub fn new(x: RangeInclusive<f32>, y: RangeInclusive<f32>) -> Self {
        let head_transform = GlobalAnchor::new(AnchoredPosition::new((
            Vec3::new(*x.start(), *y.start(), 20.),
            Quat::default().into(),
        )));

        Self {
            transform: head_transform,
            xy_range: (x, y),
            cameras: vec![],
            nozzles: vec![],
        }
    }
}

#[derive(Component)]
pub struct BevyFeeder {
    pub transform: GlobalAnchor,
    pub component_bb: (f32, f32, f32),
}

impl Locatable for BevyFeeder {
    fn position(&self) -> &GlobalAnchor {
        &self.transform
    }
}

impl Feeder for BevyFeeder {
    async fn pre_pick(&self) -> Result<()> {
        todo!()
    }

    async fn post_pick(&self) -> Result<()> {
        todo!()
    }
}

#[derive(Component)]
pub struct BevyPnpNozzle {
    pub transform: GlobalAnchor,
    pub z_range: RangeInclusive<f32>,
}

impl Locatable for BevyPnpNozzle {
    fn position(&self) -> &GlobalAnchor {
        &self.transform
    }
}

impl Nozzle for BevyPnpNozzle {
    async fn rotate_to(&mut self, rad: f32) -> Result<()> {
        todo!()
    }

    async fn move_to(&mut self, z: f32) -> Result<()> {
        let actual_z = z.clamp(*self.z_range.start(), *self.z_range.end());
        todo!()
    }

    async fn pick_control(&mut self, state: NozzleControl) -> Result<()> {
        todo!()
    }
}

#[derive(Component)]
pub struct BevyPnpCamera {
    pub transform: GlobalAnchor,
    pub intrinsics: Intrinsics,
    pub last_capture: Image<<BevyPnpCamera as Camera>::Pixel>,
}

impl BevyPnpCamera {
    pub fn perspective_projection(&self) -> PerspectiveProjection {
        todo!("Convert intrinsics to bevy")
    }
}

impl Locatable for BevyPnpCamera {
    fn position(&self) -> &GlobalAnchor {
        &self.transform
    }
}

impl Camera for BevyPnpCamera {
    type Pixel = LinearRgba;

    fn intrinsics(&self) -> Intrinsics {
        self.intrinsics.clone()
    }

    async fn reset(&self) -> Result<()> {
        todo!()
    }

    async fn capture(&mut self) -> Result<()> {
        todo!()
    }

    async fn get_image(&mut self) -> Result<&Image<Self::Pixel>> {
        Ok(&self.last_capture)
    }
}
