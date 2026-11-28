use crate::memory;

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }

    pub fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }

    pub fn add_y(self, dy: f32) -> Self {
        Self {
            x: self.x,
            y: self.y + dy,
            z: self.z,
        }
    }

    pub fn distance(self, other: Self) -> f32 {
        let d = self.sub(other);
        (d.x * d.x + d.y * d.y + d.z * d.z).sqrt()
    }

    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    pub fn scale(self, s: f32) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    pub fn normalize(self) -> Option<Self> {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len <= 1e-5 {
            return None;
        }
        Some(Self {
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
        })
    }
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let tx = 2.0 * (self.y * v.z - self.z * v.y);
        let ty = 2.0 * (self.z * v.x - self.x * v.z);
        let tz = 2.0 * (self.x * v.y - self.y * v.x);

        Vec3 {
            x: v.x + self.w * tx + (self.y * tz - self.z * ty),
            y: v.y + self.w * ty + (self.z * tx - self.x * tz),
            z: v.z + self.w * tz + (self.x * ty - self.y * tx),
        }
    }

    pub fn forward(self) -> Vec3 {
        self.rotate(Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        })
    }

    pub fn right(self) -> Vec3 {
        self.rotate(Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        })
    }

    pub fn rotate_inverse(self, v: Vec3) -> Vec3 {
        // Conjugate of unit quaternion: (-x, -y, -z, w)
        let qx = -self.x;
        let qy = -self.y;
        let qz = -self.z;
        let qw = self.w;

        let tx = 2.0 * (qy * v.z - qz * v.y);
        let ty = 2.0 * (qz * v.x - qx * v.z);
        let tz = 2.0 * (qx * v.y - qy * v.x);

        Vec3 {
            x: v.x + qw * tx + (qy * tz - qz * ty),
            y: v.y + qw * ty + (qz * tx - qx * tz),
            z: v.z + qw * tz + (qx * ty - qy * tx),
        }
    }

    /// Unity left-handed `Quaternion.LookRotation(forward, Vector3.up)`.
    pub fn look_rotation(forward: Vec3) -> Option<Self> {
        let f = forward.normalize()?;
        let up_ref = if f.y.abs() > 0.99 {
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            }
        } else {
            Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        };

        let r = up_ref.cross(f).normalize()?;
        let u = f.cross(r);

        let (m00, m01, m02) = (r.x, u.x, f.x);
        let (m10, m11, m12) = (r.y, u.y, f.y);
        let (m20, m21, m22) = (r.z, u.z, f.z);

        let trace = m00 + m11 + m22;
        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Some(Self {
                w: 0.25 * s,
                x: (m21 - m12) / s,
                y: (m02 - m20) / s,
                z: (m10 - m01) / s,
            })
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            Some(Self {
                w: (m21 - m12) / s,
                x: 0.25 * s,
                y: (m01 + m10) / s,
                z: (m02 + m20) / s,
            })
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            Some(Self {
                w: (m02 - m20) / s,
                x: (m01 + m10) / s,
                y: 0.25 * s,
                z: (m12 + m21) / s,
            })
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            Some(Self {
                w: (m10 - m01) / s,
                x: (m02 + m20) / s,
                y: (m12 + m21) / s,
                z: 0.25 * s,
            })
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct CameraState {
    pub position: Vec3,
    pub rotation: Quat,
    pub fov: f32,
}

impl CameraState {
    /// Projects a world-space point into 2D screen coordinates (top-left origin).
    pub fn world_to_screen(&self, world: Vec3, screen: [f32; 2]) -> Option<[f32; 2]> {
        if self.fov <= 1.0 || screen[0] <= 1.0 || screen[1] <= 1.0 {
            return None;
        }

        let local = self.rotation.rotate_inverse(world.sub(self.position));
        if local.z <= 0.1 {
            return None;
        }

        let tan_half_fov = (self.fov.to_radians() * 0.5).tan();
        let aspect = screen[0] / screen[1];

        let ndc_x = local.x / (local.z * tan_half_fov * aspect);
        let ndc_y = local.y / (local.z * tan_half_fov);

        let sx = (ndc_x + 1.0) * 0.5 * screen[0];
        let sy = (1.0 - ndc_y) * 0.5 * screen[1];

        if !sx.is_finite() || !sy.is_finite() {
            return None;
        }
        Some([sx, sy])
    }
}

/// Checks whether a managed `UnityEngine.Object` is non-null and backed by a live native instance.
///
/// # Safety
/// `obj_ptr` must be 0 or a valid managed pointer to a `UnityEngine.Object` subclass.
pub unsafe fn is_object_alive(obj_ptr: usize, cached_ptr_offset: u32) -> bool {
    if obj_ptr == 0 {
        return false;
    }
    unsafe { memory::read::<usize>(obj_ptr + cached_ptr_offset as usize) != 0 }
}
