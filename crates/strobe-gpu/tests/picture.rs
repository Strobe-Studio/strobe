//! Clips, layers and blend modes, as they come out of the graphics card. Without one these tests fail.
use strobe_gpu::{Board, wgpu};
use strobe_player::format::color;
use strobe_player::{Blend, Kind, Library, Painter, Scene, Shape, Step};

const SIZE: u32 = 64;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const GREY: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

struct Picture(Vec<u8>);
impl Picture {
    #[track_caller]
    fn has(&self, x: u32, y: u32, want: [u8; 3]) {
        let i = ((y * SIZE + x) * 4) as usize;
        let got = &self.0[i..i + 4];
        assert!(got[3] == 255 && got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1), "({x}, {y}) is {got:?}, not {want:?}");
    }
}

/// Draws on white, one picture after another with the same board.
fn draw<const N: usize>(paints: [&dyn Fn(&mut Painter); N]) -> [Picture; N] {
    let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default())).expect("a graphics card");
    let (d, q) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let extent = wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 };
    let target = d.create_texture(&wgpu::TextureDescriptor { label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
    // 64 pixels of 4 bytes are the 256 a row has to be a multiple of.
    let out = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (SIZE * SIZE * 4) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let (mut board, mut painter) = (Board::new(&d, FORMAT), Painter::new());
    paints.map(|paint| {
        painter.begin([0.0, 0.0], 1.0);
        paint(&mut painter);
        let mut e = d.create_command_encoder(&Default::default());
        board.draw(&d, &q, &mut e, &target.create_view(&Default::default()), (SIZE, SIZE), [1.0; 3], &mut painter);
        e.copy_texture_to_buffer(target.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE * 4), rows_per_image: None } }, extent);
        q.submit([e.finish()]);
        out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let pixels = out.slice(..).get_mapped_range().unwrap().to_vec();
        out.unmap();
        Picture(pixels)
    })
}

/// Fills the square from a to b, both ways.
fn square(p: &mut Painter, a: f32, b: f32, c: [f32; 4]) { p.fill(&Shape::new("s", Kind::Rect, a, a, b - a, b - a).path(), c); }

#[test]
fn clips_nest_and_end() {
    let [p, empty] = draw([&|p| {
        p.clip(|p| square(p, 10.0, 50.0, RED));
        square(p, 0.0, 64.0, RED);
        p.clip(|p| { square(p, 20.0, 40.0, RED); square(p, 30.0, 60.0, RED); });
        square(p, 0.0, 64.0, GREEN);
        p.unclip();
        square(p, 12.0, 14.0, GREY);
        p.unclip();
        square(p, 0.0, 4.0, GREEN);
    }, &|_| {}]);
    for at in [2, 25, 35, 48] { p.has(at, at, [0, 255, 0]); }
    for at in [7, 55] { p.has(at, at, [255; 3]); }
    p.has(15, 40, [255, 0, 0]);
    p.has(13, 13, [128; 3]);
    // Nothing to draw still clears what was there.
    for at in [2, 13, 35] { empty.has(at, at, [255; 3]); }
}

#[test]
fn a_layer_is_seen_through_as_one() {
    let [p] = draw([&|p| {
        square(p, 0.0, 64.0, GREY);
        p.push(0.5, Blend::Normal);
        square(p, 10.0, 40.0, RED);
        square(p, 30.0, 60.0, RED);
        p.pop();
    }]);
    for at in [20, 35, 50] { p.has(at, at, [191, 64, 64]); }
    p.has(5, 5, [128; 3]);
}

#[test]
fn layers_and_clips_go_inside_each_other() {
    let [p] = draw([&|p| {
        square(p, 0.0, 64.0, GREY);
        p.clip(|p| square(p, 10.0, 50.0, RED));
        p.push(0.5, Blend::Normal);
        square(p, 0.0, 30.0, RED);
        // Multiplies with the red of its own layer, and not with the grey below that.
        p.clip(|p| square(p, 20.0, 64.0, RED));
        p.push(1.0, Blend::Multiply);
        square(p, 0.0, 64.0, GREEN);
        p.pop();
        p.unclip();
        p.pop();
        square(p, 40.0, 64.0, RED);
        p.unclip();
    }]);
    for at in [5, 55] { p.has(at, at, [128; 3]); }
    p.has(15, 15, [191, 64, 64]);
    p.has(25, 25, [64; 3]);
    p.has(35, 35, [64, 191, 64]);
    p.has(45, 45, [255, 0, 0]);
}

