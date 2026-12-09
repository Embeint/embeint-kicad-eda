// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from glibc2.39 flt-32 sin/cos/sincos sources and headers.
// Copyright (C) 2018-2024 Free Software Foundation, Inc.
// The original LGPL2.1-or-later sources are relicensed under GPL3-or-later
// as permitted by LGPL2.1 section3. See licenses/GLIBC-COPYING.LIB.
//
// The tangent kernel is derived from Sun fdlibm:
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
// Developed at SunPro, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this software is freely
// granted, provided that this notice is preserved.
//! Target glibc2.39 SSE2 binary32 primitives. No host transcendental calls or FMA.

const INV_PIO4: [u32; 24] = [
    0xa2, 0xa2f9, 0xa2f983, 0xa2f9836e, 0xf9836e4e, 0x836e4e44, 0x6e4e4415, 0x4e441529, 0x441529fc,
    0x1529fc27, 0x29fc2757, 0xfc2757d1, 0x2757d1f5, 0x57d1f534, 0xd1f534dd, 0xf534ddc0, 0x34ddc0db,
    0xddc0db62, 0xc0db6295, 0xdb629599, 0x6295993c, 0x95993c43, 0x993c4390, 0x3c439041,
];
const PIO2: f64 = f64::from_bits(0x3ff921fb54442d18);
const INV_PIO2_SCALED: f64 = f64::from_bits(0x41645f306dc9c883);
const PI63: f64 = f64::from_bits(0x3c1921fb54442d18);
const C: [f64; 5] = [
    1.0,
    f64::from_bits(0xbfdffffffd0c621c),
    f64::from_bits(0x3fa55553e1068f19),
    f64::from_bits(0xbf56c087e89a359d),
    f64::from_bits(0x3ef99343027bf8c3),
];
const S: [f64; 3] = [
    f64::from_bits(0xbfc555545995a603),
    f64::from_bits(0x3f81107605230bc4),
    f64::from_bits(0xbf2994eb3774cf24),
];
fn top(x: f32) -> u32 {
    (x.to_bits() >> 20) & 0x7ff
}
fn invalid(x: f32) -> f32 {
    let w = x.to_bits();
    f32::from_bits(if w & 0x7fffff != 0 {
        w | 0x00400000
    } else {
        0xffc00000
    })
}
fn reduce_fast(x: f64) -> (f64, i32) {
    let r = x * INV_PIO2_SCALED;
    let n = ((r as i32) + 0x800000) >> 24;
    (x - f64::from(n) * PIO2, n)
}
fn reduce_large(w: u32) -> (f64, i32) {
    let index = ((w >> 26) & 15) as usize;
    let shift = (w >> 23) & 7;
    let x = ((w & 0xffffff) | 0x800000) << shift;
    // The first product is uint32 in the source, before widening to uint64.
    let r0 = u64::from(x.wrapping_mul(INV_PIO4[index]));
    let r1 = u64::from(x) * u64::from(INV_PIO4[index + 4]);
    let r2 = u64::from(x) * u64::from(INV_PIO4[index + 8]);
    let mut r = ((r2 >> 32) | (r0 << 32)).wrapping_add(r1);
    let n = r.wrapping_add(1 << 61) >> 62;
    r = r.wrapping_sub(n << 62);
    ((r as i64 as f64) * PI63, n as i32)
}
fn polynomials(x: f64, x2: f64, negative_cos: bool, n: i32) -> (f32, f32) {
    let [mut c0, mut c1, mut c2, mut c3, mut c4] = C;
    if negative_cos {
        c0 = -c0;
        c1 = -c1;
        c2 = -c2;
        c3 = -c3;
        c4 = -c4;
    }
    let x4 = x2 * x2;
    let x3 = x2 * x;
    let c2poly = c3 + x2 * c4;
    let s1 = S[1] + x2 * S[2];
    let c1poly = c0 + x2 * c1;
    let x5 = x3 * x2;
    let x6 = x4 * x2;
    let s = x + x3 * S[0];
    let c = c1poly + x4 * c2;
    let sn = (s + x5 * s1) as f32;
    let cs = (c + x6 * c2poly) as f32;
    if n & 1 == 0 {
        (sn, cs)
    } else {
        (cs, sn)
    }
}
pub fn sincos(x: f32) -> (f32, f32) {
    if top(x) < top(f32::from_bits(0x3f490fdb)) {
        if top(x) < top(f32::from_bits(0x39800000)) {
            return (x, 1.0);
        }
        let a = f64::from(x);
        return polynomials(a, a * a, false, 0);
    }
    let (a, n, sign) = if top(x) < top(120.0) {
        let (a, n) = reduce_fast(f64::from(x));
        (a, n, 0)
    } else if top(x) < top(f32::INFINITY) {
        let (a, n) = reduce_large(x.to_bits());
        (a, n, (x.to_bits() >> 31) as i32)
    } else {
        let v = invalid(x);
        return (v, v);
    };
    let signs = [1.0, -1.0, -1.0, 1.0];
    polynomials(
        a * signs[((n + sign) & 3) as usize],
        a * a,
        (n + sign) & 2 != 0,
        n,
    )
}
pub fn sin(x: f32) -> f32 {
    sincos(x).0
}
pub fn cos(x: f32) -> f32 {
    sincos(x).1
}
pub fn sqrt(x: f32) -> f32 {
    if x.is_nan() {
        return invalid(x);
    }
    if x < 0.0 {
        return f32::from_bits(0xffc00000);
    }
    libm::sqrtf(x)
}
const T: [f32; 13] = [
    f32::from_bits(0x3eaaaaab),
    f32::from_bits(0x3e088889),
    f32::from_bits(0x3d5d0dd1),
    f32::from_bits(0x3cb327a4),
    f32::from_bits(0x3c11371f),
    f32::from_bits(0x3b6b6916),
    f32::from_bits(0x3abede48),
    f32::from_bits(0x3a1a26c8),
    f32::from_bits(0x398137b9),
    f32::from_bits(0x38a3f445),
    f32::from_bits(0x3895c07a),
    f32::from_bits(0xb79bae5f),
    f32::from_bits(0x37d95384),
];
fn kernel_tan(mut x: f32, mut y: f32, iy: i32) -> f32 {
    let hx = x.to_bits() as i32;
    let ix = hx & 0x7fffffff;
    if ix < 0x39000000 {
        if (ix | (iy + 1)) == 0 {
            return 1.0 / x.abs();
        }
        return if iy == 1 { x } else { -1.0 / x };
    }
    if ix >= 0x3f2ca140 {
        if hx < 0 {
            x = -x;
            y = -y;
        }
        let z = f32::from_bits(0x3f490fda) - x;
        let w = f32::from_bits(0x33222168) - y;
        x = z + w;
        y = 0.0;
        if x.abs() < f32::from_bits(0x39000000) {
            return ((1 - ((hx >> 30) & 2)) * iy) as f32 * (1.0 - (2 * iy) as f32 * x);
        }
    }
    let z = x * x;
    let w = z * z;
    let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11]))));
    let v = z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))));
    let s = z * x;
    let mut r = y + z * (s * (r + v) + y);
    r += T[0] * s;
    let w = x + r;
    if ix >= 0x3f2ca140 {
        let v = iy as f32;
        return (1 - ((hx >> 30) & 2)) as f32 * (v - 2.0 * (x - (w * w / (w + v) - r)));
    }
    if iy == 1 {
        return w;
    }
    let z = f32::from_bits(w.to_bits() & 0xfffff000);
    let v = r - (z - x);
    let a = -1.0 / w;
    let t = f32::from_bits(a.to_bits() & 0xfffff000);
    let s = 1.0 + t * z;
    t + a * (s + t * v)
}
pub fn tan(x: f32) -> f32 {
    let ix = x.to_bits() & 0x7fffffff;
    if ix <= 0x3f490fda {
        return kernel_tan(x, 0.0, 1);
    }
    if ix >= 0x7f800000 {
        return invalid(x);
    }
    let (a, n) = if top(x) < top(120.0) {
        reduce_fast(f64::from(x))
    } else {
        let (a, n) = reduce_large(x.to_bits());
        (if x.is_sign_negative() { -a } else { a }, n)
    };
    let y0 = a as f32;
    let y1 = (a - f64::from(y0)) as f32;
    kernel_tan(y0, y1, 1 - ((n & 1) << 1))
}
