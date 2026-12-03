
use image::load_from_memory;
use image_hasher::{HashAlg, HasherConfig};

/// Generate a 64-bit perceptual hash from image bytes.
///
/// Supports the image formats enabled in the `image` crate,
/// including JPEG, PNG and WebP.
pub fn generate_phash(bytes: &[u8]) -> image::ImageResult<Vec<u8>> {
    let image = load_from_memory(bytes)?;

    let hasher = HasherConfig::new()
        .hash_alg(HashAlg::Median)
        .preproc_dct()
        .hash_size(8, 8)
        .to_hasher();

    let hash = hasher.hash_image(&image);

    Ok(hash.as_bytes().to_vec())
}

/// Calculate the Hamming distance between two perceptual hashes.
///
/// 0 = identical hashes.
/// 64 = completely different bits.
///
/// Returns None if the hashes have different lengths.
pub fn hamming_distance(a: &[u8], b: &[u8]) -> Option<u32> {
    if a.len() != b.len() {
        return None;
    }

    Some(
        a.iter()
            .zip(b.iter())
            .map(|(a, b)| (a ^ b).count_ones())
            .sum()
    )
}

/// Calculate hash-bit agreement as a value between 0.0 and 1.0.
pub fn similarity(a: &[u8], b: &[u8]) -> Option<f64> {
    let distance = hamming_distance(a, b)?;

    if a.is_empty() {
        return None;
    }

    let total_bits = (a.len() * 8) as f64;

    Some(1.0 - distance as f64 / total_bits)
}
