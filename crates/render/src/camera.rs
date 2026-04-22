use bytemuck::{Pod, Zeroable};

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    /// World-space position the camera is centered on.
    pub pan: [f32; 2],
    /// Pixels per world unit at zoom = 1.0.
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pan: [0.0, 0.0],
            zoom: 1.0,
        }
    }
}

impl Camera {
    /// Build the view-projection matrix for a viewport of `viewport_px` pixels.
    /// Matrix is column-major (WGSL `mat4x4<f32>` convention).
    ///
    /// World y points down (to match egui screen coordinates); the matrix flips
    /// it so the NDC y-up convention wgpu expects is preserved.
    pub fn uniform(&self, viewport_px: [f32; 2]) -> CameraUniform {
        let w = viewport_px[0].max(1.0);
        let h = viewport_px[1].max(1.0);
        let sx = 2.0 * self.zoom / w;
        let sy = -2.0 * self.zoom / h;
        let tx = -self.pan[0] * sx;
        let ty = -self.pan[1] * sy;
        CameraUniform {
            view_proj: [
                [sx, 0.0, 0.0, 0.0],
                [0.0, sy, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [tx, ty, 0.0, 1.0],
            ],
        }
    }

    /// Map a screen-space point (egui pixels, origin at top-left of the viewport)
    /// to world space.
    pub fn screen_to_world(&self, screen: [f32; 2], viewport_px: [f32; 2]) -> [f32; 2] {
        let cx = viewport_px[0] * 0.5;
        let cy = viewport_px[1] * 0.5;
        [
            self.pan[0] + (screen[0] - cx) / self.zoom,
            self.pan[1] + (screen[1] - cy) / self.zoom,
        ]
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
}

impl Default for CameraUniform {
    fn default() -> Self {
        Self {
            view_proj: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }
}
