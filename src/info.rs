use dicom::object::open_file;
use std::path::Path;

/// Information about the bit representation in a DICOM file
#[derive(Debug, Clone, Copy)]
pub struct BitInfo {
    /// Container size (Bits Allocated) - e.g., 16 for 16-bit containers
    pub bits_allocated: u16,
    /// Actual bit representation (Bits Stored) - e.g., 12 for 12-bit values
    pub bits_stored: u16,
}

/// Detect the pixel bit information from a DICOM file
///
/// Returns the container size (Bits Allocated) and actual bit representation (Bits Stored).
pub fn detect_bit_info<P: AsRef<Path>>(path: P) -> Result<BitInfo, Box<dyn std::error::Error>> {
    let obj = open_file(path)?;

    let bits_allocated = obj.element_by_name("BitsAllocated")?.to_int::<u16>()?;
    let bits_stored = obj.element_by_name("BitsStored")?.to_int::<u16>()?;

    Ok(BitInfo {
        bits_allocated,
        bits_stored,
    })
}
