//! Recognises rigid camera transforms in raw memory.
//!
//! A camera can be stored as its camera-to-world transform (rows or columns: right, up, back,
//! position) or as the inverse, a world-to-camera view matrix. Both have an orthonormal 3x3
//! rotation block. The camera's world position is read directly from a camera transform and
//! recovered as `-Rᵀt` from a view matrix. Projection or view-projection composites are not
//! rigid and are not matched here.

pub type Vec3 = [f32; 3];

/// Where the rotation and translation sit inside the 16 (or 12) floats at an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// 4x4, translation in the fourth row (m12, m13, m14). Row-vector convention.
    Row4x4,
    /// 3x4 or 4x4, translation in the fourth column (m3, m7, m11). Column-vector convention.
    Col3x4,
    /// Four packed rows of three floats: rotation rows, then translation (m9, m10, m11).
    Packed4x3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Camera-to-world: the translation is the camera position.
    Camera,
    /// World-to-camera: the camera position is `-Rᵀt`.
    View,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    pub layout: Layout,
    pub kind: Kind,
}

impl Form {
    pub const ALL: [Form; 6] = [
        Form { layout: Layout::Row4x4, kind: Kind::Camera },
        Form { layout: Layout::Row4x4, kind: Kind::View },
        Form { layout: Layout::Col3x4, kind: Kind::Camera },
        Form { layout: Layout::Col3x4, kind: Kind::View },
        Form { layout: Layout::Packed4x3, kind: Kind::Camera },
        Form { layout: Layout::Packed4x3, kind: Kind::View },
    ];

    /// Bytes a match of this form occupies, from its address.
    pub fn bytes(self) -> usize {
        match self.layout {
            Layout::Row4x4 => 64,
            Layout::Col3x4 | Layout::Packed4x3 => 48,
        }
    }

    pub fn name(self) -> &'static str {
        match (self.layout, self.kind) {
            (Layout::Row4x4, Kind::Camera) => "row4x4-camera",
            (Layout::Row4x4, Kind::View) => "row4x4-view",
            (Layout::Col3x4, Kind::Camera) => "col3x4-camera",
            (Layout::Col3x4, Kind::View) => "col3x4-view",
            (Layout::Packed4x3, Kind::Camera) => "packed4x3-camera",
            (Layout::Packed4x3, Kind::View) => "packed4x3-view",
        }
    }

    pub fn parse(s: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == s)
    }
}

/// A rigid transform as read from memory: `r[i]` is the i-th stored row of the 3x3 block.
#[derive(Clone, Copy, Debug)]
pub struct Rigid {
    pub r: [Vec3; 3],
    pub t: Vec3,
}

const UNIT_TOL: f32 = 2e-3;

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn finite(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// Cheap first test on the first three floats: a rotation's first row has unit length.
#[inline]
pub fn first_row_is_unit(m: &[f32]) -> bool {
    let l = m[0] * m[0] + m[1] * m[1] + m[2] * m[2];
    (l - 1.0).abs() < UNIT_TOL * 4.0
}

/// Reads the rotation and translation of `layout` from `m` (at least `bytes()/4` floats), if
/// the 3x3 block is orthonormal with determinant +1.
pub fn rigid(m: &[f32], layout: Layout) -> Option<Rigid> {
    let (r, t) = match layout {
        Layout::Row4x4 => {
            if m.len() < 16 || (m[15] - 1.0).abs() > UNIT_TOL || m[3].abs() > UNIT_TOL || m[7].abs() > UNIT_TOL || m[11].abs() > UNIT_TOL {
                return None;
            }
            ([[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]], [m[12], m[13], m[14]])
        }
        Layout::Col3x4 => {
            if m.len() < 12 {
                return None;
            }
            ([[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]], [m[3], m[7], m[11]])
        }
        Layout::Packed4x3 => {
            if m.len() < 12 {
                return None;
            }
            ([[m[0], m[1], m[2]], [m[3], m[4], m[5]], [m[6], m[7], m[8]]], [m[9], m[10], m[11]])
        }
    };
    if !finite(&r.concat()) || !finite(&t) {
        return None;
    }
    for i in 0..3 {
        if (dot(r[i], r[i]) - 1.0).abs() > UNIT_TOL {
            return None;
        }
        if dot(r[i], r[(i + 1) % 3]).abs() > UNIT_TOL {
            return None;
        }
    }
    let c = [
        r[0][1] * r[1][2] - r[0][2] * r[1][1],
        r[0][2] * r[1][0] - r[0][0] * r[1][2],
        r[0][0] * r[1][1] - r[0][1] * r[1][0],
    ];
    if dot(c, r[2]) < 0.5 {
        return None; // a reflection, or not a rotation
    }
    Some(Rigid { r, t })
}

/// The camera's world position for `form`, and its three axes in world space.
pub fn camera(m: &[f32], form: Form) -> Option<(Vec3, [Vec3; 3])> {
    let g = rigid(m, form.layout)?;
    let rows = g.r;
    let cols = [
        [rows[0][0], rows[1][0], rows[2][0]],
        [rows[0][1], rows[1][1], rows[2][1]],
        [rows[0][2], rows[1][2], rows[2][2]],
    ];
    // Row-vector layouts (Row4x4, Packed4x3) transform as x·M; column-vector Col3x4 as M·x.
    let row_vector = form.layout != Layout::Col3x4;
    Some(match (form.kind, row_vector) {
        (Kind::Camera, true) => (g.t, rows),
        (Kind::Camera, false) => (g.t, cols),
        // x_view = x·R + t, so the camera sits at p with p·R = -t, p = -t·Rᵀ; its axes are R's columns.
        (Kind::View, true) => ([-dot(g.t, rows[0]), -dot(g.t, rows[1]), -dot(g.t, rows[2])], cols),
        // x_view = R·x + t, so p = -Rᵀ·t; the camera's axes are R's rows.
        (Kind::View, false) => ([-dot(g.t, cols[0]), -dot(g.t, cols[1]), -dot(g.t, cols[2])], rows),
    })
}

pub fn distance(a: Vec3, b: Vec3) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    dot(d, d).sqrt()
}

