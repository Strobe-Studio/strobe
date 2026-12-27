//! Real pictures and videos. Without a graphics card or FFmpeg these say so and pass.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use strobe_core::Project;
use strobe_export::{Export, Job, State, export};
use strobe_player::{Kind, Scene, Shape, format::Caption};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("strobe-export-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d.canonicalize().unwrap()
}
fn scene(length: u32) -> Scene {
    let mut s = Scene::new("Test");
    (s.size, s.length) = ([320.0, 180.0], length);
    let mut b = Shape::new("a", Kind::Rect, 0.0, 0.0, 160.0, 180.0);
    b.fill = Some("#ff0000".into());
    s.layers[0].keys[0].shapes.push(b);
    s.captions = vec![Caption { at: 1, text: "Hello".into() }];
    s
}
fn job(dir: &Path, scene: Scene, out: &str) -> Job { Job { project: Project::open(dir.to_str().unwrap()).unwrap(), scene, art: None, out: dir.join(out), from: 1, to: None, width: None, gentle: true } }
fn files(dir: &Path) -> Vec<String> { let mut l: Vec<_> = fs::read_dir(dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect(); l.sort(); l }
fn wait(e: &Export) -> State {
    let t = Instant::now();
    while e.state().busy { assert!(t.elapsed() < Duration::from_secs(60)); std::thread::sleep(Duration::from_millis(5)); }
    e.state()
}
/// Looked at once, since the tests run side by side.
fn able() -> bool { static ABLE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(look); *ABLE }
fn look() -> bool {
    let d = dir("able");
    let card = !export(&job(&d, scene(1), "a.png")).is_err_and(|e| e.contains("graphics card"));
    let ok = card && Command::new("ffmpeg").arg("-version").output().is_ok();
    if !ok { eprintln!("skipped: no graphics card or no FFmpeg"); }
    fs::remove_dir_all(d).unwrap();
    ok
}

#[test]
fn a_picture_and_a_video_are_made_in_the_background() {
    if !able() { return }
    let d = dir("made");
    let mut j = job(&d, scene(24), "a.png");
    j.width = Some(160);
    let s = wait(&Export::start(j).unwrap());
    assert_eq!(s, State { busy: false, done: 1, total: 1, out: Some(d.join("a.png").to_string_lossy().into()), error: None });
    let mut r = png::Decoder::new(std::io::BufReader::new(fs::File::open(d.join("a.png")).unwrap())).read_info().unwrap();
    let mut px = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut px).unwrap();
    assert_eq!((i.width, i.height, &px[..4], &px[159 * 4..160 * 4]), (160, 90, &[255, 0, 0, 255][..], &[255; 4][..]));
    let mut j = job(&d, scene(24), "b.mp4");
    (j.from, j.to) = (5, Some(16));
    let s = wait(&Export::start(j).unwrap());
    assert_eq!((s.done, s.total, s.error), (12, 12, None));
    assert_eq!(files(&d), ["a.png", "b.mp4", "b.srt"]);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_cancel_or_an_error_leaves_the_folder_as_it_was() {
    if !able() { return }
    let d = dir("cancel");
    fs::write(d.join("a.mp4"), "the one before").unwrap();
    let e = Export::start(job(&d, scene(100_000), "a.mp4")).unwrap();
    while e.state().done < 5 { assert!(e.state().busy, "{:?}", e.state()); std::thread::sleep(Duration::from_millis(1)); }
    let t = Instant::now();
    e.cancel();
    let s = wait(&e);
    assert!(t.elapsed() < Duration::from_secs(2) && s.done < s.total && s.out.is_none() && s.error.is_none(), "{s:?}");
    assert_eq!((files(&d), fs::read_to_string(d.join("a.mp4")).unwrap().as_str()), (vec!["a.mp4".into()], "the one before"));
    // A sound that is no sound: FFmpeg's own words come along.
    fs::write(d.join("bad.wav"), "no sound").unwrap();
    for (src, says) in [("bad.wav", "FFmpeg could not"), ("gone.wav", "gone.wav")] {
        let mut s = scene(24);
        s.audio = vec![strobe_player::format::Sound { src: src.into(), at: 1, skip: 0.0 }];
        let s = wait(&Export::start(job(&d, s, "a.mp4")).unwrap());
        assert!(s.error.as_ref().is_some_and(|e| e.contains(says)), "{s:?}");
        assert_eq!((files(&d), fs::read_to_string(d.join("a.mp4")).unwrap().as_str()), (vec!["a.mp4".into(), "bad.wav".into()], "the one before"));
    }
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn wrong_wishes_are_refused_at_once() {
    let d = dir("wrong");
    let fails = |change: fn(&mut Job), says: &str| { let mut j = job(&d, scene(24), "a.mp4"); change(&mut j); let e = Export::start(j).err().unwrap(); assert!(e.contains(says), "{e}"); };
    fails(|j| j.from = 25, "24 frames");
    fails(|j| (j.from, j.to) = (9, Some(3)), "before the first");
    fails(|j| j.width = Some(0), "width");
    fails(|j| j.width = Some(9000), "width");
    fails(|j| j.out = j.out.join("no/a.mp4"), "no folder");
    assert!(files(&d).is_empty());
    fs::remove_dir_all(d).unwrap();
}

/// Draws a real project at 60 frames a second, as the stage does, alone and during an export. Runs only when asked:
/// STROBE_SCENE=<project>/scenes/x.scene.json cargo test --release -p strobe-export -- --ignored --nocapture
#[test]
#[ignore]
fn the_stage_stays_smooth() {
    use strobe_gpu::{Board, wgpu};
    let path = PathBuf::from(std::env::var("STROBE_SCENE").expect("STROBE_SCENE"));
    let project = Project::around(&path).unwrap();
    let scene = Scene::parse(&fs::read_to_string(&path).unwrap()).unwrap();
    let art = strobe_core::project::library(&project, &scene).0;
    let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let target = device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: 1920, height: 1080, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
    let (mut board, mut painter) = (Board::new(&device, format), strobe_player::Painter::new());
    let mut watch = |what: &str, busy: &dyn Fn() -> bool| {
        let (start, mut took, mut late) = (Instant::now(), vec![], 0);
        for n in 0..300u32 {
            let due = Duration::from_secs_f64(n as f64 / 60.0);
            if let Some(rest) = due.checked_sub(start.elapsed()) { std::thread::sleep(rest); }
            assert!(busy(), "the export was over too soon");
            let t = Instant::now();
            painter.begin([0.0, 0.0], 1920.0 / scene.size[0]);
            painter.scene(&scene, 1 + n % scene.length, &art);
            let mut e = device.create_command_encoder(&Default::default());
            board.draw(&device, &queue, &mut e, &target.create_view(&Default::default()), (1920, 1080), [1.0; 3], &mut painter);
            queue.submit([e.finish()]);
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            took.push(t.elapsed().as_secs_f64() * 1000.0);
            if start.elapsed() > due + Duration::from_secs_f64(1.0 / 60.0) { late += 1; }
        }
        took.sort_by(f64::total_cmp);
        println!("{what}: middle {:.1} ms, slowest 1% {:.1} ms, slowest {:.1} ms, {late} of 300 frames late", took[150], took[297], took[299]);
    };
    watch("first time", &|| true);
    watch("alone", &|| true);
    for gentle in [true, false] {
        let d = dir("smooth");
        let e = Export::start(Job { project: project.clone(), scene: scene.clone(), art: Some(art.clone()), out: d.join("a.mp4"), from: 1, to: None, width: Some(1920), gentle }).unwrap();
        while e.state().done == 0 { assert!(e.state().busy, "{:?}", e.state()); std::thread::sleep(Duration::from_millis(5)); }
        watch(if gentle { "during an export" } else { "during one that is not gentle" }, &|| e.state().busy);
        e.cancel();
        println!("{:?}", wait(&e));
        fs::remove_dir_all(d).unwrap();
    }
}
/// The gentle export of the window and the command make the same video: STROBE_SCENE as above, STROBE_OUT=<file>, frames 1000 to 1100.
#[test]
#[ignore]
fn as_the_window_does_it() {
    let path = PathBuf::from(std::env::var("STROBE_SCENE").expect("STROBE_SCENE"));
    let scene = Scene::parse(&fs::read_to_string(&path).unwrap()).unwrap();
    let e = Export::start(Job { project: Project::around(&path).unwrap(), scene, art: None, out: std::env::var("STROBE_OUT").unwrap().into(), from: 1000, to: Some(1100), width: Some(1280), gentle: true }).unwrap();
    assert_eq!(wait(&e).error, None);
}
