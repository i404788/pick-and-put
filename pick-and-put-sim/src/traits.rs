use std::{
    ops::RangeInclusive,
    sync::{RwLockReadGuard, RwLockWriteGuard},
};

use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};
use nalgebra::{Matrix4, Rotation, UnitQuaternion, Vector4};

// TODO
pub enum Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone)]
pub struct Image<T> {
    data: Vec<T>,
    stride: usize,
}

/// Quaternion in machine space (X=right, Y=forward, Z=up)
#[derive(Debug, Clone, Copy)]
pub struct Quaternion(Quat);

impl Quaternion {
    pub fn to_rotation(&self) -> nalgebra::Rotation<f32, 3> {
        let q = self.0;
        nalgebra::UnitQuaternion::from_quaternion(nalgebra::Quaternion::from_vector(Vector4::new(
            q.x, q.y, q.z, q.w,
        )))
        .to_rotation_matrix()
    }
}

impl From<nalgebra::UnitQuaternion<f32>> for Quaternion {
    fn from(value: nalgebra::UnitQuaternion<f32>) -> Self {
        Quaternion(Quat::from_xyzw(value.i, value.j, value.k, value.w))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quaternion,
}

impl Transform {
    pub fn to_matrix(&self) -> Matrix4<f32> {
        let mut mat = self.rotation.to_rotation().to_homogeneous();
        let p = self.position;
        let translation = Vector4::new(p.x, p.y, p.z, 1.);
        mat.set_column(3, &translation);
        mat
    }

    pub fn from_matrix(src: Matrix4<f32>) -> Self {
        let translation = src.column(3);
        let pos = Vec3::new(translation[0], translation[1], translation[2]);
        let rotation = src.fixed_view::<3, 3>(0, 0);
        let rotation = Rotation::<_, 3>::from_matrix(&rotation.into());
        let rotation = UnitQuaternion::from_rotation_matrix(&rotation);
        Transform {
            position: pos,
            rotation: rotation.into(),
        }
    }

    // Add 2 transforms together with parameter as child
    pub fn add(&self, other: &Transform) -> Transform {
        Transform {
            position: self.position + self.rotation.inverse().mul_vec3(other.position),
            rotation: self.rotation.mul_quat(other.rotation).normalize(),
        }
    }

    // Subtract with parameter as parent
    pub fn sub_parent(&self, other: &Transform) -> Transform {
        let rot = self.rotation.mul_quat(other.rotation.inverse()).normalize();

        let pos = other.rotation.mul_vec3(self.position - other.position);
        Transform {
            position: pos,
            rotation: rot,
        }
    }

    // Inverse of add (parameter as child)
    pub fn sub(&self, other: &Transform) -> Transform {
        let rot = self.rotation.mul_quat(other.rotation.inverse()).normalize();

        let pos = self.position - rot.inverse().mul_vec3(other.position);
        Transform {
            position: pos,
            rotation: rot,
        }
    }

    pub fn inverse(&self) -> Transform {
        let inv_rot = self.rotation.inverse();
        let inv_pos = inv_rot.mul_vec3(-self.position);
        Transform {
            position: inv_pos,
            rotation: inv_rot,
        }
    }
}

impl From<Transform> for bevy::transform::components::Transform {
    fn from(value: Transform) -> Self {
        bevy::transform::components::Transform {
            translation: value.position.xzy(),
            rotation: value.rotation.into(),
            scale: Vec3::ONE,
        }
    }
}

impl From<bevy::transform::components::Transform> for Transform {
    fn from(value: bevy::transform::components::Transform) -> Self {
        Transform {
            position: value.translation.xzy(),
            rotation: value.rotation.into(),
        }
    }
}

impl From<(Vec3, Quaternion)> for Transform {
    fn from(value: (Vec3, Quaternion)) -> Self {
        Transform {
            position: value.0,
            rotation: value.1,
        }
    }
}

impl Quaternion {
    pub fn mul_quat(self, other: Quaternion) -> Quaternion {
        Quaternion(self.0.mul_quat(other.0))
    }

    pub fn mul_vec3(self, other: Vec3) -> Vec3 {
        self.0.mul_vec3(other)
    }

    pub fn inverse(self) -> Quaternion {
        Quat::from(self).inverse().into()
    }

    pub fn normalize(self) -> Self {
        Quat::from(self).normalize().into()
    }
}

impl From<Quat> for Quaternion {
    fn from(value: Quat) -> Self {
        Quaternion(Quat::from_xyzw(value.z, value.x, value.y, value.w))
    }
}

impl From<Quaternion> for Quat {
    fn from(value: Quaternion) -> Self {
        Quat::from_xyzw(value.0.y, value.0.z, value.0.x, value.0.w)
    }
}

impl<T> Image<T> {
    pub fn empty() -> Self {
        Image {
            data: Vec::new(),
            stride: 0,
        }
    }
}

#[derive(Clone)]
pub struct Intrinsics {
    frame_sizes: Vec<(usize, usize)>,
    fov: f32,
    focal_length: f32,
}

impl Default for Intrinsics {
    fn default() -> Self {
        Intrinsics {
            frame_sizes: vec![(240, 240)],
            fov: 50.,
            focal_length: 8.,
        }
    }
}

#[derive(Clone)]
pub struct GlobalAnchor(std::sync::Arc<std::sync::RwLock<AnchoredPosition>>);

impl GlobalAnchor {
    pub fn new(inner: AnchoredPosition) -> Self {
        Self(std::sync::Arc::new(std::sync::RwLock::new(inner)))
    }