/// The game's camera forward direction from VISE `GET_GAMEPLAY_CAM_ROT` (radians, Z up,
/// heading 0 = +Y), as the bundled freecam example computes it.
pub fn forward_from_rotation(pitch: f32, yaw: f32) -> Vec3 {
    [-yaw.sin() * pitch.cos(), yaw.cos() * pitch.cos(), pitch.sin()]
}

/// Which of the camera's axes, with sign, best matches `forward`, and the angle in degrees.
pub fn best_axis(axes: [Vec3; 3], forward: Vec3) -> (String, f32) {
    let mut best = (String::new(), f32::MAX);
    for (i, a) in axes.iter().enumerate() {
        for sign in [1.0f32, -1.0] {
            let c = (sign * dot(*a, forward)).clamp(-1.0, 1.0);
            let deg = c.acos().to_degrees();
            if deg < best.1 {
                best = (format!("{}axis{}", if sign > 0.0 { "+" } else { "-" }, i), deg);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A yawed and pitched rotation, rows = camera axes (right, up, back) in world space.
    fn axes() -> [Vec3; 3] {
        let (y, p) = (0.7f32, -0.3f32);
        let right = [y.cos(), y.sin(), 0.0];
        let fwd = [-y.sin() * p.cos(), y.cos() * p.cos(), p.sin()];
        let back = [-fwd[0], -fwd[1], -fwd[2]];
        let up = [
            back[1] * right[2] - back[2] * right[1],
            back[2] * right[0] - back[0] * right[2],
            back[0] * right[1] - back[1] * right[0],
        ];
        [right, up, back]
    }
    const POS: Vec3 = [-1201.25, 834.5, 31.75];

    fn close(a: Vec3, b: Vec3) -> bool {
        distance(a, b) < 1e-2
    }

    #[test]
    fn row_camera_reads_position_from_fourth_row() {
        let a = axes();
        let m = [a[0][0], a[0][1], a[0][2], 0., a[1][0], a[1][1], a[1][2], 0., a[2][0], a[2][1], a[2][2], 0., POS[0], POS[1], POS[2], 1.];
        let (p, ax) = camera(&m, Form { layout: Layout::Row4x4, kind: Kind::Camera }).unwrap();
        assert!(close(p, POS));
        let (axis, deg) = best_axis(ax, forward_from_rotation(-0.3, 0.7));
        assert_eq!(axis, "-axis2");
        assert!(deg < 0.1);
    }

    #[test]
    fn column_view_recovers_position_as_minus_r_transpose_t() {
        let a = axes(); // view rotation rows = camera axes
        let t = [-dot(a[0], POS), -dot(a[1], POS), -dot(a[2], POS)];
        let m = [a[0][0], a[0][1], a[0][2], t[0], a[1][0], a[1][1], a[1][2], t[1], a[2][0], a[2][1], a[2][2], t[2]];
        let (p, _) = camera(&m, Form { layout: Layout::Col3x4, kind: Kind::View }).unwrap();
        assert!(close(p, POS), "{p:?}");
        assert!(distance(camera(&m, Form { layout: Layout::Col3x4, kind: Kind::Camera }).unwrap().0, POS) > 1.0);
    }

    #[test]
    fn row_view_recovers_position() {
        let a = axes(); // x·R with R's columns = camera axes, so R = axesᵀ
        let r = [[a[0][0], a[1][0], a[2][0]], [a[0][1], a[1][1], a[2][1]], [a[0][2], a[1][2], a[2][2]]];
        // t = -p·R
        let t = [
            -(POS[0] * r[0][0] + POS[1] * r[1][0] + POS[2] * r[2][0]),
            -(POS[0] * r[0][1] + POS[1] * r[1][1] + POS[2] * r[2][1]),
            -(POS[0] * r[0][2] + POS[1] * r[1][2] + POS[2] * r[2][2]),
        ];
        let m = [r[0][0], r[0][1], r[0][2], 0., r[1][0], r[1][1], r[1][2], 0., r[2][0], r[2][1], r[2][2], 0., t[0], t[1], t[2], 1.];
        let (p, ax) = camera(&m, Form { layout: Layout::Row4x4, kind: Kind::View }).unwrap();
        assert!(close(p, POS), "{p:?}");
        assert!(best_axis(ax, forward_from_rotation(-0.3, 0.7)).1 < 0.1);
    }

    #[test]
    fn packed_camera_and_rejections() {
        let a = axes();
        let m = [a[0][0], a[0][1], a[0][2], a[1][0], a[1][1], a[1][2], a[2][0], a[2][1], a[2][2], POS[0], POS[1], POS[2]];
        assert!(close(camera(&m, Form { layout: Layout::Packed4x3, kind: Kind::Camera }).unwrap().0, POS));
        // Scaled, reflected and NaN blocks are not cameras.
        let mut scaled = m;
        scaled[0] *= 1.5;
        assert!(rigid(&scaled, Layout::Packed4x3).is_none());
        let mut mirrored = m;
        for i in 6..9 {
            mirrored[i] = -mirrored[i];
        }
        assert!(rigid(&mirrored, Layout::Packed4x3).is_none());
        let mut nan = m;
        nan[10] = f32::NAN;
        assert!(rigid(&nan, Layout::Packed4x3).is_none());
        assert_eq!(Form::parse("col3x4-view"), Some(Form { layout: Layout::Col3x4, kind: Kind::View }));
    }
}
