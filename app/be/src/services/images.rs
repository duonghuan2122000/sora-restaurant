//! Chuẩn hóa ảnh tải lên (N-22): cắt vuông phần giữa, thu nhỏ ≤ 1200 px, nén WebP ≤ 300 KB.

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView};

/// Dung lượng tối đa sau khi nén: 300 KB.
pub const MAX_OUTPUT: usize = 300 * 1024;
/// Cạnh tối đa của ảnh vuông.
pub const MAX_SIDE: u32 = 1200;

fn encode(img: &DynamicImage, quality: f32) -> Vec<u8> {
    let rgba = img.to_rgba8();
    webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
        .encode(quality)
        .to_vec()
}

/// Trả `Ok(None)` nếu ảnh đã là WebP vuông ≤ 300 KB (giữ nguyên), `Ok(Some(bytes))` là WebP mới,
/// `Err` nếu không giải mã được.
pub fn normalize(bytes: &[u8]) -> Result<Option<Vec<u8>>, image::ImageError> {
    let format = image::guess_format(bytes)?;
    let img = image::load_from_memory(bytes)?;
    let (w, h) = img.dimensions();
    if format == image::ImageFormat::WebP && w == h && w <= MAX_SIDE && bytes.len() <= MAX_OUTPUT {
        return Ok(None);
    }

    let side = w.min(h);
    let mut square = img.crop_imm((w - side) / 2, (h - side) / 2, side, side);
    if side > MAX_SIDE {
        square = square.resize_exact(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3);
    }

    loop {
        let mut quality = 82.0;
        while quality >= 30.0 {
            let out = encode(&square, quality);
            if out.len() <= MAX_OUTPUT {
                return Ok(Some(out));
            }
            quality -= 8.0;
        }
        let next = (square.width() as f32 * 0.8) as u32;
        square = square.resize_exact(next.max(1), next.max(1), FilterType::Lanczos3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, ImageFormat, Rgb};
    use std::io::Cursor;

    /// Ảnh nhiễu giả ngẫu nhiên: khó nén, gần với ảnh chụp lớn.
    fn noisy(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
        let mut seed: u32 = 12345;
        let img = ImageBuffer::from_fn(w, h, |x, y| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = (seed >> 24) as u8;
            Rgb([(x % 256) as u8 ^ n, (y % 256) as u8 ^ n, n])
        });
        let mut out = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(img).write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    fn dims(bytes: &[u8]) -> (u32, u32) {
        assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::WebP);
        image::load_from_memory(bytes).unwrap().dimensions()
    }

    #[test]
    fn anh_lon_thanh_webp_vuong_duoi_300kb() {
        let src = noisy(4000, 3000, ImageFormat::Jpeg);
        let out = normalize(&src).unwrap().unwrap();
        assert!(out.len() <= MAX_OUTPUT, "{}", out.len());
        let (w, h) = dims(&out);
        assert_eq!(w, h);
        assert!(w <= MAX_SIDE);
    }

    #[test]
    fn png_chu_nhat_thanh_vuong_khong_phong_to() {
        let src = noisy(100, 60, ImageFormat::Png);
        let out = normalize(&src).unwrap().unwrap();
        assert_eq!(dims(&out), (60, 60));
    }

    #[test]
    fn webp_nho_va_vuong_giu_nguyen() {
        let src = normalize(&noisy(64, 64, ImageFormat::Png)).unwrap().unwrap();
        assert!(normalize(&src).unwrap().is_none());
    }

    #[test]
    fn anh_hong_bi_tu_choi() {
        assert!(normalize(b"\xFF\xD8\xFFkhong-phai-anh").is_err());
    }
}
