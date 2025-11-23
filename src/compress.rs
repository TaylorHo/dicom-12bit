use dicom::core::{DataElement, VR};
use dicom::dictionary_std::tags;
use dicom::dictionary_std::uids;
use dicom::object::{FileMetaTableBuilder, InMemDicomObject, open_file};
use std::error::Error;
use std::path::Path;

/// Compress a DICOM file to use 12-bit containers and 12-bit stored values
///
/// Scales pixel values to 12-bit range if needed, then repacks using 12-bit containers.
pub fn compress_to_12bit<P: AsRef<Path>, Q: AsRef<Path>>(
    input_path: P,
    output_path: Q,
    bits_allocated: u16,
    bits_stored: u16,
) -> Result<(), Box<dyn Error>> {
    let obj = open_file(input_path.as_ref())?;

    if bits_allocated == 12 && bits_stored == 12 {
        println!("File is already in 12-bit format. Copying to output...");
        obj.write_to_file(output_path.as_ref())?;
        return Ok(());
    }

    let pixel_data_elem = obj.element(tags::PIXEL_DATA)?;
    let raw_pixel_data = pixel_data_elem.to_bytes()?;

    let pixels: Vec<u16> = if bits_allocated == 16 {
        raw_pixel_data
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect()
    } else {
        return Err(format!("Unsupported bits_allocated: {}. Currently only 16-bit to 12-bit conversion is supported.", bits_allocated).into());
    };

    let scaled_pixels: Vec<u16> = if bits_stored > 12 {
        println!("Scaling pixel values from {}-bit to 12-bit...", bits_stored);
        let shift = bits_stored - 12;
        pixels.iter().map(|&p| p >> shift).collect()
    } else if bits_stored == 12 {
        println!("Pixel values are already 12-bit, no scaling needed...");
        pixels
    } else {
        return Err(format!(
            "Unsupported bits_stored: {}. Expected 12 or 16.",
            bits_stored
        )
        .into());
    };

    println!("Packing into 12-bit containers...");
    let packed_data = pack_12bit(&scaled_pixels);

    println!("Creating new DICOM file with 12-bit format...");

    let mut new_obj = InMemDicomObject::from_element_iter(
        obj.into_iter()
            .filter(|elem| elem.header().tag != tags::PIXEL_DATA),
    );

    new_obj.put(DataElement::new(
        tags::BITS_ALLOCATED,
        VR::US,
        dicom::core::value::PrimitiveValue::from(12u16),
    ));

    new_obj.put(DataElement::new(
        tags::BITS_STORED,
        VR::US,
        dicom::core::value::PrimitiveValue::from(12u16),
    ));

    new_obj.put(DataElement::new(
        tags::HIGH_BIT,
        VR::US,
        dicom::core::value::PrimitiveValue::from(11u16),
    ));

    new_obj.put(DataElement::new(
        tags::PIXEL_DATA,
        VR::OW,
        dicom::core::value::PrimitiveValue::from(packed_data.as_slice()),
    ));

    save_dicom_to_file(new_obj, output_path.as_ref())?;

    println!("Compression complete!");
    Ok(())
}

/// Save a DICOM object to file with proper meta table
fn save_dicom_to_file(
    obj: InMemDicomObject,
    file_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let sop_instance_uid = format!(
        "1.2.826.0.1.3680043.2.1125.1.3.{}.1",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs()
    );

    let file_obj = obj.with_meta(
        FileMetaTableBuilder::new()
            .transfer_syntax(uids::IMPLICIT_VR_LITTLE_ENDIAN)
            .media_storage_sop_class_uid(uids::CT_IMAGE_STORAGE)
            .media_storage_sop_instance_uid(sop_instance_uid),
    )?;

    file_obj.write_to_file(file_path)?;
    Ok(())
}

/// Pack 12-bit values into a byte array
///
/// Each pair of 12-bit pixels (24 bits) is packed into 3 bytes.
fn pack_12bit(pixels: &[u16]) -> Vec<u8> {
    let mut packed: Vec<u8> = Vec::with_capacity((pixels.len() * 3 + 1).div_ceil(2));

    for chunk in pixels.chunks(2) {
        match chunk {
            [a, b] => {
                let a: u16 = a & 0x0FFF;
                let b: u16 = b & 0x0FFF;

                packed.push((a & 0xFF) as u8);
                packed.push(((a >> 8) | (b << 4)) as u8);
                packed.push((b >> 4) as u8);
            }
            [a] => {
                let a: u16 = a & 0x0FFF;
                packed.push((a & 0xFF) as u8);
                packed.push((a >> 8) as u8);
            }
            _ => unreachable!(),
        }
    }

    packed
}
