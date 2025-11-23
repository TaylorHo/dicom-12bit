# DICOM 12-bit Compressor

A CLI tool written in Rust that converts 16-bit DICOM files to 12-bit DICOM format, reducing file size while preserving image quality.

## Why This Tool?

In medical imaging, particularly CT scans, the actual pixel data typically fits within 12 bits of precision. However, DICOM files commonly store this data using 16-bit containers, wasting 25% of storage space. This tool efficiently repacks the pixel data into 12-bit format, significantly reducing file size without losing any diagnostic information.

## Features

- Converts 16-bit DICOM files to 12-bit format
- Automatically detects bit depth information from input files
- Preserves all DICOM metadata and image quality
- Optimized for CT scan images

## Building the project

Ensure you have Rust installed, then build the project:

```bash
cargo build --release
```

The compiled binary will be available at `target/release/dicom-12bit`.

## Usage

```bash
dicom-12bit <INPUT> <OUTPUT>
```

**Arguments:**
- `INPUT`: Path to the input DICOM file (16-bit)
- `OUTPUT`: Path where the compressed 12-bit DICOM will be saved

**Example:**
```bash
dicom-12bit input.dcm output_compressed.dcm
```

The tool will display bit depth information and compression progress:

```log
Input DICOM Bit Information:
  Container size (Bits Allocated): 16 bits
  Actual bit depth (Bits Stored):  12 bits

Compressing to 12-bit format...

Successfully saved compressed DICOM to: output_compressed.dcm
```

## DICOM file for testing

You can download sample DICOM files for testing from:
[Siemens Healthineers DICOM Image Gallery](https://www.magnetomworld.siemens-healthineers.com/korean-dicom-image-gallery)

## License

This project is published under [MIT open source license](./LICENSE).
