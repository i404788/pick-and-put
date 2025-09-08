use nalgebra::{DMatrix, DVector, LU, Matrix3, Matrix4, Vector3, Vector4};

fn axis_rot(t: &Matrix4<f64>) -> Vector3<f64> {
    let r = t.fixed_view::<3, 3>(0, 0);
    Vector3::new(
        r[(2, 1)] - r[(1, 2)],
        r[(0, 2)] - r[(2, 0)],
        r[(1, 0)] - r[(0, 1)],
    )
}

fn d7_ours(aa: &[Matrix4<f64>], bb: &[Matrix4<f64>]) -> Matrix4<f64> {
    let n = aa.len();

    // Calculate Rotation R
    let mut a = DMatrix::zeros(3, n);
    let mut b = DMatrix::zeros(3, n);

    for i in 0..n {
        a.set_column(i, &axis_rot(&aa[i]));
        b.set_column(i, &axis_rot(&bb[i]));
    }

    // Solve R * B = A using least squares (equivalent to MATLAB's A/B)
    let b_pinv = b.pseudo_inverse(1e-9).expect("Pseudo-inverse failed");
    let mut r = &a * &b_pinv;

    // Ensure R is 3x3
    let mut r = r.fixed_resize::<3, 3>(0.0);

    // Iterative orthonormalization method
    let i = Matrix3::identity();
    for _ in 0..2 {
        let s = r.transpose() * r;
        let numerator = (3.0 * i) + s;
        let denominator = i + (3.0 * s);
        if let Some(inv_denom) = denominator.try_inverse() {
            r = r * numerator * inv_denom;
        }
    }

    // Compute translation t
    let mut c = DMatrix::zeros(3 * n, 3);
    let mut d = DVector::zeros(3 * n);

    for i in 0..n {
        let a_rot = aa[i].fixed_view::<3, 3>(0, 0).into_owned();
        let a_trans = aa[i].fixed_view::<3, 1>(0, 3).into_owned();
        let b_trans = bb[i].fixed_view::<3, 1>(0, 3).into_owned();

        // C(3*i-2:3*i,:) = eye(3) - AA{i}(1:3,1:3)
        let c_block = Matrix3::identity() - a_rot;
        c.fixed_view_mut::<3, 3>(3 * i, 0).copy_from(&c_block);

        // d(3*i-2:3*i,:) = AA{i}(1:3,4) - R*BB{i}(1:3,4)
        let d_block = a_trans - r * b_trans;
        d.fixed_view_mut::<3, 1>(3 * i, 0).copy_from(&d_block);
    }

    // Solve C * t = d using least squares (MATLAB's C\d)
    let svd = c.svd(true, true);
    let t = svd.solve(&d, 1e-9).expect("SVD solve failed");
    let t = t.fixed_resize::<3, 1>(0.0);

    // Form transformation matrix T
    let mut t_mat = Matrix4::identity();
    t_mat.fixed_view_mut::<3, 3>(0, 0).copy_from(&r);
    t_mat.fixed_view_mut::<3, 1>(0, 3).copy_from(&t);

    t_mat
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use nalgebra::{Matrix3, Matrix4, UnitQuaternion, UnitVector3, Vector3};
    use rand::Rng;

    fn random_transform() -> Matrix4<f64> {
        let mut rng = rand::rng();

        // Generate random rotation
        let axis = UnitVector3::new_normalize(Vector3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
        ));
        let angle = rng.random_range(0.1..std::f64::consts::PI); // Avoid zero angle
        let rotation = UnitQuaternion::from_axis_angle(&axis.into(), angle).to_homogeneous();

        // Generate random translation
        let mut transform = Matrix4::identity();
        transform
            .fixed_view_mut::<3, 3>(0, 0)
            .copy_from(&rotation.fixed_view::<3, 3>(0, 0));
        transform
            .fixed_view_mut::<3, 1>(0, 3)
            .copy_from(&Vector3::new(
                rng.random_range(-10.0..10.0),
                rng.random_range(-10.0..10.0),
                rng.random_range(-10.0..10.0),
            ));

        transform
    }

    fn small_transform() -> Matrix4<f64> {
        let mut rng = rand::rng();

        // Generate small rotation
        let axis = UnitVector3::new_normalize(Vector3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
        ));
        let angle = rng.random_range(0.01..0.1); // Small angle
        let rotation = UnitQuaternion::from_axis_angle(&axis, angle).to_homogeneous();

        // Generate small translation
        let mut transform = Matrix4::identity();
        transform
            .fixed_view_mut::<3, 3>(0, 0)
            .copy_from(&rotation.fixed_view::<3, 3>(0, 0));
        transform
            .fixed_view_mut::<3, 1>(0, 3)
            .copy_from(&Vector3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(-1.0..1.0),
                rng.random_range(-1.0..1.0),
            ));

        transform
    }

    #[test]
    fn test_identity_transform() {
        // Test with identical transformations
        let n = 5;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        for _ in 0..n {
            let transform = random_transform();
            aa.push(transform);
            bb.push(transform);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, Matrix4::identity(), epsilon = 1e-6);
    }

    #[test]
    fn test_small_pure_translation() {
        // Test with pure translation
        let n = 5;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        let translation = Vector3::new(2.0, 3.0, 4.0);
        let translation_mat = {
            let mut t = Matrix4::identity();
            t.fixed_view_mut::<3, 1>(0, 3).copy_from(&translation);
            t
        };

        for _ in 0..n {
            let b = random_transform();
            let a = translation_mat * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, translation_mat, epsilon = 1e-6);
    }

    #[test]
    fn test_small_pure_rotation() {
        // Test with pure rotation
        let n = 5;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        let axis = Vector3::z_axis();
        let angle = std::f64::consts::FRAC_PI_4;
        let rotation = UnitQuaternion::from_axis_angle(&axis, angle).to_homogeneous();

        for _ in 0..n {
            let b = random_transform();
            let a = rotation * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, rotation, epsilon = 1e-6);
    }

    #[test]
    fn test_random_transforms() {
        // Test with random transformations
        let n = 10;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        // Generate a random transformation T
        let t = random_transform();

        for _ in 0..n {
            let b = random_transform();
            let a = t * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, t, epsilon = 1e-6);
    }

    #[test]
    fn test_pure_translation() {
        // Test with pure translation
        let n = 5;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        let translation = Vector3::new(0.2, 0.3, 0.4);
        let translation_mat = {
            let mut t = Matrix4::identity();
            t.fixed_view_mut::<3, 1>(0, 3).copy_from(&translation);
            t
        };

        for _ in 0..n {
            let b = small_transform();
            let a = translation_mat * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, translation_mat, epsilon = 1e-6);
    }

    #[test]
    fn test_pure_rotation() {
        // Test with pure rotation
        let n = 5;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        let axis = Vector3::z_axis();
        let angle = 0.1; // Small angle
        let rotation = UnitQuaternion::from_axis_angle(&axis, angle).to_homogeneous();

        for _ in 0..n {
            let b = small_transform();
            let a = rotation * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, rotation, epsilon = 1e-6);
    }

    #[test]
    fn test_small_transforms() {
        // Test with small random transformations
        let n = 10;
        let mut aa = Vec::new();
        let mut bb = Vec::new();

        // Generate a small random transformation T
        let t = small_transform();

        for _ in 0..n {
            let b = small_transform();
            let a = t * b;

            aa.push(a);
            bb.push(b);
        }

        let result = d7_ours(&aa, &bb);
        assert_abs_diff_eq!(result, t, epsilon = 1e-6);
    }
}
