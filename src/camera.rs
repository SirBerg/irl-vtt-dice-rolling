use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;
use image::{ImageBuffer, ImageFormat};
use image::DynamicImage;

pub fn take_picture_and_store(){
    let index = CameraIndex::Index(0);    

    let requested = RequestedFormat::new::<RgbFormat>(
        RequestedFormatType::AbsoluteHighestResolution,
    );

    // Initialize the camera
    let mut camera = match Camera::new(index, requested) {
        Ok(cam) => cam,
        Err(e) => {
            eprintln!("Failed to initialize camera: {}", e);
            return;
        }
    };

        // Start the camera stream
    if let Err(e) = camera.open_stream() {
        eprintln!("Failed to open camera stream: {}", e);
        return;
    }

    println!("Capturing frame...");

    // Capture a frame
    let frame = match camera.frame() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to capture frame: {}", e);
            return;
        }
    };

    println!(
        "Captured a frame! Buffer size: {} bytes",
        frame.buffer().len()
    );

     // Let nokhwa decode the frame into standard RGB pixels
    let decoded_nokhwa = match frame.decode_image::<RgbFormat>() {
        Ok(img) => img,
        Err(e) => {
            eprintln!("Failed to decode frame: {}", e);
            return;
        }
    };

    // Get the dimensions and extract the clean raw bytes from nokhwa's decoded image
    let width = decoded_nokhwa.width();
    let height = decoded_nokhwa.height();
    let raw_bytes = decoded_nokhwa.into_raw();

    // Now create an image buffer using YOUR local `image` crate
    let img_buf = match image::ImageBuffer::<image::Rgb<u8>, _>::from_raw(width, height, raw_bytes) {
        Some(img) => img,
        None => {
            eprintln!("Failed to create image buffer from raw data");
            return;
        }
    };

    // Wrap it in a DynamicImage
    let dynamic_img = image::DynamicImage::ImageRgb8(img_buf);

    // Save the image to disk
    if let Err(e) = dynamic_img.save("capture.png") {
        eprintln!("Failed to save image: {}", e);
    } else {
        println!("Successfully saved frame as capture.png");
    }

}
