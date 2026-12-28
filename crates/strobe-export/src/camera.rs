//! Draws frames of a scene into memory, on the graphics card.
use strobe_gpu::{Board, wgpu};
use strobe_player::{Library, Painter, Scene, format::color};

pub struct Camera { device: wgpu::Device, queue: wgpu::Queue, board: Board, painter: Painter, target: wgpu::Texture, out: wgpu::Buffer, size: (u32, u32) }

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Camera {
    pub fn new(size: (u32, u32)) -> Result<Self, String> {
        let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).map_err(|e| format!("{}: {e}", strobe_core::script::NO_CARD))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).map_err(|e| e.to_string())?;
        let target = device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (size.0 * 4).next_multiple_of(256) as u64 * size.1 as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        Ok(Camera { board: Board::new(&device, FORMAT), device, queue, painter: Painter::new(), target, out, size })
    }

    /// A frame's pixels, four bytes each.
    pub fn shoot(&mut self, scene: &Scene, art: &Library, frame: u32) -> Result<Vec<u8>, String> {
        let scale = self.size.0 as f32 / scene.size[0];
        self.take(&scene.background, |p| { p.begin([0.0, 0.0], scale); p.scene(scene, frame, art); })
    }

    /// The same for whatever paints itself, in front of a colour.
    pub fn take(&mut self, back: &str, paint: impl FnOnce(&mut Painter)) -> Result<Vec<u8>, String> {
        let w = self.size.0;
        paint(&mut self.painter);
        let back = color(back).unwrap_or([1.0; 4]);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.board.draw(&self.device, &self.queue, &mut encoder, &self.target.create_view(&Default::default()), self.size, [back[0], back[1], back[2]], &mut self.painter);
        let row = (w * 4).next_multiple_of(256);
        encoder.copy_texture_to_buffer(self.target.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &self.out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, self.target.size());
        self.queue.submit([encoder.finish()]);
        self.out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let pixels = {
            let data = self.out.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
            let mut pixels = Vec::with_capacity(w as usize * self.size.1 as usize * 4);
            for r in data.chunks(row as usize) { pixels.extend_from_slice(&r[..w as usize * 4]); }
            pixels
        };
        self.out.unmap();
        Ok(pixels)
    }
}
