use eframe::egui_wgpu::{self, wgpu};
use render::{Camera, EdgeInstance, EdgePipeline, NodeInstance, NodePipeline};

/// Per-frame scene description that the egui_wgpu callback consumes in
/// `prepare`. Owned by the app's UI state, not by the GPU resources.
#[derive(Debug, Clone)]
pub struct SceneState {
    pub camera: Camera,
    pub viewport_px: [f32; 2],
    pub nodes: Vec<NodeInstance>,
    pub edges: Vec<EdgeInstance>,
}

struct SceneResources {
    nodes: NodePipeline,
    edges: EdgePipeline,
}

pub fn install(render_state: &egui_wgpu::RenderState) {
    let target_format = render_state.target_format;
    let device = &render_state.device;
    let mut renderer = render_state.renderer.write();
    renderer.callback_resources.insert(SceneResources {
        nodes: NodePipeline::new(device, target_format),
        edges: EdgePipeline::new(device, target_format),
    });
    log::info!("scene: installed node + edge pipelines (target_format={target_format:?})");
}

pub struct SceneCallback {
    pub state: SceneState,
}

impl egui_wgpu::CallbackTrait for SceneCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(res) = callback_resources.get_mut::<SceneResources>() else {
            return Vec::new();
        };
        let uniform = self.state.camera.uniform(self.state.viewport_px);
        res.nodes.update_camera(queue, &uniform);
        res.edges.update_camera(queue, &uniform);
        res.nodes.update_instances(device, queue, &self.state.nodes);
        res.edges.update_instances(device, queue, &self.state.edges);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(res) = callback_resources.get::<SceneResources>() else {
            return;
        };
        // Draw edges first so nodes sit on top.
        res.edges.render(render_pass);
        res.nodes.render(render_pass);
    }
}
