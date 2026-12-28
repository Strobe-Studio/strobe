//! Draws small pictures and reads their pixels.
use std::sync::LazyLock;
use strobe_gpu::{Board, wgpu};
use strobe_player::Painter;

pub const SIZE: u32 = 64;
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Shot(pub Vec<u8>);
impl Shot {
    #[track_caller]
    pub fn has(&self, x: u32, y: u32, want: [u8; 3]) {
        let i = ((y * SIZE + x) * 4) as usize;
        let got = &self.0[i..i + 4];
        assert!(got[3] == 255 && got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1), "({x}, {y}) is {got:?}, not {want:?}");
    }
}

/// One for all tests, since Vulkan crashes now and then when one test looks for a card while another puts its own away.
static CARD: LazyLock<(wgpu::Device, wgpu::Queue)> = LazyLock::new(|| {
    let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default())).expect("a graphics card");
    pollster::block_on(adapter.request_device(&Default::default())).unwrap()
});

/// Draws on white, one picture after another with the same board.
pub fn draw<const N: usize>(paints: [&dyn Fn(&mut Painter); N]) -> [Shot; N] {
    let (d, q) = &*CARD;
    let extent = wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 };
    let target = d.create_texture(&wgpu::TextureDescriptor { label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
    // 64 pixels of 4 bytes are the 256 a row has to be a multiple of.
    let out = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (SIZE * SIZE * 4) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let (mut board, mut painter) = (Board::new(d, FORMAT), Painter::new());
    paints.map(|paint| {
        painter.begin([0.0, 0.0], 1.0);
        paint(&mut painter);
        let mut e = d.create_command_encoder(&Default::default());
        board.draw(d, q, &mut e, &target.create_view(&Default::default()), (SIZE, SIZE), [1.0; 3], &mut painter);
        e.copy_texture_to_buffer(target.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE * 4), rows_per_image: None } }, extent);
        q.submit([e.finish()]);
        out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let pixels = out.slice(..).get_mapped_range().unwrap().to_vec();
        out.unmap();
        Shot(pixels)
    })
}