#[test]
fn blend_modes() {
    let on = |blend| move |p: &mut Painter| {
        square(p, 0.0, 64.0, [0.25, 0.5, 0.75, 1.0]);
        p.push(1.0, blend);
        square(p, 10.0, 50.0, GREY);
        p.pop();
    };
    let all = [
        (Blend::Normal, [128, 128, 128]), (Blend::Multiply, [32, 64, 96]), (Blend::Screen, [160, 192, 223]), (Blend::Overlay, [64, 128, 191]), (Blend::Hard, [64, 128, 191]),
        (Blend::Darken, [64, 128, 128]), (Blend::Lighten, [128, 128, 191]), (Blend::Add, [192, 255, 255]), (Blend::Subtract, [0, 0, 63]), (Blend::Difference, [64, 0, 63]),
    ];
    let paints = all.map(|(blend, _)| on(blend));
    let pictures = draw(std::array::from_fn::<&dyn Fn(&mut Painter), 10, _>(|i| &paints[i]));
    for ((blend, want), p) in all.iter().zip(&pictures) {
        println!("{blend:?}");
        p.has(30, 30, *want);
        p.has(5, 5, [64, 128, 191]);
    }
}

#[test]
fn a_shape_uses_a_layer_only_for_a_blend_mode() {
    let shape = |blend, opacity| {
        let mut s = Shape::new("s", Kind::Rect, 10.0, 10.0, 40.0, 40.0);
        (s.fill, s.stroke, s.blend, s.opacity) = (Some("#ff0000".into()), Some("#ff0000".into()), blend, opacity);
        s
    };
    let steps = |shapes: Vec<Shape>| {
        let mut scene = Scene::new("Test");
        scene.layers[0].keys[0].shapes = shapes;
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.scene(&scene, 1, &Library::new());
        p.finish();
        (p.steps, p.mesh.indices.len() as u32)
    };
    let (plain, n) = steps(vec![shape(Blend::Normal, 0.5), Shape { id: "t".into(), ..shape(Blend::Normal, 1.0) }]);
    assert_eq!(plain, [Step::Draw(0..n)]);
    let (mixed, n) = steps(vec![shape(Blend::Multiply, 0.5)]);
    assert_eq!(mixed, [Step::Push { opacity: 0.5, blend: Blend::Multiply }, Step::Draw(0..n), Step::Pop]);
    // The outline lies half over the fill, and is still seen through as one.
    let [p] = draw([&|p| { p.fill(&Shape::new("b", Kind::Rect, 0.0, 0.0, 64.0, 64.0).path(), color("#808080").unwrap()); p.shape(&shape(Blend::Multiply, 0.5), &Library::new()); }]);
    for at in [9, 11, 30] { p.has(at, at, [128, 64, 64]); }
}

/// A red circle with a black outline, holding a larger blue square.
fn holder() -> Shape {
    let mut s = Shape::new("circle", Kind::Ellipse, 10.0, 10.0, 44.0, 44.0);
    (s.fill, s.stroke) = (Some("#ff0000".into()), Some("#000000".into()));
    let mut blue = Shape::new("square", Kind::Rect, -10.0, 5.0, 100.0, 100.0);
    blue.fill = Some("#0000ff".into());
    s.inside = vec![blue];
    s
}

#[test]
fn a_shape_cuts_off_what_is_inside() {
    let see = |s: Shape| move |p: &mut Painter| p.shape(&s, &Library::new());
    let half = Shape { opacity: 0.5, ..holder() };
    let mut group = Shape { kind: Kind::Group, fill: None, stroke: None, view: Some([88.0, 44.0]), tint: Some("#ffffff".into()), tinted: 0.5, ..holder() };
    (group.inside[0].x, group.inside[0].y, group.inside[0].w, group.inside[0].h) = (-20.0, 0.0, 40.0, 44.0);
    let [p, half, group] = draw([&see(holder()), &see(half), &see(group)]);
    p.has(32, 32, [0, 0, 255]);
    p.has(32, 13, [255, 0, 0]);
    p.has(32, 10, [0; 3]);
    for at in [2, 12, 60] { p.has(at, at, [255; 3]); }
    // Seen through as one: the red does not show under the blue.
    half.has(32, 32, [128, 128, 255]);
    // A group cuts nothing off, stretches what is inside to half as wide, and lays its tint over it.
    for x in [2, 18] { group.has(x, 32, [128, 128, 255]); }
    group.has(22, 32, [255; 3]);

    let mut p = Painter::new();
    p.begin([0.0, 0.0], 1.0);
    p.shape(&holder(), &Library::new());
    p.finish();
    assert!(matches!(p.steps.as_slice(), [Step::Draw(_), Step::Clip(a), Step::Draw(_), Step::Unclip(b), Step::Draw(_)] if a == b), "{:?}", p.steps);
}
