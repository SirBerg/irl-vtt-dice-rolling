use std::fs;

use minifb::{Key, Window, WindowOptions};
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution, FrameFormat, CameraFormat};
use nokhwa::Camera;
use imageproc::drawing::draw_hollow_rect_mut;
use imageproc::drawing::draw_text_mut;
use image::{Rgb, RgbImage};
use imageproc::rect::Rect;
use ab_glyph::{FontArc, PxScale};

pub fn win_main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Choose the first available camera index (usually index 0)
    let index = CameraIndex::Index(0);

    let font_data = fs::read("./Roboto-Medium.ttf")?;
    let font = FontArc::try_from_vec(font_data).map_err(|_| "failed to load font")?;

    // 2. Request a standard RGB format (e.g., 640x480 at 30fps, fallback to highest)
    let requested = RequestedFormat::new::<RgbFormat>(
        RequestedFormatType::Closest(CameraFormat::new(
            Resolution::new(640, 480),
            FrameFormat::MJPEG, // Or FrameFormat::YUYV depending on what your camera supports
            30,
        )),
    );

    let mut camera = Camera::new(index, requested)?;
    
    // 3. Start the camera stream
    camera.open_stream()?;
    
    let resolution = camera.resolution();
    let width = resolution.width_x as usize;
    let height = resolution.height_y as usize;

    println!("Camera opened successfully: {}x{}", width, height);

    // 4. Create a minifb window
    let mut window = Window::new(
        "Nokhwa USB Camera Stream - Rust",
        width,
        height,
        WindowOptions::default(),
    )?;

    // Limit to max ~60 FPS to prevent 100% CPU usage
    window.set_target_fps(30);

    // Buffer to hold 32-bit pixel data expected by minifb (0x00RRGGBB)
    let mut buffer: Vec<u32> = vec![0; width * height];

    let text_scale = PxScale::from(15.0);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Capture frame from camera
        let frame = camera.frame()?;
        let decoded = frame.decode_image::<RgbFormat>()?;

        // Decode frame into an ImageBuffer<Rgb<u8>, ...>
       let mut rgb_image: RgbImage = image::ImageBuffer::from_raw(
            width as u32,
            height as u32,
            decoded.into_raw(),
        ).ok_or("Failed to convert camera frame into RgbImage")?; 

        let rect = Rect::at(100, 50).of_size(200, 150);

        draw_hollow_rect_mut(&mut rgb_image, rect, Rgb([255, 0, 0]));
        draw_text_mut(&mut rgb_image, Rgb([255,0,0]), 100, 201, text_scale, &font, "Servus");

        // Convert the RGB image buffer into a u32 slice that minifb can render
        for (i, pixel) in rgb_image.pixels().enumerate() {
            let r = pixel[0] as u32;
            let g = pixel[1] as u32;
            let b = pixel[2] as u32;
            
            // Pack into 0x00RRGGBB
            buffer[i] = (r << 16) | (g << 8) | b;
        }

        // Update window with the new pixel buffer
        window.update_with_buffer(&buffer, width, height)?;
    }

    Ok(())
}
