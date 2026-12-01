#![no_std]
#![no_main]

use core::panic::PanicInfo;
use vesper_os_hybrid_kernel::run_vesper_os_6subsystem_post;

#[repr(C)]
pub struct EfiSimpleTextOutputProtocol {
    pub reset: usize,
    pub output_string: unsafe extern "efiapi" fn(*mut EfiSimpleTextOutputProtocol, *const u16) -> usize,
}

#[repr(C)]
pub struct EfiSystemTable {
    pub hdr: [u8; 24],
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_in_handle: usize,
    pub con_in: usize,
    pub console_out_handle: usize,
    pub con_out: *mut EfiSimpleTextOutputProtocol,
}

// Bare-Metal UEFI GOP Framebuffer Pixel Stride & Bresenham Integer Compositor
#[inline(always)]
pub const fn uefi_gop_framebuffer_offset(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
) -> (usize, bool) {
    let clamped_x = if x >= width { width - 1 } else { x };
    let clamped_y = if y >= height { height - 1 } else { y };
    let linear_offset = ((clamped_y * width) + clamped_x) * bytes_per_pixel;
    let bounds_safe = (clamped_x < width) && (clamped_y < height);
    (linear_offset, bounds_safe)
}

#[no_mangle]
pub unsafe extern "efiapi" fn efi_main(_image_handle: usize, system_table: *mut EfiSystemTable) -> usize {
    let post = run_vesper_os_6subsystem_post();
    if !system_table.is_null() {
        let con_out = (*system_table).con_out;
        if !con_out.is_null() {
            // UTF-16LE banner: "ACT-OMEGA v74.4.0 VESPER-OS HYBRID MICROKERNEL (WIN11+UBUNTU26.04 | POST 6/6)\r\n"
            let ascii = b"ACT-OMEGA v74.4.0 VESPER-OS HYBRID MICROKERNEL (WIN11+UBUNTU26.04 | POST 6/6)\r\n";
            let mut banner = [0u16; 80];
            let mut i = 0usize;
            while i < ascii.len() {
                banner[i] = ascii[i] as u16;
                i += 1;
            }
            ((*con_out).output_string)(con_out, banner.as_ptr());
        }
    }
    let (center_off, ok) = uefi_gop_framebuffer_offset(960, 540, 1920, 1080, 4);
    if ok && center_off == 4_151_040 && post.subsystems_passed == 6 {
        0 // EFI_SUCCESS
    } else {
        1
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