    pub fn read(&self) -> RwLockReadGuard<AnchoredPosition> {
        self.0.read().unwrap()
    }

    pub fn write(&self) -> RwLockWriteGuard<AnchoredPosition> {
        self.0.write().unwrap()
    }
}

// pub type GlobalAnchor = std::sync::Arc<std::sync::RwLock<AnchoredPosition>>;
pub struct AnchoredPosition {
    anchor: Option<GlobalAnchor>,
    // TODO: replace bevy structs
    pub local_transform: Transform,
}

impl AnchoredPosition {
    pub fn new(transform: impl Into<Transform>) -> Self {
        AnchoredPosition {
            anchor: None,
            local_transform: transform.into(),
        }
    }

    pub fn with_parent(mut self, parent: GlobalAnchor) -> Self {
        self.anchor = Some(parent);
        self
    }

    pub fn parent(&self) -> Option<GlobalAnchor> {
        self.anchor.clone()
    }
}

impl AnchoredPosition {
    pub fn global_transform(&self) -> Transform {
        if let Some(anchor) = self.anchor.as_ref() {
            let parent_transform = {
                let parent = anchor.read();
                parent.global_transform()
            };

            parent_transform.add(&self.local_transform)
        } else {
            self.local_transform
        }
    }

    // Find the required transform of parent which results in this transform
    pub fn inverse_parent(&self, desired: Transform) -> Transform {
        let anchor = self
            .anchor
            .as_ref()
            .expect("Only possible if parent exists"); // Otherwise desired = Out
        let (parent_global, parent_local) = {
            let parent = anchor.read();

            (parent.global_transform(), parent.local_transform)
        };

        // IDENITY if parent is root
        let grandparent_global = parent_global.sub(&parent_local);

        let parent_global_req = desired.sub(&self.local_transform);

        // println!("parent req: {:?}", parent_global_req);

        parent_global_req.sub_parent(&grandparent_global)
    }
}

pub enum NozzleControl {
    Pick,
    Put,
    Neutral,
}

pub trait Machine {
    type HeadImpl: Head;

    // 3D positon + 2D pointing vector
    fn loaded_pcb_position(&self) -> (Vec3, Vec2);

    async fn pcb_loaded(&self) -> Result<bool>;
    async fn load_pcb(&self) -> Result<()>;
    async fn unload_pcb(&self) -> Result<()>;

    async fn get_heads(&self) -> Vec<std::sync::Arc<Self::HeadImpl>>;
}

pub trait Head: Locatable {
    type CameraId;
    type NozzleId;

    fn xy_range(&self) -> (RangeInclusive<f32>, RangeInclusive<f32>);

    // Includes calibration
    async fn home(&self) -> Result<()>;
    async fn move_xy(&self, position: (f32, f32)) -> Result<()>;

    fn get_cameras(&self) -> &[Self::CameraId];
    fn get_nozzles(&self) -> &[Self::NozzleId];
}

pub trait Feeder: Locatable {
    /// Typically open feeder
    async fn pre_pick(&self) -> Result<()>;
    /// Typicall close feeder or move location for tray
    async fn post_pick(&self) -> Result<()>;
}

pub trait Nozzle: Locatable {
    async fn rotate_to(&mut self, rad: f32) -> Result<()>;
    async fn move_to(&mut self, z: f32) -> Result<()>;
    async fn pick_control(&mut self, state: NozzleControl) -> Result<()>;
}

pub trait Camera: Locatable {
    type Pixel: Sized;

    // Camera information (fov, max width/height, focal length)
    fn intrinsics(&self) -> Intrinsics;

    async fn reset(&self) -> Result<()>;
    async fn capture(&mut self) -> Result<()>;
    async fn get_image(&mut self) -> Result<&Image<Self::Pixel>>;
}

pub trait Locatable {
    fn position(&self) -> &GlobalAnchor;
}

#[cfg(test)]
mod test {
    use std::f32::consts::PI;

    use approx::assert_abs_diff_eq;

    use super::*;

    #[test]
    fn transform_reversability() {
        let a = Transform {
            position: Vec3::new(1., 2., 3.),
            rotation: Quaternion(Quat::from_rotation_x(PI / 4.)),
        };

        let b = Transform {
            position: Vec3::new(3., 2., 1.),
            rotation: Quaternion(Quat::from_rotation_x(PI / 2.)),
        };

        let a_b = a.add(&b);
        println!("a+b={:?}", a_b);

        let a_bmb = a_b.sub(&b);
        println!("a+b-b={:?}", a_bmb);
        println!("a={:?}", a);

        // TODO: distance check
        assert_eq!(a.position, a_bmb.position);
        assert_eq!(a.rotation.0, a_bmb.rotation.0)
    }
}
