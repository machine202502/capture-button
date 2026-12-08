//! The Windows camera interface.

use platform_core::camera::CameraApi;

pub fn api() -> CameraApi {
    CameraApi::MediaFoundation
}

/// Media Foundation enumerates capture devices only, so every index is a camera.
pub fn is_video_capture(_index: u32) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_camera_opens_the_media_foundation_interface() {
        assert_eq!(api(), CameraApi::MediaFoundation);
    }

    #[test]
    fn every_media_foundation_device_is_a_camera() {
        assert!(is_video_capture(0));
    }
}
