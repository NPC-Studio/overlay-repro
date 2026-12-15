//! An SDL3 macOS app which does almost nothing except log to a file.

use std::{
    fs::OpenOptions,
    io::Write,
    time::{Duration, Instant},
};

use glow::HasContext;
use sdl3::{
    event::Event,
    video::{GLProfile, SwapInterval, WindowFlags},
};

fn main() {
    let mut file_handle = std::env::var_os("HOME").and_then(|home| {
        let path = std::path::Path::new(&home).join("Library/Logs/overlay-repro.log");
        OpenOptions::new().create(true).append(true).open(path).ok()
    });
    let mut log = |line: &str| {
        println!("{line}");
        if let Some(file) = file_handle.as_mut() {
            let _ = writeln!(file, "{line}");
        }
    };

    let inserted = std::env::var("DYLD_INSERT_LIBRARIES").unwrap_or_default();
    log(&format!(
        "steam overlay injected: {} (DYLD_INSERT_LIBRARIES={inserted:?})",
        inserted.contains("gameoverlayrenderer")
    ));

    let sdl = sdl3::init().expect("SDL init failed");
    let video = sdl.video().expect("SDL video init failed");

    // basically FoM's GL setup:
    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(GLProfile::Core);
    gl_attr.set_context_version(4, 1);
    gl_attr.set_double_buffer(true);
    gl_attr.set_context_flags().forward_compatible().set();
    gl_attr.set_stencil_size(8);
    gl_attr.set_depth_size(24);

    let window = video
        .window("Steam overlay repro", 1280, 720)
        .set_flags(WindowFlags::HIGH_PIXEL_DENSITY | WindowFlags::OPENGL)
        .build()
        .expect("window creation failed");

    let _gl_context = window
        .gl_create_context()
        .expect("GL context creation failed");
    video
        .gl_set_swap_interval(SwapInterval::VSync)
        .expect("couldn't turn on vsync");

    let gl = unsafe {
        glow::Context::from_loader_function(|s| match video.gl_get_proc_address(s) {
            Some(f) => f as *const _,
            None => std::ptr::null(),
        })
    };

    let refresh = video
        .get_primary_display()
        .and_then(|d| d.get_mode())
        .map(|m| m.refresh_rate)
        .unwrap_or(0.0);
    let (w, h) = window.size_in_pixels();
    unsafe {
        log(&format!(
            "GL {} on {}; drawable {w}x{h}; display {refresh} Hz",
            gl.get_parameter_string(glow::VERSION),
            gl.get_parameter_string(glow::RENDERER),
        ));
    }

    let mut event_pump = sdl.event_pump().expect("no event pump");

    let start = Instant::now();
    let mut second_start = start;
    let mut frames = 0u32;
    let mut swap_total = Duration::ZERO;
    let mut swap_max = Duration::ZERO;

    'run: loop {
        for event in event_pump.poll_iter() {
            if let Event::Quit { .. } = event {
                break 'run;
            }
        }

        let elapsed = start.elapsed().as_secs_f32();
        let (w, h) = window.size_in_pixels();
        unsafe {
            gl.viewport(0, 0, w as i32, h as i32);
            gl.clear_color(0.1, 0.1 + 0.1 * elapsed.sin().abs(), 0.2, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }

        let swap_start = Instant::now();
        window.gl_swap_window();
        let swap = swap_start.elapsed();

        frames += 1;
        swap_total += swap;
        swap_max = swap_max.max(swap);

        // log every seconds
        if second_start.elapsed() >= Duration::from_secs(1) {
            log(&format!(
                "t={:>4}s frames={:>4} swap_mean_ms={:>7.2} swap_max_ms={:>7.2}",
                start.elapsed().as_secs(),
                frames,
                swap_total.as_secs_f64() * 1000.0 / frames as f64,
                swap_max.as_secs_f64() * 1000.0,
            ));
            second_start = Instant::now();
            frames = 0;
            swap_total = Duration::ZERO;
            swap_max = Duration::ZERO;
        }
    }
}
