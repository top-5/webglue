// 4x4 Matrix utilities for 3D graphics
// Column-major order (OpenGL standard)

use std::f32::consts::PI;

/// Create a perspective projection matrix
/// fov: Field of view in radians
/// aspect: Aspect ratio (width / height)
/// near: Near clipping plane
/// far: Far clipping plane
pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    let f = 1.0 / (fov / 2.0).tan();
    let nf = 1.0 / (near - far);

    [
        f / aspect, 0.0,  0.0,                    0.0,
        0.0,        f,    0.0,                    0.0,
        0.0,        0.0,  (far + near) * nf,     -1.0,
        0.0,        0.0,  2.0 * far * near * nf,  0.0,
    ]
}

/// Create a look-at view matrix
/// eye: Camera position
/// center: Point to look at
/// up: Up vector
pub fn look_at(eye: [f32; 3], center: [f32; 3], up: [f32; 3]) -> [f32; 16] {
    // Forward vector (from eye to center)
    let f = normalize([
        center[0] - eye[0],
        center[1] - eye[1],
        center[2] - eye[2],
    ]);

    // Right vector
    let s = normalize(cross(f, up));

    // Recompute up vector
    let u = cross(s, f);

    [
        s[0],                u[0],                -f[0],               0.0,
        s[1],                u[1],                -f[1],               0.0,
        s[2],                u[2],                -f[2],               0.0,
        -dot(s, eye),        -dot(u, eye),        dot(f, eye),         1.0,
    ]
}

/// Create an identity matrix
pub fn identity() -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

/// Multiply two 4x4 matrices (column-major)
pub fn mat4_multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut result = [0.0f32; 16];
    
    for i in 0..4 {
        for j in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + i] * b[j * 4 + k];
            }
            result[j * 4 + i] = sum;
        }
    }
    
    result
}

/// Create a rotation matrix around X axis
pub fn rotate_x(angle: f32) -> [f32; 16] {
    let c = angle.cos();
    let s = angle.sin();
    
    [
        1.0, 0.0, 0.0, 0.0,
        0.0, c,   s,   0.0,
        0.0, -s,  c,   0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

/// Create a rotation matrix around Y axis
pub fn rotate_y(angle: f32) -> [f32; 16] {
    let c = angle.cos();
    let s = angle.sin();
    
    [
        c,   0.0, -s,  0.0,
        0.0, 1.0, 0.0, 0.0,
        s,   0.0, c,   0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

/// Create a rotation matrix around Z axis
pub fn rotate_z(angle: f32) -> [f32; 16] {
    let c = angle.cos();
    let s = angle.sin();
    
    [
        c,   s,   0.0, 0.0,
        -s,  c,   0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

/// Create a translation matrix
pub fn translate(x: f32, y: f32, z: f32) -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        x,   y,   z,   1.0,
    ]
}

/// Create a scale matrix
pub fn scale(x: f32, y: f32, z: f32) -> [f32; 16] {
    [
        x,   0.0, 0.0, 0.0,
        0.0, y,   0.0, 0.0,
        0.0, 0.0, z,   0.0,
        0.0, 0.0, 0.0, 1.0,
    ]
}

// Vector utilities

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        v
    }
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Helper: degrees to radians
pub fn deg_to_rad(degrees: f32) -> f32 {
    degrees * PI / 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let m = identity();
        assert_eq!(m[0], 1.0);
        assert_eq!(m[5], 1.0);
        assert_eq!(m[10], 1.0);
        assert_eq!(m[15], 1.0);
    }

    #[test]
    fn test_multiply_identity() {
        let i = identity();
        let result = mat4_multiply(&i, &i);
        assert_eq!(result, i);
    }

    #[test]
    fn test_normalize() {
        let v = normalize([3.0, 4.0, 0.0]);
        assert!((v[0] - 0.6).abs() < 0.001);
        assert!((v[1] - 0.8).abs() < 0.001);
    }
}
