//! The Linux camera interface.

use platform_core::camera::CameraApi;
use v4l::capability::Flags;

pub fn api() -> CameraApi {
    CameraApi::Video4Linux
}

/// Does `/dev/videoN` offer video capture?
///
/// `nokhwa` lists every `/dev/video*` node. A UVC camera has an extra metadata
/// node (`video-index1`) that shares the card name but can never deliver a
/// frame, so listing it offers the user a second, identical camera that always
/// fails to open. `VIDIOC_QUERYCAP` reports the node's own capabilities in
/// `device_caps`, which is what separates the capture node from the metadata
/// node.
///
/// A node that cannot be queried (no permission, just unplugged) and a driver
/// that reports no `device_caps` at all stay in the list: letting the open fail
/// is better than hiding a camera.
pub fn is_video_capture(index: u32) -> bool {
    let Ok(device) = v4l::Device::new(index as usize) else {
        return true;
    };
    let Ok(caps) = device.query_caps() else {
        return true;
    };
    captures_video(caps.capabilities)
}

fn captures_video(caps: Flags) -> bool {
    caps.is_empty() || caps.intersects(Flags::VIDEO_CAPTURE | Flags::VIDEO_CAPTURE_MPLANE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_linux_camera_opens_the_video4linux_interface() {
        assert_eq!(api(), CameraApi::Video4Linux);
    }

    #[test]
    fn a_capture_node_is_a_camera() {
        assert!(captures_video(Flags::VIDEO_CAPTURE | Flags::STREAMING));
        assert!(captures_video(Flags::VIDEO_CAPTURE_MPLANE));
    }

    #[test]
    fn a_metadata_node_is_not_a_camera() {
        assert!(!captures_video(Flags::META_CAPTURE | Flags::STREAMING));
    }

    #[test]
    fn unknown_capabilities_are_left_to_the_open() {
        assert!(captures_video(Flags::empty()));
    }
}
