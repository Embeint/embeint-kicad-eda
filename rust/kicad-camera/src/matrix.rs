// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from GLM0.9.9.8, Copyright (C) 2005-2015 G-Truc Creation.
// GLM is distributed under the MIT/Expat licence; see licenses/GLM-COPYRIGHT.
//! GLM's scalar operation order. Matrices store four columns.
use crate::sse2::{add as fa, div as fd, mul as fm, sub as fs};
use crate::{float, Vec3};
pub type Matrix4 = [[f32; 4]; 4];
pub fn identity() -> Matrix4 {
    core::array::from_fn(|c| core::array::from_fn(|r| if c == r { 1.0 } else { 0.0 }))
}
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(fa(a.x, b.x), fa(a.y, b.y), fa(a.z, b.z))
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(fs(a.x, b.x), fs(a.y, b.y), fs(a.z, b.z))
}
pub fn scale(a: Vec3, b: f32) -> Vec3 {
    Vec3::new(fm(a.x, b), fm(a.y, b), fm(a.z, b))
}
pub fn length(a: Vec3) -> f32 {
    float::sqrt(fa(fa(fm(a.y, a.y), fm(a.x, a.x)), fm(a.z, a.z)))
}
pub fn vector(m: &Matrix4, v: [f32; 4]) -> [f32; 4] {
    // The actual camera TU calls GLM's generic operator*: vector scalars are
    // multiplication destinations and its right partial sum is added first.
    core::array::from_fn(|r| {
        fa(
            fa(fm(v[3], m[3][r]), fm(v[2], m[2][r])),
            fa(fm(v[0], m[0][r]), fm(v[1], m[1][r])),
        )
    })
}
pub fn vector3(m: &Matrix4, v: Vec3, w: f32) -> Vec3 {
    let a = vector(m, [v.x, v.y, v.z, w]);
    Vec3::new(a[0], a[1], a[2])
}
pub fn normalize_frustum(a: Vec3) -> Vec3 {
    let n = fa(fa(fm(a.y, a.y), fm(a.x, a.x)), fm(a.z, a.z));
    scale(a, fd(1.0, float::sqrt(n)))
}
/// The constant up-axis product is inlined in the separately compiled camera
/// adapter. GCC keeps its X partial sum and reciprocal as SSE2 destinations;
/// the other basis products call GLM's generic matrix/vector operator instead.
pub fn up_basis(m: &Matrix4) -> Vec3 {
    let x = fa(
        fa(fm(0.0, m[0][0]), m[1][0]),
        fa(fm(m[2][0], 0.0), fm(m[3][0], 0.0)),
    );
    let y = fa(
        fa(fm(m[2][1], 0.0), fm(m[3][1], 0.0)),
        fa(fm(m[0][1], 0.0), m[1][1]),
    );
    let z = fa(
        fa(fm(m[2][2], 0.0), fm(m[3][2], 0.0)),
        fa(fm(m[0][2], 0.0), m[1][2]),
    );
    let n = fa(fa(fm(y, y), fm(x, x)), fm(z, z));
    let reciprocal = fd(1.0, float::sqrt(n));
    Vec3::new(fm(reciprocal, x), fm(y, reciprocal), fm(z, reciprocal))
}
pub fn multiply(a: &Matrix4, b: &Matrix4) -> Matrix4 {
    // GLM's matrix/matrix product is left-associated, unlike matrix/vector.
    core::array::from_fn(|c| {
        core::array::from_fn(|r| {
            fa(
                fm(b[c][3], a[3][r]),
                fa(
                    fa(fm(b[c][0], a[0][r]), fm(b[c][1], a[1][r])),
                    fm(b[c][2], a[2][r]),
                ),
            )
        })
    })
}
/// The two constant-identity GLM translations in CAMERA::updateViewMatrix.
/// GCC keeps all zero products (including 0*inf), while folding the signed
/// basis into subtractions for the negated look-at translation.
pub fn camera_translation(v: Vec3) -> Matrix4 {
    let mut m = identity();
    let x0 = fm(0.0, v.x);
    let y0 = fm(v.y, 0.0);
    let z0 = fm(v.z, 0.0);
    m[3] = [
        fa(fa(fa(y0, v.x), z0), 0.0),
        fa(fa(fa(v.y, x0), z0), 0.0),
        fa(fa(v.z, fa(y0, x0)), 0.0),
        fa(fa(z0, fa(y0, x0)), 1.0),
    ];
    m
}
pub fn lookat_translation(v: Vec3) -> Matrix4 {
    let mut m = identity();
    let yn = fm(v.y, -0.0);
    let xn = fm(-v.x, 0.0);
    let zn = fm(-v.z, 0.0);
    m[3] = [
        fa(fa(fs(yn, v.x), zn), 0.0),
        fa(fa(fs(fm(v.x, -0.0), v.y), zn), 0.0),
        fa(fs(fa(yn, xn), v.z), 0.0),
        fa(fa(fa(yn, xn), zn), 1.0),
    ];
    m
}
pub fn set_view_lookat_translation(v: Vec3) -> Matrix4 {
    let mut m = identity();
    let yn = fm(v.y, -0.0);
    let xn = fm(v.x, -0.0);
    let nx = fm(-v.x, 0.0);
    let zn = fm(-v.z, 0.0);
    let a = fa(nx, yn);
    m[3] = [
        fa(fa(zn, fs(yn, v.x)), 0.0),
        fa(fa(zn, fs(xn, v.y)), 0.0),
        fa(fs(a, v.z), 0.0),
        fa(fa(zn, a), 1.0),
    ];
    m
}
pub fn rotate(m: &Matrix4, angle: f32, v: Vec3) -> Matrix4 {
    let (s, c) = float::sincos(angle);
    let axis = normalize_frustum(v);
    let a = [axis.x, axis.y, axis.z];
    let t = [
        fm(fs(1.0, c), a[0]),
        fm(fs(1.0, c), a[1]),
        fm(fs(1.0, c), a[2]),
    ];
    let r = [
        [
            fa(fm(t[0], a[0]), c),
            fa(fm(t[0], a[1]), fm(s, a[2])),
            fs(fm(t[0], a[2]), fm(s, a[1])),
        ],
        [
            fs(fm(t[1], a[0]), fm(s, a[2])),
            fa(fm(t[1], a[1]), c),
            fa(fm(t[1], a[2]), fm(s, a[0])),
        ],
        [
            fa(fm(a[0], t[2]), fm(s, a[1])),
            fs(fm(a[1], t[2]), fm(s, a[0])),
            fa(fm(t[2], a[2]), c),
        ],
    ];
    let mut out = *m;
    for col in 0..3 {
        for row in 0..4 {
            let p0 = fm(r[col][0], m[0][row]);
            let p1 = fm(r[col][1], m[1][row]);
            let p2 = if col == 2 {
                fm(m[2][row], r[col][2])
            } else {
                fm(r[col][2], m[2][row])
            };
            out[col][row] = fa(if col == 1 { fa(p0, p1) } else { fa(p1, p0) }, p2);
        }
    }
    out
}
pub fn inverse(m: &Matrix4) -> Matrix4 {
    let c00 = fs(fm(m[2][2], m[3][3]), fm(m[3][2], m[2][3]));
    let c02 = fs(fm(m[3][3], m[1][2]), fm(m[3][2], m[1][3]));
    let c03 = fs(fm(m[2][3], m[1][2]), fm(m[2][2], m[1][3]));
    let c04 = fs(fm(m[3][3], m[2][1]), fm(m[2][3], m[3][1]));
    let c06 = fs(fm(m[3][3], m[1][1]), fm(m[1][3], m[3][1]));
    let c07 = fs(fm(m[2][3], m[1][1]), fm(m[1][3], m[2][1]));
    let c08 = fs(fm(m[3][2], m[2][1]), fm(m[2][2], m[3][1]));
    let c10 = fs(fm(m[3][2], m[1][1]), fm(m[1][2], m[3][1]));
    let c11 = fs(fm(m[2][2], m[1][1]), fm(m[1][2], m[2][1]));
    let c12 = fs(fm(m[3][3], m[2][0]), fm(m[2][3], m[3][0]));
    let c14 = fs(fm(m[3][3], m[1][0]), fm(m[1][3], m[3][0]));
    let c15 = fs(fm(m[2][3], m[1][0]), fm(m[1][3], m[2][0]));
    let c16 = fs(fm(m[3][2], m[2][0]), fm(m[2][2], m[3][0]));
    let c18 = fs(fm(m[3][2], m[1][0]), fm(m[1][2], m[3][0]));
    let c19 = fs(fm(m[2][2], m[1][0]), fm(m[1][2], m[2][0]));
    let c20 = fs(fm(m[3][1], m[2][0]), fm(m[2][1], m[3][0]));
    let c22 = fs(fm(m[3][1], m[1][0]), fm(m[3][0], m[1][1]));
    let c23 = fs(fm(m[2][1], m[1][0]), fm(m[2][0], m[1][1]));
    let fac = [
        [c00, c00, c02, c03],
        [c04, c04, c06, c07],
        [c08, c08, c10, c11],
        [c12, c12, c14, c15],
        [c16, c16, c18, c19],
        [c20, c20, c22, c23],
    ];
    let v = core::array::from_fn::<_, 4, _>(|i| [m[1][i], m[0][i], m[0][i], m[0][i]]);
    let mut out = [[0.0; 4]; 4];
    // Per-lane target operand choices in GLM's scalar cofactor expressions.
    // Bits 2/1/0 select Fac-first for the first/second/third product respectively.
    const ORDER: [[u8; 4]; 4] = [[0, 2, 7, 7], [0, 7, 7, 7], [3, 7, 7, 6], [1, 7, 7, 0]];
    let product = |a: f32, b: f32, flip: bool| if flip { fm(b, a) } else { fm(a, b) };
    let cofactor = |col: usize, row: usize, a: f32, b: f32, c: f32, x: f32, y: f32, z: f32| {
        let mask = ORDER[col][row];
        fa(
            fs(product(a, x, mask & 4 != 0), product(b, y, mask & 2 != 0)),
            product(c, z, mask & 1 != 0),
        )
    };
    for i in 0..4 {
        let a = cofactor(
            0, i, v[1][i], v[2][i], v[3][i], fac[0][i], fac[1][i], fac[2][i],
        );
        let b = cofactor(
            1, i, v[0][i], v[2][i], v[3][i], fac[0][i], fac[3][i], fac[4][i],
        );
        let c = cofactor(
            2, i, v[0][i], v[1][i], v[3][i], fac[1][i], fac[3][i], fac[5][i],
        );
        let d = cofactor(
            3, i, v[0][i], v[1][i], v[2][i], fac[2][i], fac[4][i], fac[5][i],
        );
        // GLM's constant SignA/SignB vectors are compiled as sign-bit flips.
        // Multiplication by a runtime -1 preserves a NaN's sign instead.
        out[0][i] = if i & 1 == 0 { a } else { -a };
        out[1][i] = if i & 1 == 0 { -b } else { b };
        out[2][i] = if i & 1 == 0 { c } else { -c };
        out[3][i] = if i & 1 == 0 { -d } else { d };
    }
    let d = core::array::from_fn::<_, 4, _>(|i| fm(m[0][i], out[i][0]));
    let inv = fd(1.0, fa(fa(d[0], d[1]), fa(d[2], d[3])));
    for column in &mut out {
        for n in column {
            *n = fm(*n, inv);
        }
    }
    out
}
pub fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Matrix4 {
    let tang = float::tan(fd(fovy, 2.0));
    let mut m = [[0.0; 4]; 4];
    m[0][0] = fd(1.0, fm(aspect, tang));
    m[1][1] = fd(1.0, tang);
    m[2][2] = fd(-fa(far, near), fs(far, near));
    m[2][3] = -1.0;
    m[3][2] = fd(-fm(fm(2.0, far), near), fs(far, near));
    m
}
pub fn ortho(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Matrix4 {
    let mut m = identity();
    m[0][0] = fd(2.0, fs(right, left));
    m[1][1] = fd(2.0, fs(top, bottom));
    m[2][2] = fd(-2.0, fs(far, near));
    m[3][0] = fd(-fa(right, left), fs(right, left));
    m[3][1] = fd(-fa(top, bottom), fs(top, bottom));
    m[3][2] = fd(-fa(far, near), fs(far, near));
    m
}
pub fn radians(degrees: f32) -> f32 {
    fm(degrees, f32::from_bits(0x3c8efa35))
}
