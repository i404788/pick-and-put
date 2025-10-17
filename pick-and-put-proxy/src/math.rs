use std::f32::consts::PI;

use facet::Facet;
use nalgebra::{Matrix4, Rotation, UnitQuaternion, Vector3, Vector4};

#[derive(
  Debug, Clone, Copy, serde::Deserialize, serde::Serialize, Facet, PartialEq, PartialOrd,
)]
#[qubit::ts(optional_fields)]
pub struct Vec3 {
  pub x: f32,
  pub y: f32,
  pub z: f32,
}

impl Vec3 {
  pub const fn new(x: f32, y: f32, z: f32) -> Self {
    Vec3 { x, y, z }
  }
}

impl From<Vec3> for Vector3<f32> {
  fn from(value: Vec3) -> Self {
    Vector3::new(value.x, value.y, value.z)
  }
}

impl From<Vector3<f32>> for Vec3 {
  fn from(value: Vector3<f32>) -> Self {
    Vec3 {
      x: value.x,
      y: value.y,
      z: value.z,
    }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize, Facet)]
#[qubit::ts(optional_fields)]
pub struct Quaternion {
  pub x: f32,
  pub y: f32,
  pub z: f32,
  pub w: f32,
}

impl Quaternion {
  pub fn to_rotation(&self) -> nalgebra::Rotation<f32, 3> {
    nalgebra::UnitQuaternion::from_quaternion(nalgebra::Quaternion::from_vector(Vector4::new(
      self.x, self.y, self.z, self.w,
    )))
    .to_rotation_matrix()
  }

  pub fn identity() -> Self {
    nalgebra::UnitQuaternion::identity().into()
  }

  pub fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self {
    Quaternion { x, y, z, w }
  }
}

impl From<nalgebra::Rotation<f32, 3>> for Quaternion {
  fn from(value: nalgebra::Rotation<f32, 3>) -> Self {
    UnitQuaternion::from_rotation_matrix(&value).into()
  }
}

impl From<nalgebra::UnitQuaternion<f32>> for Quaternion {
  fn from(value: nalgebra::UnitQuaternion<f32>) -> Self {
    Quaternion::from_xyzw(value.i, value.j, value.k, value.w)
  }
}

impl From<Quaternion> for nalgebra::UnitQuaternion<f32> {
  fn from(value: Quaternion) -> Self {
    UnitQuaternion::from_quaternion(nalgebra::Quaternion::from_vector(Vector4::new(
      value.x, value.y, value.z, value.w,
    )))
  }
}

/// A position describing XYZ (translational), and C (rotational around Z) axes
#[derive(
  Debug, Clone, Copy, serde::Deserialize, serde::Serialize, Facet, PartialEq, PartialOrd,
)]
#[qubit::ts(optional_fields)]
pub struct TransformXYZC {
  pub position: Vec3,
  pub c: f32,
}

impl TransformXYZC {
  pub const IDENTITY: Self = Self::new(0., 0., 0., 0.);

  pub const fn new(x: f32, y: f32, z: f32, c: f32) -> Self {
    TransformXYZC {
      position: Vec3::new(x, y, z),
      c,
    }
  }

  pub fn mirror_xy(self) -> Self {
    TransformXYZC {
      position: Vec3::new(-self.position.x, -self.position.y, self.position.z),
      c: self.c + PI,
    }
  }

  pub fn add_child(&self, other: &Self) -> Self {
    let tf = Transform::from(*self);
    let otf = Transform::from(*other);

    let ntf = tf.add(&otf);
    let euler = ntf.rotation.to_rotation().euler_angles();

    assert!(euler.0.abs() < 0.1, "Unexpected X rotation in XYZC add");
    assert!(euler.1.abs() < 0.1, "Unexpected Y rotation in XYZC add");

    TransformXYZC {
      position: ntf.position,
      c: euler.2,
    }
  }
}

impl From<TransformXYZC> for Transform {
  fn from(value: TransformXYZC) -> Self {
    Transform {
      position: value.position,
      rotation: nalgebra::UnitQuaternion::from_axis_angle(&Vector3::z_axis(), value.c).into(),
    }
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[qubit::ts(optional_fields)]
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

  pub fn as_nalgebra_parts(&self) -> (Vector3<f32>, UnitQuaternion<f32>) {
    (self.position.into(), self.rotation.into())
  }

  // Add 2 transforms together with parameter as child
  pub fn add(&self, other: &Transform) -> Transform {
    let (pos, rot) = self.as_nalgebra_parts();
    let (cpos, crot) = other.as_nalgebra_parts();

    Transform {
      position: (pos + rot.inverse().transform_vector(&cpos)).into(),
      rotation: (rot * crot).into(),
    }
  }

  // Subtract with parameter as parent
  pub fn sub_parent(&self, other: &Transform) -> Transform {
    let (pos, rot) = self.as_nalgebra_parts();
    let (ppos, prot) = other.as_nalgebra_parts();

    let rot = rot * prot.inverse();
    let pos = prot.transform_vector(&(pos - ppos));
    Transform {
      position: pos.into(),
      rotation: rot.into(),
    }
  }

  // Inverse of add (parameter as child)
  pub fn sub(&self, other: &Transform) -> Transform {
    let (pos, rot) = self.as_nalgebra_parts();
    let (cpos, crot) = other.as_nalgebra_parts();

    let rot = rot * crot.inverse();
    let pos = pos - rot.inverse().transform_vector(&cpos);
    Transform {
      position: pos.into(),
      rotation: rot.into(),
    }
  }

  pub fn inverse(&self) -> Transform {
    let (pos, rot) = self.as_nalgebra_parts();

    let inv_rot = rot.inverse();
    let inv_pos = inv_rot.transform_vector(&-pos);
    Transform {
      position: inv_pos.into(),
      rotation: inv_rot.into(),
    }
  }
}
