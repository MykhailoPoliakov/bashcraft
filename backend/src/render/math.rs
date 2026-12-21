use crate::render::raster::{Point2, Ver3};

#[derive(Copy, Clone, Debug)]
pub struct Ver4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

// m[row][col]
#[derive(Copy, Clone, Debug)]
pub struct Mat4 { pub m: [[f32; 4]; 4] }

impl Mat4 {
    // 3 MOVE
    pub fn translate(tx: f32, ty: f32, tz: f32) -> Self {
        Self { m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [tx,  ty,  tz,  1.0],
        ] }
    }

    // 3 SIZE
    pub fn scale(sx: f32, sy: f32, sz: f32) -> Self {
        Self { m: [
            [sx,  0.0, 0.0, 0.0],
            [0.0, sy,  0.0, 0.0],
            [0.0, 0.0, sz,  0.0],
            [0.0, 0.0, 0.0, 1.0],
        ] }
    }

    // ROTATION, n in radians
    pub fn rotate_x(n: f32) -> Self {
        let (s, c) = n.sin_cos();
        Self { m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, c,   s,   0.0],
            [0.0, -s,  c,   0.0],
            [0.0, 0.0, 0.0, 1.0],
        ] }
    }

    pub fn rotate_y(n: f32) -> Self {
        let (s, c) = n.sin_cos();
        Self { m: [
            [c,   0.0, -s,  0.0],
            [0.0, 1.0, 0.0, 0.0],
            [s,   0.0, c,   0.0],
            [0.0, 0.0, 0.0, 1.0],
        ] }
    }

    pub fn rotate_z(n: f32) -> Self {
        let (s, c) = n.sin_cos();
        Self { m: [
            [c,   s,   0.0, 0.0],
            [-s,  c,   0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ] }
    }

    // 5 Mcam = T x R
    pub fn camera(pos: Ver3, right: Ver3, up: Ver3, forward: Ver3) -> Self {
        let t = Mat4::translate(-pos.x, -pos.y, -pos.z);
        let r = Mat4 { m: [
            [right.x, up.x, forward.x, 0.0],
            [right.y, up.y, forward.y, 0.0],
            [right.z, up.z, forward.z, 0.0],
            [0.0,     0.0,  0.0,       1.0],
        ] };
        t.mul(&r)
    }

    // 4, 6, 7
    pub fn projection(h_fov: f32, width: usize, height: usize, near: f32, far: f32) -> Self {
        let right = (h_fov / 2.0).tan();
        let top = right * height as f32 / width as f32;
        let (left, bottom) = (-right, -top);
        Self { m: [
            [2.0 / (right - left), 0.0, 0.0, 0.0],
            [0.0, 2.0 / (top - bottom), 0.0, 0.0],
            [0.0, 0.0, (far + near) / (far - near), 1.0],
            [0.0, 0.0, -2.0 * near * far / (far - near), 0.0],
        ] }
    }

    // matrix x matrix
    pub fn mul(&self, other: &Mat4) -> Mat4 {
        let mut out = [[0.0; 4]; 4];
        for row in 0..4 {
            for col in 0..4 {
                for k in 0..4 {
                    out[row][col] += self.m[row][k] * other.m[k][col];
                }
            }
        }
        Mat4 { m: out }
    }

    // point (x, y, z, 1) x matrix
    pub fn apply(&self, p: Ver3) -> Ver4 {
        let v = [p.x, p.y, p.z, 1.0];
        let mut out = [0.0; 4];
        for col in 0..4 {
            for k in 0..4 {
                out[col] += v[k] * self.m[k][col];
            }
        }
        Ver4 { x: out[0], y: out[1], z: out[2], w: out[3] }
    }
}

// 8 divide by w.
pub fn project(p: Ver4) -> Option<Point2> {
    if p.w < 0.1 { return None; }
    Some(Point2::new(p.x / p.w, p.y / p.w))
}

// 8 the screen matrix
pub fn to_screen(p: Point2, width: usize, height: usize) -> Point2 {
    let x = (p.x + 1.0) / 2.0 * width as f32;
    let y = (1.0 - p.y) / 2.0 * height as f32;
    Point2::new(x, y)
}

